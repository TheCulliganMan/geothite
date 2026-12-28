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
fn six_distinct_frames_per_walker_keep_native_head_motion_and_move_the_feet() {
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
            if super::team_ice_source(id).is_some() {
                // The selected original field bases bob exactly one pixel.
                // The crown still moves rigidly; it never stretches.
                assert!(step[..16*4].iter().all(|&p|p==0));
                assert_eq!(&idle[..5*16*4],&step[16*4..6*16*4],"{id} facing {facing} crown distorted");
            } else {
                assert_eq!(
                    &idle[..10 * 16 * 4],
                    &step[..10 * 16 * 4],
                    "{id} facing {facing} head moved"
                );
            }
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
    // Independent masks decoded from the selected tracked original 16px
    // Rocket M/Girl and Surge base banks in planning/minnesota/npcs/tamarack-ice.
    // Costume colors are original ICE art, never an entirely new tiny body.
    const AGENT_BASE: [[u16;16];6] = [
        [0x1ff8,0x3ffc,0x7ffe,0x7ffe,0x3ffc,0x3ffc,0x7ffe,0x7ffe,0x3ffc,0x3ffc,0x7ffe,0x7ffe,0x3ffc,0x1ff8,0x1ff8,0xe70],
        [0x7e0,0x1ff8,0x3ffc,0x7ffe,0x7ffe,0x3ffc,0x7ffe,0x7ffe,0x3ffc,0x3ffc,0x7ffe,0x7ffe,0x3ffc,0x1ff8,0x1ff8,0xe70],
        [0x7e0,0x1ff0,0x3ff8,0x7ffc,0x7ffe,0x3ffc,0x3ff8,0x1ff8,0xff8,0x7f0,0xfe0,0xfc0,0xfc0,0xfe0,0x7e0,0x3c0],
        [0x0,0x1ff8,0x3ffc,0x7ffe,0x7ffe,0x3ffc,0x3ffc,0x7ffe,0x7ffe,0x3ffe,0x3ffe,0x3ffc,0x3ff8,0x1ff0,0xdf0,0xe0],
        [0x0,0x7e0,0x1ff8,0x3ffc,0x7ffe,0x7ffe,0x3ffc,0x7ffe,0x7ffe,0x3ffe,0x3ffe,0x7ffc,0x7ff8,0x3ff0,0x3f0,0xe0],
        [0x0,0x7e0,0x1ff0,0x3ff8,0x7ffc,0x7ffe,0x3ffc,0x3ff8,0x1ff8,0xff8,0xff0,0xfe0,0x1ff8,0x3ffc,0x3ff8,0x1870],
    ];
    const OPERATIVE_BASE: [[u16;16];6] = [
        [0x1ff8,0x3ffc,0x7ffe,0x7ffe,0x3ffc,0x3ffc,0x3ffc,0x7ffe,0x7ffe,0x3ffc,0x3ffc,0x3ffc,0x1ff8,0xff0,0xff0,0x660],
        [0x1ff8,0x3ffc,0x7ffe,0x7ffe,0x3ffc,0x3ffc,0x3ffc,0x7ffe,0x7ffe,0x3ffc,0x3ffc,0x3ffc,0x1ff8,0xff0,0xff0,0x660],
        [0x7e0,0x1ff0,0x3ff8,0x7ffc,0x7ffe,0x3ffc,0x3ff8,0x1ff8,0x3ff8,0x3ff0,0x3fe0,0x1fc0,0xfc0,0xfe0,0x7e0,0x3c0],
        [0x0,0x1ff8,0x3ffc,0x7ffe,0x7ffe,0x3ffc,0x3ffc,0x3ffc,0x7ffe,0x7ffe,0x3ffc,0x1ffc,0xff8,0xfe0,0x7e0,0xc0],
        [0x0,0x1ff8,0x3ffc,0x7ffe,0x7ffe,0x3ffc,0x3ffc,0x3ffe,0x3ffe,0x1ffe,0x1ffc,0x1ff8,0x1ff0,0xff0,0x1f0,0x60],
        [0x0,0x7e0,0x1ff0,0x3ff8,0x7ffc,0x7ffe,0x3ffc,0x3ff8,0x3ff8,0x7ff8,0x7ff0,0x7fe0,0x3ff0,0x3ff8,0x3ff0,0x18e0],
    ];
    const ENFORCER_BASE: [[u16;16];6] = [
        [0x3c0,0xff0,0x1ff8,0x3ffc,0x3ffc,0x3ffc,0x7ffe,0x7ffe,0x7ffe,0x3ffc,0x7ffe,0x7ffe,0x3ffc,0x1ff8,0x1ff8,0xe70],
        [0x3c0,0xff0,0x1ff8,0x3ffc,0x3ffc,0x3ffc,0x7ffe,0x7ffe,0x7ffe,0x3ffc,0x7ffe,0x7ffe,0x3ffc,0x1ff8,0x1ff8,0xe70],
        [0x3c0,0xff0,0x1ff8,0x3ff8,0x3ff0,0x7ff8,0x7ff8,0x7ff8,0x3ff8,0x1ff0,0xfe0,0x7e0,0x7e0,0x3c0,0x7e0,0x3c0],
        [0x0,0x3c0,0xff0,0x1ff8,0x3ffc,0x3ffc,0x3ffc,0x7ffe,0x7ffe,0x7ffe,0x3ffc,0x3ffc,0x3ff8,0x1ff0,0x1f0,0xe0],
        [0x0,0x3c0,0xff0,0x1ff8,0x3ffc,0x3ffc,0x3ffc,0x7ffe,0x7ffe,0x7ffe,0x3ffc,0x3ff8,0x3ff8,0x1ff0,0xff0,0xe0],
        [0x0,0x3c0,0xff0,0x1ff8,0x3ff8,0x3ff0,0x7ff8,0x7ff8,0x7ff8,0x3ff8,0x1ff0,0xfe0,0x1ff0,0x3ff8,0x3ff0,0x1860],
    ];
    let roles = [
        ("mn_portrait_ice_agent",&AGENT_BASE), ("mn_portrait_ice_operative",&OPERATIVE_BASE),
        ("mn_portrait_ice_enforcer",&ENFORCER_BASE), ("mn_ice_dax",&ENFORCER_BASE),
        ("mn_ice_tova",&OPERATIVE_BASE), ("mn_ice_bell",&AGENT_BASE),
    ];
    let mut unique = HashSet::new();
    for (role, masks) in roles {
        let d = find(role).expect("shared ICE design");
        let sheet = d.walking_sheet(None);
        let alt = d.alternate_strides(None);
        for (pose, frame) in sheet.iter().chain(alt.iter()).enumerate() {
            let pixels = frame.as_chunks::<4>().0;
            assert_connected(pixels, role, pose);
            assert!(pixels[15*16..].iter().any(|p| p[3] != 0));
            assert!(unique.insert(*frame), "{role} reused pose {pose}");
            if pose < 6 {
                for y in 0..16 {
                    let actual=pixels[y*16..(y+1)*16].iter().enumerate().fold(0u16,|bits,(x,p)|bits|((p[3]!=0) as u16)<<x);
                    assert_eq!(actual,masks[pose][y],"{role} pose {pose} row {y} changed original silhouette");
                }
            }
        }
        // Two clear two-pixel pupils, separated by natural skin; standard
        // dark outline, tiny white eye corners, never enormous goggles.
        let front=sheet[0].as_chunks::<4>().0;
        let outline=[0x13,0x0e,0x2b,255];
        let skin=[((d.skin>>16)&255) as u8,((d.skin>>8)&255) as u8,(d.skin&255) as u8,255];
        for y in [7,8] {
            assert_eq!(front[y*16+6],outline);
            assert_eq!(front[y*16+9],outline);
            assert_eq!(front[y*16+7],skin);
            assert_eq!(front[y*16+8],skin);
        }
        assert_eq!(front[7*16+5],[255,250,250,255]);
        assert_eq!(front[7*16+10],[255,250,250,255]);
        assert!(sheet[1].as_chunks::<4>().0.iter().any(|&p|p==[0xd4,0xb8,0x79,255]));
        // The real head bobs one pixel on the contact frame; the pupil
        // remains intact, rather than squeezing or flailing on footfall.
        let walk=sheet[3].as_chunks::<4>().0;
        for y in [8,9] {
            assert_eq!(walk[y*16+6],outline);
            assert_eq!(walk[y*16+9],outline);
        }
        for facing in 0..3 {
            assert_ne!(&sheet[facing][14*16*4..], &sheet[facing+3][14*16*4..]);
        }
        for facing in 0..2 {
            assert_eq!(&sheet[facing+3][..11*16*4], &alt[facing][..11*16*4]);
            assert_ne!(&sheet[facing+3][14*16*4..], &alt[facing][14*16*4..]);
        }
    }
    assert_eq!(unique.len(),48);
    assert_eq!(super::team_ice_source("mn_ice_agent"),Some("mn_portrait_ice_agent"));
    assert_eq!(super::team_ice_source("rocket"),None);
    assert_eq!(super::team_ice_source("officer"),None);
}

#[test]
fn ranger_duty_looks_keep_full_native_heads_and_six_distinct_walks() {
    let mut frames=HashSet::new();
    let mut count=0;
    for d in super::EXTENDED_CAST_GROUPS.iter().flat_map(|g|g.iter())
            .filter(|d|d.source.starts_with("mn_duty_ranger_")) {
        count+=1;
        let sheet=d.walking_sheet(None);
        for (pose,frame) in sheet.iter().enumerate() {
            let pixels=frame.as_chunks::<4>().0;
            assert_connected(pixels,d.source,pose);
            assert!(frames.insert(*frame), "{} repeated pose",d.source);
            assert!(pixels[15*16..].iter().any(|p|p[3]!=0));
        }
        assert!(sheet[0].as_chunks::<4>().0[5*16..6*16].iter().filter(|p|p[3]!=0).count()>=10);
    }
    assert_eq!(count,6);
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
