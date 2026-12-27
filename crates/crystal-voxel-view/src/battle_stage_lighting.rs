//! Isolated physically coherent stage lighting for native freestanding
//! Northstar combat. The shared source-row key and retained map lighting
//! are deliberately unchanged. No effects, animation, combat or HUD data.
use super::*;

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
    // A stable world-space key is the actual sun/room source. Sky bounce
    // fills shadowed faces and a much weaker directional reflection separates
    // the silhouette. Never attach lights to a moving attack camera.
    match environment {
        Meadow=>Rig {
            ambient:[0.95,0.97,1.0],cd_m2:2650.0,
            key:lamp([1.0,0.94,0.84],11500.0,[-7.,12.,8.]),
            fill:lamp([0.88,0.94,1.0],3000.0,[10.,5.,8.]),
            rim:lamp([1.0,0.97,0.89],2950.0,[8.,6.,-11.]),
        },
        Forest=>Rig {
            ambient:[0.87,0.94,0.95],cd_m2:2150.0,
            key:lamp([1.0,0.91,0.78],9200.0,[-6.,14.,7.]),
            fill:lamp([0.78,0.90,0.96],1800.0,[10.,7.,5.]),
            rim:lamp([0.98,1.0,0.88],2200.0,[9.,9.,-10.]),
        },
        Ice=>Rig {
            // Cool broad sky over pale snow and a restrained neutral sun.
            // Do not bleach blue/white Pok?mon into a pale flat silhouette.
            ambient:[0.87,0.94,1.0],cd_m2:2250.0,
            key:lamp([0.97,0.98,1.0],10300.0,[-9.,11.,7.]),
            fill:lamp([0.73,0.85,1.0],2050.0,[11.,7.,5.]),
            rim:lamp([1.0,0.95,0.85],2350.0,[8.,7.,-11.]),
        },
        Water=>Rig {
            ambient:[0.83,0.94,1.0],cd_m2:2150.0,
            key:lamp([1.0,0.95,0.85],11100.0,[-8.,12.,7.]),
            fill:lamp([0.70,0.87,1.0],2250.0,[10.,6.,6.]),
            rim:lamp([0.87,0.98,1.0],2300.0,[8.,7.,-11.]),
        },
        Cave=>Rig {
            ambient:[0.83,0.90,1.0],cd_m2:2050.0,
            key:lamp([1.0,0.89,0.75],7400.0,[-8.,10.,10.]),
            fill:lamp([0.76,0.86,1.0],1700.0,[10.,6.,4.]),
            rim:lamp([0.79,0.89,1.0],1850.0,[7.,5.,-10.]),
        },
        Interior=>Rig {
            ambient:[1.0,0.96,0.91],cd_m2:2350.0,
            key:lamp([1.0,0.92,0.80],8500.0,[-6.,14.,7.]),
            fill:lamp([0.88,0.94,1.0],1850.0,[10.,8.,5.]),
            rim:lamp([1.0,0.96,0.88],1450.0,[8.,9.,-10.]),
        },
    }
}
fn color(c:[f32;3])->Color {Color::srgb(c[0],c[1],c[2])}
fn legacy_layers()->RenderLayers {
    RenderLayers::from_layers(&[BATTLE_LAYER,BATTLE_ROW_LAYERS[0],BATTLE_ROW_LAYERS[1]])
}
fn row_layers()->RenderLayers {
    RenderLayers::from_layers(&BATTLE_ROW_LAYERS)
}
fn native_free_stage(frame:&VisualBattleFrame,status:&BattleViewStatus,
    scene:&BattleScene,terrain:&EncounterTerrain)->bool {
    !cfg!(target_arch="wasm32")
        && status.prepared && frame.active && !frame.use_source_scene
        && frame.map_id.starts_with("Mn")
        && (frame.doubles.is_some() || !terrain.accepted())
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
    terrain:Res<EncounterTerrain>,
    layout:Res<BattleSceneLayout>,
    mut key_layers:Query<&mut RenderLayers,(With<BattleLight>,Without<StageLight>)>,
    mut camera:Query<&mut AmbientLight,With<BattleCamera>>,
    mut lights:Query<(&StageLight,&mut DirectionalLight,&mut Transform,&mut Visibility,
        &mut bevy::light::CascadeShadowConfig),Without<BattleLight>>,
) {
    let active=native_free_stage(&frame,&status,&scene,&terrain);
    let profile=profile(frame.environment);
    // Keep the shared, unmodified legacy key visible to actor-row capture.
    // It lights the main camera again immediately on a retained-map battle.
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
    let shadows=std::env::var("CRYSTAL_BATTLE_SHADOWS").as_deref()!=Ok("off");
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
