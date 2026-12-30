//! Package the same runtime artwork as the browser without a base64 catalog.
use std::fmt::Write;
use std::fs;
use std::path::Path;

pub(super) fn compile(root: &Path, out: &Path) {
    println!("cargo:rerun-if-changed=build/standalone_artwork.rs");
    println!("cargo:rerun-if-changed=src/npc_painting.rs");
    let mut table = String::from("static ARTWORK: &[(&str, Embedded)] = &[\n");
    for (directory, suffix) in [
        ("interiors", ".mesh.json"),
        ("people/kenney", ".glb"),
        ("people/npc-textures", ".png"),
    ] {
        let folder = root.join(directory);
        println!("cargo:rerun-if-changed={}", folder.display());
        let mut names = Vec::new();
        for entry in fs::read_dir(&folder).expect("read standalone artwork folder") {
            let entry = entry.expect("read standalone artwork entry");
            let name = entry.file_name().into_string().expect("UTF-8 artwork name");
            if name.ends_with(suffix) && entry.file_type().expect("artwork type").is_file() {
                names.push(name);
            }
        }
        names.sort();
        for name in names {
            let key = format!("{directory}/{name}");
            let file = folder.join(name);
            let bytes = fs::read(&file).expect("read standalone artwork");
            assert!(
                !bytes.is_empty() && !bytes.starts_with(b"version https://git-lfs.github.com/"),
                "missing artwork {key}, run git lfs pull --include='assets/open-models/**'"
            );
            let output = out.join(&key);
            let source = if suffix == ".png" {
                let png = super::npc_painting::normalize_npc_texture(&bytes)
                    .unwrap_or_else(|error| panic!("invalid painting {key}: {error}"));
                super::write_changed(&output, &png);
                format!("Embedded::Painting(include_bytes!({output:?}))")
            } else {
                super::write_compressed_model(&output, &bytes);
                format!("Embedded::Model(crate::model_storage::include_model!({key:?}))")
            };
            writeln!(table, "({key:?}, {source}),").expect("write artwork table");
        }
    }
    table.push_str("];\n");
    super::write_changed(&out.join("standalone_artwork.rs"), table.as_bytes());
}
