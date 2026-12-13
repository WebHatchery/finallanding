//! The game shell: screens, the frame loop, autosave and capture scenes.

mod audio;
mod capture;
mod dispatch;

pub use capture::begin_scene as begin_capture_scene;

use crate::state::play::{PlayState, Toast};
use crate::state::save::{self, Preferences};
use crate::state::{Screen, TitleState};
use crate::ui::art::Art;
use crate::ui::context::Ui;
use crate::ui::theme::{VIRTUAL_HEIGHT, VIRTUAL_WIDTH};
use crate::ui::tracker::toast_seconds;
use crate::ui::{input, play_screen, screens};
use audio::AudioDirector;
use macroquad::prelude::*;
use macroquad_toolkit::ui::{Pointer, VirtualUi};

#[derive(Clone, Copy)]
enum InteractiveGesture {
    Pan,
    Pinch,
}

pub struct Game {
    pub screen: Screen,
    pub art: Art,
    pub preferences: Preferences,
    audio: AudioDirector,
    interactive_gesture: Option<InteractiveGesture>,
}

impl Game {
    pub fn new() -> Self {
        let interactive_gesture =
            match macroquad_toolkit::capture::env_string("TFL_INTERACTIVE_GESTURE").as_deref() {
                Some("pan") => Some(InteractiveGesture::Pan),
                Some("pinch") => Some(InteractiveGesture::Pinch),
                _ => None,
            };
        let preferences = save::load_preferences();
        macroquad_toolkit::settings::set_menu_style(crate::ui::theme::menu_style());
        macroquad_toolkit::menu::install(
            "finallanding",
            macroquad_toolkit::settings::SettingsFeatures {
                audio: true,
                fullscreen: true,
                ..Default::default()
            },
        );
        if macroquad_toolkit::capture::capture_requested("TFL") {
            set_fullscreen(false);
        }
        macroquad_toolkit::menu::set_pause_actions(&[
            macroquad_toolkit::menu::PauseAction {
                id: "help",
                label: "Help",
            },
            macroquad_toolkit::menu::PauseAction {
                id: "save",
                label: "Save Game",
            },
        ]);
        Self {
            screen: Screen::Title(TitleState {
                has_save: save::has_save(),
                message: None,
            }),
            art: Art::load(),
            preferences,
            audio: AudioDirector::new(),
            interactive_gesture,
        }
    }

    pub async fn load_audio(&mut self) {
        self.audio.load().await;
        self.audio
            .apply_settings(&macroquad_toolkit::menu::settings());
    }

    /// One frame: draw the current screen, apply what the player asked for,
    /// then advance the simulation.
    pub fn frame(&mut self, dt: f32, pointer_enabled: bool) {
        macroquad_toolkit::menu::set_in_game(matches!(self.screen, Screen::Playing(_)));
        clear_background(BLACK);
        let frame = VirtualUi::new(VIRTUAL_WIDTH, VIRTUAL_HEIGHT);
        let mut probe_camera_before = None;
        if let Screen::Playing(play) = &mut self.screen {
            if pointer_enabled {
                match self.interactive_gesture.take() {
                    Some(InteractiveGesture::Pan) => {
                        eprintln!("TFL interactive gesture probe: pan");
                        probe_camera_before = Some((play.camera.target, play.camera.zoom));
                        input::prepare_touch_probe(play, &frame, false);
                    }
                    Some(InteractiveGesture::Pinch) => {
                        eprintln!("TFL interactive gesture probe: pinch");
                        probe_camera_before = Some((play.camera.target, play.camera.zoom));
                        input::prepare_touch_probe(play, &frame, true);
                    }
                    None => input::prepare_touch(play, &frame),
                }
            } else {
                input::prepare_touch(play, &frame);
            }
        }
        let touch_claimed =
            matches!(&self.screen, Screen::Playing(play) if play.touch_frame.claimed);
        let pointer = if pointer_enabled && !touch_claimed {
            Pointer::read(|p| frame.screen_to_ui(p))
        } else {
            Pointer::default()
        };
        let wheel = if pointer_enabled {
            mouse_wheel().1
        } else {
            0.0
        };
        let mut ui = Ui::new(pointer, wheel, get_time() as f32);
        frame.begin();
        match &mut self.screen {
            Screen::Title(title) => screens::draw_title(&mut ui, &self.art, title),
            Screen::Setup(setup) => screens::draw_setup(&mut ui, &self.art, setup),
            Screen::Playing(play) => {
                play_screen::draw(&mut ui, &self.art, play, &frame);
                if !play.sim.colony.campaign.is_over() {
                    if pointer_enabled {
                        input::world_touch(&ui, play);
                        if let Some((target, zoom)) = probe_camera_before {
                            eprintln!(
                                "TFL gesture camera: target {target:?} -> {:?}, zoom {zoom:.3} -> {:.3}, eligible={:?}, ui_scale={:.3}, frame={:?}",
                                play.camera.target,
                                play.camera.zoom,
                                play.touch_map_eligible,
                                frame.scale,
                                play.touch_frame
                            );
                        }
                        input::world_pointer(&mut ui, play);
                    }
                    input::keyboard(&mut ui, play, dt);
                }
            }
        }
        set_default_camera();
        for action in ui.take_actions() {
            dispatch::apply(self, action);
        }
        if let Screen::Playing(play) = &mut self.screen {
            play.advance(dt);
            self.audio.sync_simulation(&play.sim);
            follow_selection(play);
            collect_toasts(play);
            autosave(play);
        }
    }
}

impl Game {
    /// React to the shared Escape menu.
    pub fn handle_menu(&mut self, event: macroquad_toolkit::menu::MenuEvent) {
        use crate::ui::actions::{Overlay, UiAction};
        use macroquad_toolkit::menu::MenuEvent;
        match event {
            MenuEvent::ExitToMenu => dispatch::apply(self, UiAction::SaveAndExit),
            MenuEvent::SettingsApplied(settings) => self.audio.apply_settings(&settings),
            MenuEvent::Action("help") => {
                if let Screen::Playing(play) = &mut self.screen {
                    play.overlay = Some(Overlay::Help);
                    play.scroll = 0.0;
                }
            }
            MenuEvent::Action("save") => {
                if let Screen::Playing(play) = &self.screen {
                    if let Err(error) = save::save(&play.sim) {
                        eprintln!("save failed: {error}");
                    }
                }
            }
            MenuEvent::Action(_) => {}
        }
    }
}

impl Default for Game {
    fn default() -> Self {
        Self::new()
    }
}

fn follow_selection(play: &mut PlayState) {
    if !play.follow {
        return;
    }
    if let Some(crate::ui::actions::Selection::Agent(id)) = play.selection {
        if let Some(agent) = play.sim.agent(id) {
            let target = crate::ui::camera::point_center(agent.position);
            play.camera.target += (target - play.camera.target) * 0.15;
        }
    }
}

/// Major news and changes in personal relationships surface briefly on the map.
fn collect_toasts(play: &mut PlayState) {
    let entries = &play.sim.colony.chronicle.entries;
    if play.seen_entries > entries.len() {
        play.seen_entries = entries.len();
    }
    for entry in entries.iter().skip(play.seen_entries) {
        let social = entry.category == crate::colony::chronicle::Category::Relationship;
        if entry.importance >= 2 || (social && entry.importance >= 1) {
            // Keep a single recent social story so a busy group leaves room for colony news.
            if social {
                play.toasts.retain(|toast| toast.category != entry.category);
            }
            play.toasts.push(Toast {
                text: entry.text.clone(),
                category: entry.category,
                participants: entry.agents.clone(),
                born: play.clock,
            });
        }
    }
    play.seen_entries = entries.len();
    let clock = play.clock;
    play.toasts.retain(|t| clock - t.born < toast_seconds());
    let excess = play.toasts.len().saturating_sub(6);
    play.toasts.drain(..excess);
}

/// Save once per in-game day and when a run ends.
fn autosave(play: &mut PlayState) {
    let day = play.sim.calendar.day();
    if day != play.last_autosave_day {
        play.last_autosave_day = day;
        if let Err(error) = save::save(&play.sim) {
            eprintln!("autosave failed: {error}");
        }
    }
}
