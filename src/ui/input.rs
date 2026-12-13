//! World input (tap, drag, wheel) and keyboard shortcuts, turned into
//! camera movement and UI actions.

use super::actions::{Overlay, Selection, UiAction};
use super::camera::point_center;
use super::context::Ui;
use super::play_screen::is_over_fixed_ui;
use super::world_view::ghost_origin;
use super::{camera::MAX_ZOOM, camera::MIN_ZOOM};
use crate::state::play::{Drag, PlayState};
use crate::ui::theme::{VIRTUAL_HEIGHT, VIRTUAL_WIDTH};
use crate::world::Tile;
use macroquad::prelude::*;
use macroquad_toolkit::camera::CameraTransform;
use macroquad_toolkit::input::gestures::{GestureTouch, TouchGestureFrame};
use macroquad_toolkit::ui::VirtualUi;

const DRAG_THRESHOLD: f32 = 10.0;
const KEY_PAN_SPEED: f32 = 900.0;

/// What is under a screen point, most specific first.
pub fn pick(play: &PlayState, screen: Vec2) -> Option<Selection> {
    let world = play.camera.screen_to_world(screen);
    let reach = 18.0 / play.camera.zoom.max(0.5) + 6.0;
    let agent = play
        .sim
        .agents
        .iter()
        .filter(|a| a.is_present() && a.inside.is_none())
        .map(|a| (a.id, point_center(a.position).distance(world)))
        .filter(|(_, d)| *d < reach)
        .min_by(|a, b| a.1.total_cmp(&b.1));
    if let Some((id, _)) = agent {
        return Some(Selection::Agent(id));
    }
    let creature = play
        .sim
        .world
        .creatures
        .iter()
        .find(|c| point_center(c.position).distance(world) < reach * 1.3);
    if let Some(creature) = creature {
        return Some(Selection::Creature(creature.id));
    }
    let tile = play.camera.tile_at(screen);
    if let Some(structure) = play.sim.world.structure_covering(tile) {
        return Some(Selection::Structure(structure.id));
    }
    play.sim.world.map.node_on(tile).map(Selection::Node)
}

fn tap(ui: &mut Ui, play: &PlayState, screen: Vec2) {
    if let Some(tool) = &play.tool {
        let tile: Tile = play.camera.tile_at(screen);
        ui.act(UiAction::PlaceAt(ghost_origin(tool, tile)));
        return;
    }
    match pick(play, screen) {
        Some(selection) => ui.act(UiAction::Select(selection)),
        None => ui.act(UiAction::Deselect),
    }
}

/// Capture touch intent before drawing so a recognized pan or pinch cannot
/// release Macroquad's synthesized mouse pointer over a control.
pub fn prepare_touch(play: &mut PlayState, frame: &VirtualUi) {
    let touch = play.touch_gesture.update();
    prepare_touch_frame(play, frame, touch);
}

/// Exercise the normal touch-camera route with one deterministic gesture.
pub fn prepare_touch_probe(play: &mut PlayState, frame: &VirtualUi, pinch: bool) {
    let center = vec2(screen_width() * 0.5, screen_height() * 0.5);
    let touch = if pinch {
        let start = [
            GestureTouch::new(1, center - vec2(40.0, 0.0), TouchPhase::Started),
            GestureTouch::new(2, center + vec2(40.0, 0.0), TouchPhase::Started),
        ];
        play.touch_gesture.update_with(&start);
        let moved = [
            GestureTouch::new(1, center - vec2(60.0, 0.0), TouchPhase::Moved),
            GestureTouch::new(2, center + vec2(60.0, 0.0), TouchPhase::Moved),
        ];
        play.touch_gesture.update_with(&moved)
    } else {
        let start = [GestureTouch::new(1, center, TouchPhase::Started)];
        play.touch_gesture.update_with(&start);
        let moved = [GestureTouch::new(
            1,
            center + vec2(120.0, 60.0),
            TouchPhase::Moved,
        )];
        play.touch_gesture.update_with(&moved)
    };
    prepare_touch_frame(play, frame, touch);
}

fn prepare_touch_frame(play: &mut PlayState, frame: &VirtualUi, mut touch: TouchGestureFrame) {
    play.touch_center_inside = false;
    if touch.active {
        play.touch_center_inside = frame.screen_to_ui_checked(touch.center).is_some();
        let screen_center = touch.center;
        let ui_center = frame.screen_to_ui(screen_center);
        touch.pan = frame.screen_to_ui(screen_center + touch.pan) - ui_center;
        touch.center = ui_center;
    }
    play.touch_frame = touch;
}

/// Apply claimed touch motion after UI blockers are known for this frame.
pub fn world_touch(ui: &Ui, play: &mut PlayState) {
    let touch = play.touch_frame;
    let over_ui = is_over_fixed_ui(play, touch.center) || ui.is_over_ui(touch.center);
    if touch.active && play.touch_map_eligible.is_none() {
        play.touch_map_eligible = Some(play.touch_center_inside && !over_ui);
    }
    if touch.claimed {
        play.drag = None;
    }
    if touch.active
        && touch.claimed
        && play.touch_map_eligible == Some(true)
        && play.touch_center_inside
        && !over_ui
    {
        let viewport = Rect::new(0.0, 0.0, VIRTUAL_WIDTH, VIRTUAL_HEIGHT);
        if let Ok(mut camera) = CameraTransform::new(play.camera.target, play.camera.zoom) {
            if camera.apply_gesture(viewport, &touch, (MIN_ZOOM, MAX_ZOOM)) {
                play.camera.target = camera.target();
                play.camera.zoom = camera.zoom();
                play.follow = false;
                let map = &play.sim.world.map;
                play.camera.clamp(map.width, map.height);
            }
        }
    }
    if !touch.active {
        play.touch_map_eligible = None;
        play.touch_center_inside = false;
    }
}

/// Pointer handling over the map. Mutates only the camera and drag state.
pub fn world_pointer(ui: &mut Ui, play: &mut PlayState) {
    let pointer = ui.pointer;
    let over_ui = is_over_fixed_ui(play, pointer.position) || ui.is_over_ui(pointer.position);
    if !over_ui && ui.wheel.abs() > 0.01 {
        let factor = if ui.wheel > 0.0 { 1.12 } else { 1.0 / 1.12 };
        play.camera.zoom_at(factor, pointer.position);
    }
    if pointer.down {
        match &mut play.drag {
            Some(drag) => {
                let delta = pointer.position - drag.last;
                if (pointer.position - drag.start).length() > DRAG_THRESHOLD {
                    drag.moved = true;
                }
                if drag.moved {
                    play.camera.pan_screen(delta);
                    play.follow = false;
                }
                drag.last = pointer.position;
            }
            None if !over_ui => {
                play.drag = Some(Drag {
                    start: pointer.position,
                    last: pointer.position,
                    moved: false,
                });
            }
            None => {}
        }
    }
    if pointer.released {
        if let Some(drag) = play.drag.take() {
            if !drag.moved && !over_ui {
                tap(ui, play, pointer.position);
            }
        }
    } else if !pointer.down {
        play.drag = None;
    }
    if is_mouse_button_released(MouseButton::Right) {
        ui.act(if play.tool.is_some() {
            UiAction::DisarmTool
        } else {
            UiAction::Deselect
        });
    }
    let map = &play.sim.world.map;
    play.camera.clamp(map.width, map.height);
}

fn keyboard_pan(play: &mut PlayState, dt: f32) {
    let mut direction = Vec2::ZERO;
    if is_key_down(KeyCode::A) || is_key_down(KeyCode::Left) {
        direction.x -= 1.0;
    }
    if is_key_down(KeyCode::D) || is_key_down(KeyCode::Right) {
        direction.x += 1.0;
    }
    if is_key_down(KeyCode::W) || is_key_down(KeyCode::Up) {
        direction.y -= 1.0;
    }
    if is_key_down(KeyCode::S) || is_key_down(KeyCode::Down) {
        direction.y += 1.0;
    }
    if direction != Vec2::ZERO {
        play.camera.target += direction * KEY_PAN_SPEED * dt / play.camera.zoom;
        play.follow = false;
    }
}

/// Keyboard shortcuts; each mirrors a visible control.
pub fn keyboard(ui: &mut Ui, play: &mut PlayState, dt: f32) {
    if play.tutorial_step.is_some() {
        return;
    }
    keyboard_pan(play, dt);
    let shortcuts = [
        (KeyCode::Space, UiAction::TogglePause),
        (KeyCode::Key1, UiAction::SetSpeed(1)),
        (KeyCode::Key2, UiAction::SetSpeed(2)),
        (KeyCode::Key3, UiAction::SetSpeed(3)),
        (KeyCode::B, UiAction::ToggleBuild),
        (KeyCode::C, UiAction::Open(Overlay::Colony)),
        (KeyCode::R, UiAction::Open(Overlay::Research)),
        (KeyCode::P, UiAction::Open(Overlay::Colonists)),
        (KeyCode::L, UiAction::Open(Overlay::Relations)),
        (KeyCode::X, UiAction::Open(Overlay::Expeditions)),
        (KeyCode::J, UiAction::Open(Overlay::Chronicle)),
        (KeyCode::F1, UiAction::Open(Overlay::Help)),
        (KeyCode::Home, UiAction::Recenter),
        (KeyCode::Q, UiAction::ZoomBy(0.85)),
        (KeyCode::E, UiAction::ZoomBy(1.18)),
    ];
    for (key, action) in shortcuts {
        if is_key_pressed(key) {
            ui.act(action);
        }
    }
    // Escape backs out of whatever is armed, open or selected; with nothing
    // to back out of it is left for the shared menu.
    let escape_action = if play.tool.is_some() {
        Some(UiAction::DisarmTool)
    } else if play.overlay.is_some() {
        Some(UiAction::CloseOverlay)
    } else if play.build_open {
        Some(UiAction::ToggleBuild)
    } else if play.selection.is_some() {
        Some(UiAction::Deselect)
    } else {
        None
    };
    if let Some(action) = escape_action {
        if macroquad_toolkit::menu::take_escape() {
            ui.act(action);
        }
    }
}
