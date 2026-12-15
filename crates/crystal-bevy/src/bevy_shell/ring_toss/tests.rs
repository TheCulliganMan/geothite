use std::io::Write;
use std::path::PathBuf;

use anyhow::Result;
use crystal_core::input::GameButton::{A, B, Down, Left, Right, Up};

use super::{Game, Landing, Phase, REST};

#[test]
fn depth_wind_and_a_grazing_rim_all_affect_scoring() {
    let mut game = Game::new();
    for (aim, power, expected) in [
        (0, 50, Landing::Right),
        (-7, 50, Landing::Left),
        (-3, 42, Landing::Short),
        (-3, 58, Landing::Long),
        (-3, 43, Landing::On),
        (-2, 55, Landing::Right),
        (-2, 54, Landing::On),
    ] {
        game.aim = aim;
        game.power = power;
        assert_eq!(game.landing(), expected);
        game.phase = Phase::Rest;
        assert_eq!(game.score(), u8::from(expected == Landing::On));
        assert_eq!(game.render().len(), 160 * 144 * 4);
    }
}

#[test]
fn power_can_be_timed_or_set_without_a_clock() {
    let mut game = Game::new();
    for button in [Left, Left, Left, A] {
        game.input(button);
    }
    game.tick(150);
    let mut precise = Game::new();
    for button in [Left, Left, Left, Up, Up, Up, Up, Up, Up, Down] {
        precise.input(button);
    }
    precise.tick(3000);
    assert_eq!(precise.power, 50);
    for state in [&mut game, &mut precise] {
        state.input(A);
    }
    assert_eq!(game, precise);
    for button in [Left, Right, Up, Down] {
        game.input(button);
    }
    assert_eq!(game, precise, "launch locks in the throw");
    game.input(A);
    precise.tick(usize::from(REST));
    assert_eq!(game, precise);
    assert_eq!(game.score(), 1);
    game.input(A);
    game.input(A);
    game.input(A);
    game.tick(90);
    assert_eq!(game.landing(), Landing::Short);
    assert_eq!(game.score(), 1, "a miss leaves the first ring in place");
    assert_eq!(game.input(B), Some(false));
}

#[test]
fn every_aim_and_power_extreme_stays_inside_the_board() {
    for first_on in [false, true] {
        for aim in [-8, 0, 8] {
            for power in [0, 50, 100] {
                let mut game = Game {
                    first_on,
                    throws: 0,
                    aim,
                    power,
                    phase: Phase::Set,
                };
                game.render();
                game.input(A);
                for frame in [0, 20, 42, 47, 55, 67] {
                    game.phase = Phase::Flight(frame);
                    game.render();
                }
            }
        }
    }
}

#[test]
fn advertised_power_band_matches_full_clearance_in_both_winds() {
    let mut game = Game::new();
    assert!(game.lines().contains("Up/Down sets power directly."));
    assert!(game.lines().contains("Aim farther left."));
    for first in [false, true] {
        game.first_on = first;
        for aim in -8..=8 {
            game.aim = aim;
            let band = game.power_band();
            for power in 0..=100 {
                game.power = power;
                let (x, z) = game.offset();
                let clears = x * x + z * z <= 49;
                assert_eq!(
                    band.as_ref().is_some_and(|span| span.contains(&power)),
                    clears
                );
                assert_eq!(game.landing() == Landing::On, clears);
            }
        }
    }
    game.aim = 4;
    assert!(game.lines().contains("Power range 43-57."));
    game.aim = 5;
    assert!(game.lines().contains("Power range 46-54."));
    game.aim = 0;
    assert!(game.lines().contains("Aim farther right."));
}

fn launch(game: &mut Game) {
    let (direction, count) = if game.first_on { (Right, 4) } else { (Left, 3) };
    for _ in 0..count {
        game.input(direction);
    }
    for _ in 0..5 {
        game.input(Up);
    }
    game.input(A);
}

#[test]
fn exit_preserves_a_winning_release_but_never_scores_an_unthrown_ring() {
    let mut game = Game::new();
    launch(&mut game);
    assert_eq!(game.clone().input(B), Some(false));
    game.input(A);
    game.input(A);
    launch(&mut game);
    assert_eq!(game.throws, 2);
    for phase in [Phase::Set, Phase::Aim, Phase::Swing { rising: false }] {
        game.phase = phase;
        assert_eq!(game.input(B), Some(false));
    }
    for frame in 0..REST {
        game.phase = Phase::Flight(frame);
        assert_eq!(game.input(B), Some(true), "winning flight frame {frame}");
    }
    assert!(game.lines().contains("PERFECT!"));
    game.phase = Phase::Flight(0);
    game.power = 72;
    assert_eq!(game.input(B), Some(false), "off-target throw");
}

#[test]
fn retry_keeps_the_prize_but_only_two_throws_earn_the_ribbon() {
    let mut game = Game::new();
    for button in [A, A, A, A] {
        game.input(button);
    }
    assert_eq!(game.throws, 1);
    launch(&mut game);
    game.tick(usize::from(REST));
    game.input(A);
    launch(&mut game);
    game.tick(usize::from(REST));
    assert!(game.lines().contains("Throws 3."));
    assert!(!game.lines().contains("PERFECT!"));
    assert_eq!(game.input(A), Some(true));
}

pub(super) fn frames() -> Vec<(&'static str, Vec<u8>)> {
    let mut game = Game::new();
    let mut captures = vec![("toss-aim", game.render())];
    launch(&mut game);
    game.tick(23);
    captures.push(("toss-flight", game.render()));
    game.tick(usize::from(REST));
    captures.push(("toss-first", game.render()));
    game.input(A);
    for button in [Right, Right, Right, A] {
        game.input(button);
    }
    game.tick(39);
    captures.push(("toss-power", game.render()));
    game.tick(11);
    game.input(A);
    game.tick(usize::from(REST));
    assert!(game.perfect());
    captures.push(("toss-perfect", game.render()));
    captures
}

/// Capture the actual 60 Hz RGBA buffer before desktop or browser scaling.
#[test]
fn ring_toss_miss_retry_and_two_ringers() -> Result<()> {
    let mut game = Game::new();
    let mut recording = if let Some(dir) = std::env::var_os("CRYSTAL_GRANDSTAND_CAPTURE") {
        let dir = PathBuf::from(dir);
        std::fs::create_dir_all(&dir)?;
        Some(std::io::BufWriter::new(std::fs::File::create(
            dir.join("toss.rgba"),
        )?))
    } else {
        None
    };
    for frame in 0..600 {
        game.tick(1);
        let button = match frame {
            30 | 80 | 195 | 240 | 290 | 400 | 466 | 516 => Some(A),
            205 | 213 | 221 => Some(Left),
            412 | 422 | 432 | 442 => Some(Right),
            _ => None,
        };
        if let Some(button) = button {
            assert_eq!(game.input(button), None);
        }
        match frame {
            160 => assert_eq!(game.landing(), Landing::Right),
            365 => assert_eq!(game.score(), 1),
            590 => assert_eq!(game.score(), 2),
            _ => {}
        }
        if let Some(file) = &mut recording {
            file.write_all(&game.render())?;
        }
    }
    if let Some(file) = &mut recording {
        file.flush()?;
    }
    assert_eq!(game.clone().input(B), Some(true));
    assert_eq!(game.input(A), Some(true));
    Ok(())
}
