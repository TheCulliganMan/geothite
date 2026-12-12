//! Local transforms relative to the same grounded actor as the hands.

use bevy::math::{Quat, Vec3, vec3};
use bevy::prelude::Transform;

use super::TownGesture;

#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq)]
pub(super) enum Piece {
    Pennant(u32),
    Balloon,
    Foldout,
    Basket,
    Loaf,
    Cookie,
    Pretzel,
    Berries,
    Rope,
    Curds,
    Posy,
    Cocoa,
    RootBeer,
    Pot,
    Can,
    Drops,
    Pad,
    Pencil,
    Rod,
    Line,
    Creel,
    Glasses,
    Apples,
    Corn,
    Timber,
    Granite,
    Books,
}

pub(super) const ROD_TIP: Vec3 = vec3(0.06, 1.42, 0.085);
pub(super) const SPOUT: Vec3 = vec3(0.54, 0.09, 0.);

fn pennant(map: &str) -> Piece {
    Piece::Pennant(match map {
        "MnWinona" | "MnStPaul" | "MnBrainerd" => 0xef4935,
        "MnMankato" | "MnMinneapolis" | "MnDuluth" => 0xa057e4,
        "MnDetroitLakes" | "MnMilleLacs" | "MnGrandMarais" => 0x218feb,
        "MnEly" | "MnInternationalFalls" | "MnBemidji" => 0x11afa7,
        _ => 0xf58e13,
    })
}

fn cargo(map: &str, slot: u32) -> Piece {
    match (map, slot) {
        ("MnMinneapolis", 12) => Piece::Books,
        ("MnStateFairgrounds", 1) => Piece::Corn,
        ("MnStateFairgrounds", 44 | 46 | 52) | ("MnStCloud", _) => Piece::Granite,
        ("MnStateFairgrounds", 51)
        | (
            "MnDuluth" | "MnGrandMarais" | "MnGrandRapids" | "MnBoundaryWaters" | "MnLeechLake",
            _,
        ) => Piece::Timber,
        _ => Piece::Apples,
    }
}

pub(super) type Parts = [Option<(Piece, Transform)>; 3];

pub(super) fn parts(action: TownGesture, map: &str, slot: u32, [left, right]: [Vec3; 2]) -> Parts {
    let mut out = [None; 3];
    let mut put = |index: usize, piece, origin, rotation| {
        out[index] = Some((
            piece,
            Transform::from_translation(origin).with_rotation(rotation),
        ));
    };
    let middle = (left + right) * 0.5;
    let level = Quat::IDENTITY;
    match action {
        TownGesture::Wave | TownGesture::Cheer => {
            let balloon = map == "MnStateFairgrounds" && slot == 58;
            let piece = if balloon {
                Piece::Balloon
            } else {
                pennant(map)
            };
            let wave = (right.y - 1.7) * if balloon { 0.13 } else { 0.29 };
            put(0, piece, right, Quat::from_rotation_z(wave));
        }
        TownGesture::Point => put(0, Piece::Foldout, right, Quat::from_rotation_x(-0.31)),
        TownGesture::Offer => {
            let sample = match (map, slot) {
                ("MnStateFairgrounds", 0) => Piece::Cookie,
                ("MnStateFairgrounds", 2) => Piece::Pretzel,
                ("MnStateFairgrounds", 3 | 40) => Piece::Curds,
                ("MnStateFairgrounds", 43 | 45) => Piece::Posy,
                ("MnMinneapolis", 17) => Piece::RootBeer,
                ("MnMinneapolis", 18) | ("MnStateFairgrounds", 50) => Piece::Berries,
                ("MnMinneapolis", 19) | ("MnBrainerd", 3) => Piece::Rope,
                _ => Piece::Loaf,
            };
            put(0, Piece::Basket, left, level);
            put(1, sample, right, Quat::from_rotation_z(0.09));
        }
        TownGesture::WarmHands => {
            let cup = if map == "MnStateFairgrounds" {
                Piece::RootBeer
            } else {
                Piece::Cocoa
            };
            put(0, cup, middle, level);
        }
        TownGesture::Lift => put(0, cargo(map, slot), middle, level),
        TownGesture::Sketch => {
            put(0, Piece::Pad, left, Quat::from_rotation_x(-0.32));
            put(
                1,
                Piece::Pencil,
                right,
                Quat::from_rotation_z((right.y - left.y) * 0.8),
            );
        }
        TownGesture::Tend => {
            let pour = ((right.y - 1.97) / 0.335).clamp(0., 1.);
            let tilt = Quat::from_rotation_z(-0.46 * pour);
            put(0, Piece::Pot, left, level);
            put(1, Piece::Can, right, tilt);
            if pour > 0.15 {
                let start = right + tilt * SPOUT;
                let delta = left + vec3(-0.13, 0.09, 0.) - start;
                let weight = ((pour - 0.15) / 0.7).clamp(0.01, 1.);
                out[2] = Some((
                    Piece::Drops,
                    Transform::from_translation(start)
                        .with_rotation(Quat::from_rotation_arc(Vec3::Y, delta.normalize()))
                        .with_scale(vec3(weight, delta.length(), weight)),
                ));
            }
        }
        TownGesture::Reel => {
            let rise = left.y - 1.72;
            let angle = Quat::from_rotation_x(0.55 - 0.52 * rise);
            put(0, Piece::Rod, left, angle);
            put(
                1,
                Piece::Line,
                left + angle * ROD_TIP,
                Quat::from_rotation_x(-0.29 + rise * 0.34),
            );
            put(2, Piece::Creel, right, level);
        }
        TownGesture::LookUp => {
            let yaw = middle.x * 1.75;
            put(
                0,
                Piece::Glasses,
                middle,
                Quat::from_rotation_y(yaw) * Quat::from_rotation_x((2.65 - middle.y) * 0.51),
            );
        }
    }
    out
}
