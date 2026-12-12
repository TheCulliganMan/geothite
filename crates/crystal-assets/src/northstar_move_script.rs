//! Authoring helpers shared by regional, starter and imported attacks.

pub(crate) struct Script {
    objects: &'static str,
    commands: Vec<String>,
}

impl Script {
    pub(crate) fn new(objects: &'static str) -> Self {
        Self {
            objects,
            commands: vec!["anim_1gfx BATTLE_ANIM_GFX_HIT".into()],
        }
    }

    /// Replace the active object group. The VM spends one frame executing
    /// anim_wait itself, so a three-frame cel uses an operand of two.
    pub(crate) fn pose(&mut self, objects: &[(&str, i32, i32)], frames: u8) {
        self.commands.push("anim_clearobjs".into());
        for (name, x, y) in objects {
            self.commands.push(format!(
                "anim_obj BATTLE_ANIM_OBJ_MN_{}{name}, {x}, {y}, 0",
                self.objects
            ));
        }
        self.wait(frames);
    }

    pub(crate) fn sound(&mut self, id: &str) {
        self.commands.push(format!("anim_sound 0, 1, {id}"));
    }

    /// Start a battler gesture without taking an object slot or advancing time.
    pub(crate) fn gesture(&mut self, name: &str, frames: u8, strength: u8) {
        self.commands.push(format!(
            "anim_bgeffect BATTLE_BG_EFFECT_NORTHSTAR_{name}, {frames}, BG_EFFECT_USER, {strength}"
        ));
    }

    pub(crate) fn hit(&mut self) {
        self.hit_with_sound("SFX_COMET_PUNCH");
    }

    /// Strike the target and play the contact cue on the first frame of recoil.
    pub(crate) fn hit_with_sound(&mut self, id: &str) {
        self.commands.push("anim_clearobjs".into());
        self.sound(id);
        self.commands
            .push("anim_obj BATTLE_ANIM_OBJ_HIT_YFIX, 133, 55, 0".into());
        // HIT_YFIX deletes itself after six frames.
        self.wait(6);
    }

    pub(crate) fn finish(mut self) -> Vec<String> {
        self.commands.push("anim_clearobjs".into());
        self.wait(6);
        self.commands.push("anim_ret".into());
        self.commands
    }

    fn wait(&mut self, frames: u8) {
        let delay = frames
            .checked_sub(1)
            .expect("a pose must last at least one frame");
        self.commands.push(format!("anim_wait {delay}"));
    }
}
