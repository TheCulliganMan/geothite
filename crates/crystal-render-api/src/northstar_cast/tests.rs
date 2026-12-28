use std::collections::HashSet;

use super::{CAST, find};

#[test]
fn every_regional_walker_has_one_valid_design() {
    let mut sources = HashSet::new();
    for design in CAST {
        let id = design.source;
        assert!(
            id.starts_with("mn_") && sources.insert(id),
            "invalid or duplicate {id}"
        );
        assert_eq!(find(id).map(|look| look.source), Some(id));
        for scale in [design.height, design.width] {
            assert!(scale.is_finite() && scale > 0.0, "{id} scale {scale}");
        }
        for color in [
            design.skin,
            design.hair_color,
            design.top,
            design.bottom,
            design.trim,
            design.accent,
            design.boots,
        ] {
            assert!(color <= 0xffffff, "{id} invalid RGB swatch {color:#x}");
        }
    }
    assert!(sources.remove("mn_player_m") && sources.remove("mn_player_f"));
    assert_eq!(
        sources.len(),
        80,
        "regional NPCs, excluding the player bases"
    );
    assert!(
        find("officer").is_none(),
        "stock actors keep their own artwork"
    );
}

#[test]
fn six_distinct_frames_per_walker_keep_the_head_still_and_move_the_feet() {
    let mut frames = HashSet::new();
    for design in CAST {
        let sheet = design.walking_sheet(None);
        let id = design.source;
        for (facing, other) in design.alternate_strides(None).iter().enumerate() {
            let step = &sheet[facing + 3];
            assert_eq!(&step[..10 * 16 * 4], &other[..10 * 16 * 4], "{id} turned");
            assert_ne!(&step[14 * 16 * 4..], &other[14 * 16 * 4..], "{id} slid");
            assert_connected(other.as_chunks::<4>().0, id, 6 + facing);
        }
        for (pose, frame) in sheet.iter().enumerate() {
            assert!(
                frames.insert(*frame),
                "{id} pose {pose} repeats another frame"
            );
            let pixels = frame.as_chunks::<4>().0;
            assert!(
                pixels.iter().all(|pixel| matches!(pixel[3], 0 | 255)),
                "{id} pose {pose} has a partially transparent pixel"
            );
            assert!(
                pixels[15 * 16..].iter().any(|p| p[3] != 0),
                "{id} pose {pose} floats"
            );
            assert_connected(pixels, id, pose);
        }
        for facing in 0..3 {
            let idle = &sheet[facing];
            let step = &sheet[facing + 3];
            assert_eq!(
                &idle[..10 * 16 * 4],
                &step[..10 * 16 * 4],
                "{id} facing {facing} head moved"
            );
            assert_ne!(
                &idle[14 * 16 * 4..],
                &step[14 * 16 * 4..],
                "{id} facing {facing} feet stayed still"
            );
        }
    }
}

fn assert_connected(pixels: &[[u8; 4]], id: &str, pose: usize) {
    // Include diagonal neighbors so a one-pixel curve such as a wheel rim is continuous.
    let first = pixels
        .iter()
        .position(|p| p[3] != 0)
        .expect("walking sprite reaches the ground");
    let mut pending = vec![first];
    let mut visited = [false; 16 * 16];
    while let Some(index) = pending.pop() {
        if visited[index] || pixels[index][3] == 0 {
            continue;
        }
        visited[index] = true;
        let (x, y) = (index % 16, index / 16);
        for row in y.saturating_sub(1)..=(y + 1).min(15) {
            for col in x.saturating_sub(1)..=(x + 1).min(15) {
                pending.push(row * 16 + col);
            }
        }
    }
    for (i, pixel) in pixels.iter().enumerate() {
        assert!(
            pixel[3] == 0 || visited[i],
            "{id} pose {pose} detached pixel at {},{}",
            i % 16,
            i / 16
        );
    }
}

#[test]
fn team_ice_uniforms_keep_eyes_rank_and_complete_contact_frames() {
    let roles = ["mn_portrait_ice_agent", "mn_portrait_ice_operative", "mn_portrait_ice_enforcer",
        "mn_ice_dax", "mn_ice_tova", "mn_ice_bell"];
    let mut unique = HashSet::new();
    for role in roles {
        let d = find(role).expect("shared ICE design");
        let sheet = d.walking_sheet(None);
        let alt = d.alternate_strides(None);
        for (pose, frame) in sheet.iter().chain(alt.iter()).enumerate() {
            let pixels = frame.as_chunks::<4>().0;
            assert_connected(pixels, role, pose);
            assert!(pixels[15*16..].iter().any(|p| p[3] != 0));
            assert!(unique.insert(*frame), "{role} reused a pose");
        }
        // Keep the two single-pixel dark pupils separated by skin. The surrounding
        // face is flesh and natural shade, not two oversized white goggles.
        let front=sheet[0].as_chunks::<4>().0;
        let left=if role=="mn_portrait_ice_operative" {7} else {6};
        let outline=[0x20,0x1c,0x24,255];
        let skin=[((d.skin>>16)&255) as u8,((d.skin>>8)&255) as u8,(d.skin&255) as u8,255];
        assert_eq!(front[6*16+left],outline);
        assert_eq!(front[6*16+left+1],skin);
        assert_eq!(front[6*16+left+2],outline);
        for at in [left-1,left+3] {
            let color=front[6*16+at];
            assert_eq!(color[3],255);
            assert!(color[0]>color[1]&&color[1]>color[2]);
            assert_ne!(color,[255,250,250,255]);
        }
        assert!(sheet[1].as_chunks::<4>().0.iter().any(|&p|p==[0xd4,0xb8,0x79,255]));
        for facing in 0..3 {
            assert_eq!(&sheet[facing][..10*16*4], &sheet[facing+3][..10*16*4]);
            assert_ne!(&sheet[facing][14*16*4..], &sheet[facing+3][14*16*4..]);
        }
        for facing in 0..2 {
            assert_eq!(&sheet[facing+3][..10*16*4], &alt[facing][..10*16*4]);
            assert_ne!(&sheet[facing+3][14*16*4..], &alt[facing][14*16*4..]);
        }
    }
    assert_eq!(unique.len(), 48);
    assert_eq!(super::team_ice_source("mn_ice_agent"), Some("mn_portrait_ice_agent"));
    assert_eq!(super::team_ice_source("rocket"), None);
    assert_eq!(super::team_ice_source("officer"), None);
}


#[test]
fn major_leaders_retain_distinct_faces_and_clothing_in_each_stride() {
    for (id, x, y, expected) in [
        ("mn_elite_flint", 4, 10, [255, 250, 250, 255]),
        ("mn_leader_orlis", 5, 11, [255, 250, 250, 255]),
        ("mn_leader_norek", 7, 10, [255, 250, 250, 255]),
    ] {
        let sheet = find(id).unwrap().walking_sheet(None);
        // Their distinctive rear costume details are visible in both gait frames.
        for pose in [1, 4] {
           let i = (y * 16 + x) * 4;
           assert_eq!(&sheet[pose][i..i+4], &expected, "{id} rear silhouette");
        }
    }
}
