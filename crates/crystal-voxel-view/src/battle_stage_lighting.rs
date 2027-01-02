//! Native Northstar lighting for both retained locations and standalone
//! arenas. Keep the separate light used for source-row capture intact.
use super::*;
use crate::day_cycle::DayCycle;
use crystal_render_api::{VisualFrontierVenue, VisualOutdoorWeather, VisualWorldClock};

#[derive(Clone,Copy,Debug,PartialEq,Eq,Component)]
pub(super) enum StageLight { Key, Fill, Rim }

#[derive(Clone,Copy,Debug)]
struct Lamp {
    color:[f32;3],
    lux:f32,
    from:Vec3,
}
#[derive(Clone,Copy,Debug)]
struct Rig {
    ambient:[f32;3],
    cd_m2:f32,
    key:Lamp,
    fill:Lamp,
    rim:Lamp,
}
fn lamp(color:[f32;3],lux:f32,from:[f32;3])->Lamp {
    Lamp {color,lux,from:Vec3::from_array(from)}
}
fn profile(environment:VisualBattleEnvironment)->Rig {
    use VisualBattleEnvironment::*;
    // Keep fill low across the ground to pick up vertical relief and
    // shaded faces. The higher key still defines the floor and cast shadows.
    // Never attach lights to a moving attack camera.
    match environment {
        Meadow=>Rig {
            ambient:[0.95,0.97,1.0],cd_m2:2650.0,
            key:lamp([1.0,0.94,0.84],11500.0,[-7.,12.,8.]),
            fill:lamp([0.88,0.94,1.0],3000.0,[10.,3.,8.]),
            rim:lamp([1.0,0.97,0.89],2950.0,[8.,6.,-11.]),
        },
        Forest=>Rig {
            ambient:[0.87,0.94,0.95],cd_m2:2150.0,
            key:lamp([1.0,0.91,0.78],9200.0,[-6.,14.,7.]),
            fill:lamp([0.78,0.90,0.96],1800.0,[10.,4.,5.]),
            rim:lamp([0.98,1.0,0.88],2200.0,[9.,9.,-10.]),
        },
        Ice=>Rig {
            // Cool broad sky over pale snow and a restrained neutral sun.
            // Do not bleach blue/white Pok?mon into a pale flat silhouette.
            ambient:[0.87,0.94,1.0],cd_m2:2250.0,
            key:lamp([0.97,0.98,1.0],10300.0,[-9.,11.,7.]),
            fill:lamp([0.73,0.85,1.0],2050.0,[11.,4.,5.]),
            rim:lamp([1.0,0.95,0.85],2350.0,[8.,7.,-11.]),
        },
        Water=>Rig {
            ambient:[0.83,0.94,1.0],cd_m2:2150.0,
            key:lamp([1.0,0.95,0.85],11100.0,[-8.,12.,7.]),
            fill:lamp([0.70,0.87,1.0],2250.0,[10.,3.,6.]),
            rim:lamp([0.87,0.98,1.0],2300.0,[8.,7.,-11.]),
        },
        Cave=>Rig {
            ambient:[0.83,0.90,1.0],cd_m2:2050.0,
            key:lamp([1.0,0.89,0.75],7400.0,[-8.,10.,10.]),
            fill:lamp([0.76,0.86,1.0],1700.0,[10.,3.5,4.]),
            rim:lamp([0.79,0.89,1.0],1850.0,[7.,5.,-10.]),
        },
        Interior=>Rig {
            ambient:[1.0,0.96,0.91],cd_m2:2350.0,
            key:lamp([1.0,0.92,0.80],8500.0,[-6.,14.,7.]),
            fill:lamp([0.88,0.94,1.0],1850.0,[10.,4.5,5.]),
            rim:lamp([1.0,0.96,0.88],1450.0,[8.,9.,-10.]),
        },
    }
}
/// One field sample for both the lamps and the atmosphere. Enclosed and
/// fixed-palette locations keep their environment-specific light.
#[derive(Clone, Copy)]
pub(super) struct Outdoor {
    cycle: DayCycle,
    pub(super) second: u32,
    cover: f32,
}

impl Outdoor {
    pub(super) fn sample(
        frame: &VisualBattleFrame,
        clock: Option<&VisualWorldClock>,
        weather: Option<&VisualOutdoorWeather>,
    ) -> Option<Self> {
        let lighthouse = frame.frontier == Some(VisualFrontierVenue::Lighthouse);
        if (!lighthouse && !crate::minnesota::outdoors(&frame.map_id)) || matches!(
            frame.environment, VisualBattleEnvironment::Interior | VisualBattleEnvironment::Cave
        ) {
            return None;
        }
        let seconds = clock?.seconds_of_day()?;
        let mut cycle = DayCycle::northstar_at_seconds(seconds);
        cycle.direction = crate::north_light::direction(seconds);
        // The host already resolves weather-changing moves against the
        // regional precipitation. Do not infer rain from a snowy arena.
        let cover = crate::sky::forecast_cover(weather);
        Some(Self {
            cycle,
            second: seconds,
            cover,
        })
    }

    pub(super) fn horizon(self, base: Color) -> Color {
        let horizon = self.cycle.horizon;
        // Preserve local lake and canopy hues at noon. At night their bright
        // daytime clear color would leave a line behind the dark ridges.
        let daylight = ((self.cycle.direct_gain - 0.45) / 0.55).clamp(0., 1.);
        let sky = horizon.mix(&base, daylight * daylight);
        crate::sky::storm_color(sky, self.cover)
    }

    fn illuminate(self, mut rig: Rig) -> Rig {
        let tint = |base: [f32; 3], light: Color, fraction: f32| {
            let base = color(base).to_linear();
            let light = light.to_linear();
            let channel = |value: f32, gain: f32| value * (1. + (gain - 1.) * fraction);
            let paint = Color::linear_rgb(
                channel(base.red, light.red),
                channel(base.green, light.green),
                channel(base.blue, light.blue),
            ).to_srgba();
            [paint.red, paint.green, paint.blue]
        };
        let cycle = self.cycle;
        let cloud = self.cover;
        rig.ambient = tint(rig.ambient, cycle.ambient, 0.68);
        rig.cd_m2 *= (0.25 + 0.75 * cycle.ambient_gain) * (1. + 0.14 * cloud);
        rig.key.color = tint(rig.key.color, cycle.direct, 0.78 - 0.34 * cloud);
        rig.key.lux *= cycle.direct_gain * (1. - 0.46 * cloud);
        // Keep the sun on the field's arc with enough elevation to clear
        // the surrounding trees even in the low morning and evening light.
        rig.key.from = cycle
            .direction
            .normalize()
            .lerp(rig.key.from.normalize(), 0.26)
            .normalize();
        // The eastern sun used to line up with the fill, leaving both lamps
        // on the same cheek. Sweep the bounce across the front of the stage
        // as the sun crosses overhead, keeping its elevation and energy.
        let reach = rig.fill.from.x.hypot(rig.fill.from.z);
        let lateral = (-1.8 * rig.key.from.x).clamp(-1.0, 1.0);
        rig.fill.from.x *= lateral;
        rig.fill.from.z = (reach * reach - rig.fill.from.x * rig.fill.from.x)
            .max(0.0)
            .sqrt();
        rig.fill.color = tint(rig.fill.color, cycle.ambient, 0.49);
        rig.fill.lux *= 0.48 + 0.52 * cycle.ambient_gain + 0.12 * cloud;
        rig.rim.color = tint(rig.rim.color, cycle.direct, 0.58);
        rig.rim.lux *= (0.4 + 0.6 * cycle.direct_gain) * (1. - 0.24 * cloud);
        rig
    }
}

fn color(c:[f32;3])->Color {Color::srgb(c[0],c[1],c[2])}

fn venue_profile(frame: &VisualBattleFrame) -> Rig {
    if let Some(venue) = frame.frontier {
        // Keep the front light neutral for team colors. Pick up the hearth,
        // instrument screens or canopy bulbs on the back edge of each body.
        let mut rig = profile(frame.environment);
        rig.rim = match venue {
            VisualFrontierVenue::Lodge => lamp([1., 0.56, 0.27], 3550., [0., 4., -9.]),
            VisualFrontierVenue::Lab => lamp([0.45, 0.95, 1.], 3200., [6., 5., -9.]),
            VisualFrontierVenue::Arena => lamp([0.71, 0.88, 1.], 3600., [-8., 10., -9.]),
            VisualFrontierVenue::Grandstand => lamp([1., 0.77, 0.45], 3100., [7., 6., -9.]),
            VisualFrontierVenue::Lighthouse => rig.rim,
        };
        return rig;
    }
    if frame.environment == VisualBattleEnvironment::Cave && frame.soudan.is_some() {
        // The work lamps pick up the front of the cage and its brass plate.
        // A cooler edge keeps dark coats legible against the exposed rock.
        return Rig {
            ambient: [0.87, 0.94, 1.0],
            cd_m2: 2460.0,
            key: lamp([1.0, 0.91, 0.77], 9450.0, [-6., 10., 11.]),
            fill: lamp([0.91, 0.94, 1.0], 2950.0, [10., 4., 7.]),
            rim: lamp([0.65, 0.90, 1.0], 3070.0, [6., 5., -11.]),
        };
    }
    if frame.environment == VisualBattleEnvironment::Ice
        && let Some(ice) = crate::mesh::glacier::chamber(&frame.map_id)
    {
        // Keep the same underground exposure as the neighboring gallery.
        // Only the reflected rim takes on the color of this chamber's ice.
        let mut rig = profile(VisualBattleEnvironment::Cave);
        let hue = ice.vein / ice.vein.max_element().max(0.01);
        rig.key.color = [0.97, 0.97, 1.0];
        rig.rim.color = Vec3::ONE.lerp(hue, 0.48).to_array();
        return rig;
    }
    profile(frame.environment)
}

fn legacy_layers()->RenderLayers {
    RenderLayers::from_layers(&[BATTLE_LAYER,BATTLE_ROW_LAYERS[0],BATTLE_ROW_LAYERS[1]])
}
fn row_layers()->RenderLayers {
    RenderLayers::from_layers(&BATTLE_ROW_LAYERS)
}
pub(super) fn native_scene(frame: &VisualBattleFrame, status: &BattleViewStatus,
    scene: &BattleScene) -> bool {
    !cfg!(target_arch="wasm32")
        && status.prepared && frame.active && !frame.use_source_scene
        && frame.map_id.starts_with("Mn")
        && scene.quality == BattleRenderQuality::Native
        && !scene.vertex_lighting && !scene.software_renderer
}
fn cascade(distance:f32)->bevy::light::CascadeShadowConfig {
    // Quantized near-stage coverage: one real shadow map, rather than
    // multiple repeated passes over the entire battle backdrop. Camera
    // sweeps within a bin do not recreate the cascade.
    let far=((distance.max(0.0)+16.0)/8.0).ceil().mul_add(8.0,0.0).clamp(32.0,80.0);
    CascadeShadowConfigBuilder {
        num_cascades:1,
        maximum_distance:far,
        first_cascade_far_bound:far,
        ..default()
    }.build()
}

pub(super) fn setup(mut commands:Commands) {
    for role in [StageLight::Key,StageLight::Fill,StageLight::Rim] {
        commands.spawn((
            role,
            DirectionalLight {
                color:Color::WHITE,
                illuminance:0.0,
                shadow_maps_enabled:false,
                shadow_depth_bias:0.015,
                shadow_normal_bias:0.6,
                ..default()
            },
            cascade(12.0),
            Transform::from_xyz(-7.,12.,8.).looking_at(Vec3::ZERO,Vec3::Y),
            Visibility::Hidden,
            RenderLayers::layer(BATTLE_LAYER),
        ));
    }
}

pub(super) fn sync(
    frame:Res<VisualBattleFrame>,
    status:Res<BattleViewStatus>,
    scene:Res<BattleScene>,
    layout:Res<BattleSceneLayout>,
    mut key_layers:Query<&mut RenderLayers,(With<BattleLight>,Without<StageLight>)>,
    mut camera:Query<&mut AmbientLight,With<BattleCamera>>,
    mut lights:Query<(&StageLight,&mut DirectionalLight,&mut Transform,&mut Visibility,
        &mut bevy::light::CascadeShadowConfig),Without<BattleLight>>,
) {
    let _trace = crate::loading_trace::span("battle.lighting", || serde_json::json!({}));
    let active = native_scene(&frame, &status, &scene);
    let base = venue_profile(&frame);
    let profile = scene.outdoor.map_or(base, |outdoor| outdoor.illuminate(base));
    // Keep the shared, unmodified legacy key visible to actor-row capture.
    // It lights the main camera again immediately on the legacy render path.
    let layers=if active {row_layers()}else{legacy_layers()};
    for mut key in &mut key_layers {
        key.set_if_neq(layers.clone());
    }
    let (ambient,brightness)=if active {(color(profile.ambient),profile.cd_m2)}
        else {(Color::WHITE,5000.0)};
    for mut view in &mut camera {
        if view.color!=ambient {view.color=ambient;}
        if view.brightness!=brightness {view.brightness=brightness;}
    }
    static SHADOWS: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    let shadows = *SHADOWS.get_or_init(|| std::env::var("CRYSTAL_BATTLE_SHADOWS").as_deref() != Ok("off"));
    for (role,mut source,mut pose,mut visible,mut config) in &mut lights {
        visible.set_if_neq(if active {Visibility::Visible}else{Visibility::Hidden});
        let cast=active && *role==StageLight::Key && shadows;
        if source.shadow_maps_enabled!=cast {source.shadow_maps_enabled=cast;}
        if !active {continue;}
        let lamp=match role {
            StageLight::Key=>profile.key,
            StageLight::Fill=>profile.fill,
            StageLight::Rim=>profile.rim,
        };
        if source.color!=color(lamp.color) {source.color=color(lamp.color);}
        if source.illuminance!=lamp.lux {source.illuminance=lamp.lux;}
        pose.set_if_neq(Transform::from_translation(lamp.from).looking_at(Vec3::ZERO,Vec3::Y));
        if cast {
            let desired=cascade(layout.distance);
            if config.bounds!=desired.bounds { *config=desired; }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_environment_has_a_real_key_and_bounded_support_lights() {
        for environment in [VisualBattleEnvironment::Meadow,VisualBattleEnvironment::Forest,
            VisualBattleEnvironment::Ice,VisualBattleEnvironment::Water,
            VisualBattleEnvironment::Cave,VisualBattleEnvironment::Interior] {
            let p=profile(environment);
            assert!((1500.0..3000.0).contains(&p.cd_m2));
            assert!(p.key.lux>=p.fill.lux*3.0 && p.key.lux>=p.rim.lux*3.0);
            assert!(p.key.from.y>0.0 && p.fill.from.y>0.0 && p.rim.from.y>0.0);
            assert!(p.key.from.z>0.0 && p.rim.from.z<0.0);
            assert!((p.key.from.normalize().dot(p.rim.from.normalize())).abs()<0.8);
        }
        assert!(profile(VisualBattleEnvironment::Ice).key.color[2]>
            profile(VisualBattleEnvironment::Meadow).key.color[2]);
        assert!(profile(VisualBattleEnvironment::Water).fill.color[2]>
            profile(VisualBattleEnvironment::Water).fill.color[0]);
    }

    #[test]
    fn sky_fill_stays_opposite_the_sun_at_a_stable_height() {
        let frame = VisualBattleFrame {
            map_id: Arc::from("MnR01C00R00"),
            environment: VisualBattleEnvironment::Meadow,
            ..default()
        };
        let base = profile(frame.environment);
        for hour in [7, 12, 17] {
            let clock = VisualWorldClock {
                minute_of_day: Some(hour * 60),
                second_of_minute: 0,
            };
            let sky = Outdoor::sample(&frame, Some(&clock), None).expect("outdoor route");
            let rig = sky.illuminate(base);
            assert!(rig.key.from.x * rig.fill.from.x < 0.0);
            assert!(rig.fill.from.z > 0.0);
            let elevation = rig.fill.from.normalize().y;
            assert!((elevation - base.fill.from.normalize().y).abs() < 1e-5);
        }
    }

    #[test]
    fn high_native_stage_never_changes_row_key_or_leaks_into_retained_source_views() {
        if cfg!(target_arch="wasm32"){return;}
        let mut app=App::new();
        let mut scene=BattleScene::default();
        scene.quality=BattleRenderQuality::Native;
        scene.vertex_lighting=false;
        scene.software_renderer=false;
        app.insert_resource(scene)
            .insert_resource(VisualBattleFrame{
                active:true,map_id:Arc::from("MnR01C00R00"),
                environment:VisualBattleEnvironment::Ice,..default()
            })
            .insert_resource(BattleViewStatus{prepared:true,..default()})
            .init_resource::<EncounterTerrain>()
            .init_resource::<BattleSceneLayout>()
            .add_systems(Startup,setup)
            .add_systems(Update,sync);
        let key=app.world_mut().spawn((BattleLight,legacy_layers())).id();
        let camera=app.world_mut().spawn((BattleCamera,AmbientLight {
            brightness:5000.0,..default()
        })).id();
        app.update();
        assert_eq!(app.world().get::<RenderLayers>(key),Some(&row_layers()));
        assert_eq!(app.world().get::<AmbientLight>(camera).unwrap().brightness,2250.0);
        {
            let world=app.world_mut();
            let lights:Vec<_>=world.query::<(&StageLight,&Visibility,&RenderLayers,&DirectionalLight)>()
                .iter(world).map(|(role,vis,layers,light)|(*role,*vis,layers.clone(),light.shadow_maps_enabled)).collect();
            assert_eq!(lights.len(),3);
            for (role,vis,layers,shadows) in lights {
                assert_eq!(vis,Visibility::Visible);
                assert_eq!(layers,RenderLayers::layer(BATTLE_LAYER));
                if role!=StageLight::Key{assert!(!shadows);}
            }
        }
        app.world_mut().resource_mut::<VisualBattleFrame>().map_id=Arc::from("Route29");
        app.update();
        assert_eq!(app.world().get::<RenderLayers>(key),Some(&legacy_layers()));
        assert_eq!(app.world().get::<AmbientLight>(camera).unwrap().brightness,5000.0);
        let world=app.world_mut();
        assert!(world.query::<(&StageLight,&Visibility,&DirectionalLight)>().iter(world)
            .all(|(_,v,d)|*v==Visibility::Hidden&&!d.shadow_maps_enabled));
    }
}
