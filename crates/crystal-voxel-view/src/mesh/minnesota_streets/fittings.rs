//! Cast fittings stand in the rear half of the matched notice square.
//! Their anchor is at street level, behind the original inscription.

use std::sync::OnceLock;

use bevy::math::{Quat, Vec3};

use super::Fixture;
use crate::city_lights;
use crate::mesh::{SurfaceMeshData, housewares};
use crate::model_storage::{include_model, pieces};

fn kit() -> &'static pieces::Collection {
    static KIT: OnceLock<pieces::Collection> = OnceLock::new();
    KIT.get_or_init(|| {
        pieces::read(include_model!("models/northstar_furnishings/moorings.glb"), 42_000)
            .expect("embedded street fittings are a valid Blender collection")
    })
}

pub(super) fn place(
    out: &mut SurfaceMeshData,
    fixture: Fixture,
    at: Vec3,
    scale: Vec3,
    snow: bool,
) {
    let parts = kit();
    let unit = scale / 8.;
    let (body, cap, light) = match fixture {
        Fixture::Lanterns => ("Twin", Some("TwinSnow"), Some("TwinGlass")),
        Fixture::Clock => ("StreetClock", Some("StreetClockSnow"), Some("ClockGlass")),
        Fixture::Ring => ("Buoy", Some("BuoySnow"), None),
        Fixture::Banner(_) => ("Ensign", Some("EnsignSnow"), Some("EnsignGlass")),
        Fixture::Windsock => ("SockPost", None, None),
        Fixture::Flowers => ("Trough", Some("TroughSnow"), None),
        Fixture::Mailbox => ("Letters", Some("LettersSnow"), None),
    };
    let put = |out: &mut SurfaceMeshData, name: &str| {
        housewares::place(out, &parts[name], at, unit, Quat::IDENTITY, false);
    };
    put(out, body);
    if let Some(top) = cap.filter(|_| snow) {
        put(out, top);
    }
    if let Some(name) = light {
        // Only the rectangular glazed panes cast light on the pavement.
        let first = out.positions.len();
        put(out, name);
        let end = out.positions.len();
        city_lights::mark_window(out, first..end, first, false);
    }
    match fixture {
        Fixture::Clock => {
            let center = at + Vec3::new(0., 24.584, 2.428) * unit;
            housewares::dial(out, &parts["StationDial"], center, unit, Quat::IDENTITY, 0., 5.431);
        }
        Fixture::Banner(color) => {
            // Sewn stars share the moving hem. Keep the town dye local
            // to the two woven bands and preserve the original gold thread.
            for name in ["Cloth", "Embroidery"] {
                parts[name].append(out, at, unit, Quat::IDENTITY, |p, _, ink, _| {
                    let pigment = if name == "Cloth" {
                        Vec3::from_array(color) * (0.72 + 0.47 * ink.z)
                    } else {
                        ink
                    };
                    let hem = (26.331 - p.y / unit.y) / 9.484;
                    (pigment, [86_754., hem.clamp(0., 1.)])
                });
            }
        }
        Fixture::Windsock => {
            housewares::pennant(out, &parts["Sock"], at, unit, Quat::IDENTITY, -2.616, 9.746);
        }
        Fixture::Flowers if !snow => put(out, "Phlox"),
        _ => {}
    }
}
