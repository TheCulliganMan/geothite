//! Manual snapshots are independent of the game's rotating recovery file.
use super::state::SaveAction as Action;
use super::{BevyRuntimeShell, mark_runtime_snapshot_dirty, visible_quick_save_blockers};
use anyhow::{Context, Result, ensure};
use chrono::{DateTime, Local};
use crystal_core::save::{SaveGame, read_save_game_bytes_for_modpack, save_backup_path};
use sha2::{Digest, Sha256};
use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

fn save_progress(shell: &mut BevyRuntimeShell, slot: &Path) -> Result<()> {
    let snapshot = shell.shell.snapshot()?;
    ensure!(
        !snapshot.trainer.player_name.is_empty()
            && visible_quick_save_blockers(shell, &snapshot, false, false, false)
                .iter()
                .all(|reason| matches!(*reason, "options" | "start_menu")),
        "Save in the overworld after dialogue ends."
    );
    shell.shell.save(slot)?;
    mark_runtime_snapshot_dirty(shell);
    Ok(())
}

pub(super) fn before_restart(shell: &mut BevyRuntimeShell) -> Result<()> {
    if shell.title_menu.is_some() {
        return Ok(());
    }
    let slot = shell.quick_save_path.clone().context("No local save slot.")?;
    save_progress(shell, &slot)
}

#[derive(Default, Clone, PartialEq)]
pub(super) struct Summary {
    pub current: String,
    pub source: String,
    pub position: String,
    pub notice: String,
    pub confirming: bool,
}

#[derive(Default)]
pub(super) struct Manager {
    pub summary: Summary,
    choices: Vec<PathBuf>,
    selected: usize,
    preview: Option<Vec<u8>>,
}

fn directory(slot: &Path) -> Result<PathBuf> {
    let key = Sha256::digest(
        slot.file_stem()
            .context("No save name.")?
            .as_encoded_bytes(),
    );
    Ok(slot
        .parent()
        .context("No saves folder.")?
        .join("Backups")
        .join(&format!("{key:x}")[..20]))
}

fn read(path: &Path) -> Result<Vec<u8>> {
    let mut bytes = Vec::new();
    let file = fs::File::open(path)?;
    ensure!(file.metadata()?.is_file(), "Choose a regular save file.");
    file.take(4 * 1024 * 1024 + 1).read_to_end(&mut bytes)?;
    ensure!(bytes.len() <= 4 * 1024 * 1024, "Save is larger than 4 MB.");
    Ok(bytes)
}

fn decode(shell: &BevyRuntimeShell, bytes: &[u8]) -> Result<SaveGame> {
    let runtime = shell.shell.runtime();
    let save = read_save_game_bytes_for_modpack(
        bytes,
        "backup.crystalsave",
        runtime.modpack(),
        &runtime.pack_identity().content_hash,
    )
    .context("Damaged or incompatible save.")?;
    runtime
        .validate_save_state_for_runtime_pack(save.state())
        .context("Invalid game data.")?;
    Ok(save)
}

fn describe(save: &SaveGame, path: &Path) -> String {
    let time = fs::metadata(path)
        .and_then(|m| m.modified())
        .ok()
        .map(|t| {
            DateTime::<Local>::from(t)
                .format("%b %d, %Y  %H:%M")
                .to_string()
        })
        .unwrap_or_default();
    format!(
        "{}   ID {:05}    {}",
        save.state().player_name,
        save.state().player_id,
        time
    )
}

fn archive(slot: &Path, bytes: &[u8], label: &str) -> Result<PathBuf> {
    let folder = directory(slot)?;
    fs::create_dir_all(&folder)?;
    let name = format!(
        "{}-{label}-{}.crystalsave",
        Local::now().format("%Y%m%d-%H%M%S"),
        &uuid::Uuid::new_v4().simple().to_string()[..8]
    );
    let path = folder.join(name);
    let mut file = fs::File::create_new(&path)?;
    file.write_all(bytes)?;
    file.sync_all()?;
    drop(file);
    ensure!(read(&path)? == bytes, "Backup verification failed.");
    Ok(path)
}

fn open_folder(path: &Path) -> Result<()> {
    fs::create_dir_all(path)?;
    #[cfg(target_os = "macos")]
    let program = "open";
    #[cfg(windows)]
    let program = "explorer.exe";
    #[cfg(not(any(windows, target_os = "macos")))]
    let program = "xdg-open";
    let mut child = std::process::Command::new(program).arg(path).spawn()?;
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    Ok(())
}

impl Manager {
    pub(super) fn run(&mut self, shell: &mut BevyRuntimeShell, action: Action) {
        let confirm = std::mem::take(&mut self.summary.confirming);
        if let Err(error) = self.perform(shell, action, confirm) {
            bevy::log::warn!("Manage saves: {error:#}");
            self.summary.notice = if error.downcast_ref::<std::io::Error>().is_some() {
                "Could not access the file. Check folder permissions.".into()
            } else {
                error.to_string()
            };
        }
    }

    fn perform(
        &mut self,
        shell: &mut BevyRuntimeShell,
        action: Action,
        confirm: bool,
    ) -> Result<()> {
        let slot = shell
            .quick_save_path
            .clone()
            .context("No local save slot.")?;
        self.summary.notice.clear();
        match action {
            Action::ManageSaves => {
                self.refresh(shell, &slot, None)?;
            }
            Action::SaveNow => {
                save_progress(shell, &slot)?;
                self.refresh(shell, &slot, None)?;
                self.summary.notice = "Progress saved.".into();
            }
            Action::Snapshot => {
                ensure!(slot.try_exists()?, "Save your game first.");
                let bytes = read(&slot)?;
                decode(shell, &bytes)?;
                let path = archive(&slot, &bytes, "manual")?;
                self.refresh(shell, &slot, Some(&path))?;
                self.summary.notice = "Backup created from your last save.".into();
            }
            Action::NextBackup => {
                ensure!(!self.choices.is_empty(), "No backups yet.");
                self.selected = (self.selected + 1) % self.choices.len();
                self.preview(shell)?;
            }
            Action::RestoreBackup => {
                ensure!(
                    shell.title_menu.is_some() && shell.visible_continue_screen.is_none(),
                    "Reopen the game and restore at the title screen."
                );
                let path = self
                    .choices
                    .get(self.selected)
                    .context("No backup selected.")?;
                let bytes = read(path)?;
                ensure!(
                    self.preview.as_ref() == Some(&bytes),
                    "File changed. Reopen Manage Saves."
                );
                let save = decode(shell, &bytes)?;
                if !confirm {
                    self.summary.confirming = true;
                    self.summary.notice = "Replace this save? A copy will be kept.".into();
                    return Ok(());
                }
                // Both files can be overwritten by a normal save. Preserve distinct
                // bytes, even if the existing slot cannot currently be decoded.
                let mut prior = None;
                for path in [slot.clone(), save_backup_path(&slot)] {
                    if path.try_exists()? {
                        let old = read(&path)?;
                        if prior.as_ref() != Some(&old) {
                            archive(&slot, &old, "before-restore")?;
                            prior = Some(old);
                        }
                    }
                }
                shell.shell.runtime().save_game(&slot, save.into_state())?;
                if let Some(title) = shell.title_menu.as_mut() {
                    title.save_path = Some(slot.clone());
                }
                mark_runtime_snapshot_dirty(shell);
                self.refresh(shell, &slot, None)?;
                self.summary.notice = "Restored. Choose Continue at the title screen.".into();
            }
            Action::OpenFolder => open_folder(slot.parent().context("Missing folder.")?)?,
        }
        Ok(())
    }

    fn refresh(
        &mut self,
        shell: &BevyRuntimeShell,
        slot: &Path,
        preferred: Option<&Path>,
    ) -> Result<()> {
        *self = Self::default();
        self.summary.current = if slot.try_exists()? {
            read(slot)
                .and_then(|data| decode(shell, &data))
                .map(|save| describe(&save, slot))
                .unwrap_or_else(|_| "Unreadable save".into())
        } else {
            "No saved game yet".into()
        };
        let folder = directory(slot)?;
        if folder.try_exists()? {
            for entry in fs::read_dir(folder)? {
                let file = entry?;
                if file.file_type()?.is_file()
                    && file
                        .path()
                        .extension()
                        .is_some_and(|ext| ext == "crystalsave")
                {
                    self.choices.push(file.path());
                }
            }
            self.choices.sort_unstable_by(|a, b| b.cmp(a));
        }
        let recovery = save_backup_path(slot);
        if recovery.try_exists()? {
            self.choices.push(recovery);
        }
        self.selected = preferred
            .and_then(|p| self.choices.iter().position(|item| item == p))
            .unwrap_or(0);
        self.preview(shell)
    }

    fn preview(&mut self, shell: &BevyRuntimeShell) -> Result<()> {
        self.preview = None;
        self.summary.source = "No backups yet".into();
        self.summary.position.clear();
        if let Some(path) = self.choices.get(self.selected) {
            let kind = if path.extension().is_some_and(|ext| ext == "bak") {
                "Recovery"
            } else if path
                .file_name()
                .is_some_and(|name| name.to_string_lossy().contains("-before-restore-"))
            {
                "Pre-restore"
            } else {
                "Backup"
            };
            self.summary.position =
                format!("{kind}  {} / {}", self.selected + 1, self.choices.len());
            self.summary.source = "Unreadable or incompatible file".into();
            let bytes = read(path)?;
            let save = decode(shell, &bytes)?;
            self.summary.source = describe(&save, path);
            self.preview = Some(bytes);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bevy_shell::{
        BevyShellConfig, BevyShellStart, initialize_bevy_runtime_shell,
        tests::northstar_opening_test_runtime,
    };

    #[test]
    #[ignore = "requires CRYSTAL_NORTHSTAR_TITLE_PACK"]
    fn desktop_settings_preserve_and_validate_backups() -> Result<()> {
        let (root, runtime) = northstar_opening_test_runtime();
        let temp = std::env::temp_dir().join(format!("save-manager-{}", uuid::Uuid::new_v4()));
        fs::create_dir(&temp)?;
        let slot = temp.join("trainer.crystalsave");
        let mut state = if let Some(fixture) = std::env::var_os("CRYSTAL_NORTHSTAR_SAVE_FIXTURE") {
            runtime.load_save(PathBuf::from(fixture))?
        } else {
            crystal_runtime::RuntimeGameShell::new_game(
                root.clone(),
                runtime.clone(),
                runtime.title_new_game_spawn_identifier()?,
            )?
            .session()
            .state()
            .clone()
        };
        state.player_name = "PINE".into();
        runtime.save_game(&slot, state.clone())?;
        let mut shell = initialize_bevy_runtime_shell(
            root,
            runtime.clone(),
            BevyShellStart::Title {
                spawn_identifier: runtime.title_new_game_spawn_identifier()?,
                save_path: Some(slot.clone()),
            },
            BevyShellConfig {
                quick_save_path: Some(slot.clone()),
                ..Default::default()
            },
        )?;
        let mut manager = Manager::default();
        manager.perform(&mut shell, Action::Snapshot, false)?;
        let selected = manager.choices[manager.selected].clone();
        let backup = read(&selected)?;
        state.player_name = "LAKE".into();
        runtime.save_game(&slot, state)?;
        let original = read(&slot)?;
        manager.run(&mut shell, Action::ManageSaves);
        assert!(manager.summary.current.contains("LAKE"));
        assert!(manager.summary.source.contains("PINE"));
        manager.run(&mut shell, Action::RestoreBackup);
        assert!(manager.summary.confirming);
        assert_eq!(read(&slot)?, original);
        fs::write(&selected, b"invalid")?;
        manager.run(&mut shell, Action::RestoreBackup);
        assert!(!manager.summary.confirming);
        assert_eq!(read(&slot)?, original);
        fs::write(&selected, backup)?;
        manager.run(&mut shell, Action::ManageSaves);
        manager.run(&mut shell, Action::RestoreBackup);
        manager.run(&mut shell, Action::RestoreBackup);
        assert_eq!(runtime.load_save(&slot)?.player_name, "PINE");
        assert!(
            manager
                .choices
                .iter()
                .any(|path| fs::read(path).is_ok_and(|bytes| bytes == original))
        );
        assert_eq!(read(&slot)?, read(&save_backup_path(&slot))?);
        let before = read(&slot)?;
        before_restart(&mut shell)?;
        assert_eq!(read(&slot)?, before);
        shell.title_menu = None;
        assert!(
            manager
                .perform(&mut shell, Action::RestoreBackup, true)
                .is_err()
        );
        fs::remove_dir_all(temp)?;
        Ok(())
    }
}
