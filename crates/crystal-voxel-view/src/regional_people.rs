//! Northstar costume matches. Keep the source painting for any character
//! whose cut, headwear and equipment aren't represented by a fitted rig.
use super::character_meshes::CharacterKind;

pub(crate) struct Costume {
    pub source: &'static str,
    pub kind: CharacterKind,
    pub color: [u8; 3],
}

// These are the cloth swatches from the corresponding Northstar portraits.
const COSTUMES: &[Costume] = &[
    Costume {
        source: "mn_leader_norek",
        kind: CharacterKind::Captain,
        color: [59, 74, 150],
    },
    Costume {
        source: "mn_portrait_officer",
        kind: CharacterKind::Officer,
        color: [68, 70, 179],
    },
    Costume {
        source: "mn_portrait_fisher",
        kind: CharacterKind::Fisher,
        color: [47, 91, 173],
    },
];

pub(crate) fn costume(source: &str) -> Option<&'static Costume> {
    COSTUMES.iter().find(|look| look.source == source)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::battle_view::trainers;
    use crate::new_bark_actors::{authored_source, character_meshes};

    #[test]
    fn northstar_costumes_match_in_field_and_battle() {
        for look in COSTUMES {
            assert_eq!(authored_source(look.source), Some(look.source));
            let model = crate::northstar_people::Model::find(look.source).expect("dedicated model");
            let expected = Some(CharacterKind::Northstar(model));
            assert_eq!(character_meshes::kind_for_source(look.source), expected);
            assert_eq!(trainers::kind(look.source), expected);
            assert!(crate::npc_uniform::supported(look.kind));
            let base = crate::npc_appearance::look(look.kind);
            let mut sample = base.shirt.to_vec();
            sample.push(255);
            sample.extend_from_within(..);
            let painted = crate::npc_uniform::painting_for(look.kind, &sample, (1, 2), look.color);
            assert_eq!(painted[..4], sample[..4], "head must keep its painting");
            assert_eq!(painted[4..7], look.color);
        }
        assert!(costume("captain").is_none());
        assert!(costume("mn_leader_norek_extra").is_none());
        assert!(trainers::kind("mn_unmatched").is_none());
    }
}
