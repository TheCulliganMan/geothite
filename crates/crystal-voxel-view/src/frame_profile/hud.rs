//! Optional native UI. Take a short copy under a nonblocking lock, then draw
//! at 5 Hz. Sampling never waits for the UI or advances the game clock.
use std::collections::{BTreeMap, VecDeque};
use std::sync::{LazyLock, Mutex};

use bevy::prelude::*;
use bevy::time::Real;

use super::{BUDGET_MS, Frame, ms};

const COUNT: usize = 60;

#[derive(Default, Clone)]
struct Recent {
    gaps: VecDeque<f64>,
    main: f64,
    render: f64,
    gpu: Option<(String, f64)>,
    scene: &'static str,
    jobs: Vec<&'static str>,
    pipelines: usize,
    upload: usize,
}

static RECENT: LazyLock<Mutex<Recent>> = LazyLock::new(Default::default);

pub(super) fn push(frame: &Frame) {
    let Ok(mut history) = RECENT.try_lock() else { return };
    if let Some(gap) = frame.interval_ms {
        if history.gaps.len() == COUNT {
            history.gaps.pop_front();
        }
        history.gaps.push_back(gap);
    }
    history.main = ms(frame.update.phases[0]);
    history.render = ms(frame.phases[0]);
    history.scene = frame.update.scene;
    history.jobs.clear();
    history.jobs.extend(frame.jobs().map(|(name, _)| name));
    history.pipelines = frame.pipelines_waiting;
    history.upload = frame.update.uploads.bytes;
}

pub(super) fn gpu(passes: &BTreeMap<String, f64>) {
    if let Ok(mut history) = RECENT.try_lock() {
        history.gpu = passes.iter().max_by(|a, b| a.1.total_cmp(b.1)).map(|(path, &ms)| {
            (path.rsplit('/').nth(1).unwrap_or(path).to_owned(), ms)
        });
    }
}

#[derive(Resource)]
struct Panel {
    visible: bool,
    next: f64,
    root: Option<Entity>,
}

#[derive(Component)]
struct Label;

#[derive(Component)]
struct Bar(usize);

pub(super) fn install(app: &mut App) {
    *RECENT.lock().unwrap_or_else(|e| e.into_inner()) = Recent::default();
    app.insert_resource(Panel {
        visible: std::env::var("GEOTHITE_FRAME_HUD").as_deref() == Ok("1"),
        next: 0.,
        root: None,
    }).add_systems(Update, draw);
}

fn draw(
    mut commands: Commands,
    mut panel: ResMut<Panel>,
    keys: Option<Res<ButtonInput<KeyCode>>>,
    time: Res<Time<Real>>,
    mut labels: Query<&mut Text, With<Label>>,
    mut bars: Query<(&Bar, &mut Node, &mut BackgroundColor)>,
) {
    if keys.is_some_and(|k| k.just_pressed(KeyCode::Backquote)
        && k.any_pressed([KeyCode::ControlLeft, KeyCode::ControlRight]))
    {
        panel.visible = !panel.visible;
        panel.next = 0.;
    }
    if !panel.visible {
        if panel.root.is_some() && let Some(root) = panel.root.take() {
            commands.entity(root).despawn();
        }
        return;
    }
    if panel.root.is_none() {
        let root = commands.spawn((
            Node {
                position_type: PositionType::Absolute, right: px(12.), top: px(12.),
                padding: UiRect::all(px(10.)), flex_direction: FlexDirection::Column,
                row_gap: px(6.), width: px(322.), ..default()
            },
            BackgroundColor(Color::srgba(0.025, 0.045, 0.07, 0.92)),
            GlobalZIndex(10_000),
            bevy::ui::FocusPolicy::Pass,
        )).with_children(|root| {
            root.spawn((Label, Text::new(""), TextFont::from_font_size(14.),
                TextColor(Color::srgb(0.9, 0.95, 1.))));
            root.spawn(Node { height: px(50.), align_items: AlignItems::End,
                column_gap: px(1.), ..default() }).with_children(|chart| {
                for index in 0..COUNT {
                    chart.spawn((Bar(index), Node { width: px(4.), height: px(0.), ..default() },
                        BackgroundColor(Color::NONE)));
                }
            });
        }).id();
        panel.root = Some(root);
        return;
    }
    let now = time.elapsed_secs_f64();
    if now < panel.next { return; }
    panel.next = now + 0.2;
    let Ok(history) = RECENT.try_lock().map(|h| h.clone()) else { return };
    let total = history.gaps.iter().sum::<f64>();
    if total <= 0. { return; }
    let fps = history.gaps.len() as f64 * 1000. / total;
    let peak = history.gaps.iter().copied().fold(0., f64::max);
    let gpu = history.gpu.map_or_else(|| "unavailable".into(),
        |(name, value)| format!("{name}  {value:.1} ms"));
    let jobs = if history.jobs.is_empty() { "idle".into() } else { history.jobs.join(", ") };
    for mut text in &mut labels {
        text.0 = format!(
            "{fps:.1} fps    peak {peak:.1} ms    {}\nMain {:.1} ms    Render {:.1} ms\nGPU pass   {gpu}\n{} KiB staged    {} pipelines waiting\nJobs   {jobs}",
            history.scene, history.main, history.render, history.upload / 1024, history.pipelines,
        );
    }
    for (bar, mut node, mut color) in &mut bars {
        let Some(i) = bar.0.checked_sub(COUNT - history.gaps.len()) else { continue };
        let gap = history.gaps[i];
        node.height = px(gap.clamp(1., 50.) as f32);
        color.0 = if gap > 50. {
            Color::srgb(1., 0.31, 0.29)
        } else if gap > BUDGET_MS {
            Color::srgb(1., 0.73, 0.25)
        } else {
            Color::srgb(0.22, 0.86, 0.72)
        };
    }
}
