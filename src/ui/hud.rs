//! The top bar (time, resources, speed, menu) and the bottom toolbar.

use super::actions::{Overlay, UiAction};
use super::context::*;
use super::theme::*;
use crate::data::{game_data, Resource};
use crate::state::play::PlayState;
use macroquad::prelude::*;

fn date_line(play: &PlayState) -> String {
    let calendar = play.sim.calendar;
    let data = game_data();
    let year = data
        .label("year_short")
        .replace("{year}", &calendar.year().to_string());
    format!(
        "{} {} · {} {} · {:02}:{:02}",
        data.label("day"),
        calendar.day(),
        data.label(calendar.season().key()),
        year,
        calendar.hour() as u32,
        calendar.minute_of_hour(),
    )
}

fn draw_resources(ui: &mut Ui, play: &PlayState) {
    let colony = &play.sim.colony;
    let data = game_data();
    let mut x = 612.0;
    for resource in [Resource::Food, Resource::Meals, Resource::Salvage] {
        let amount = colony.stock.get(resource);
        let text = format!("{}  {amount:.0}", data.label(resource.key()));
        let rect = Rect::new(x, 5.0, 168.0, 46.0);
        let color = if ui.hovered(rect) { ACCENT } else { TEXT };
        label_fit(&text, x + 12.0, 17.0, 150.0, TEXT_BODY, color);
        if ui.hit(rect) {
            if play.overlay != Some(Overlay::Colony) {
                ui.act(UiAction::Open(Overlay::Colony));
            }
            ui.act(UiAction::PanelIndex(super::overlays::colony::STORES));
        }
        x += rect.w;
    }
    let power = &colony.power;
    if power.capacity > 0.0 || power.demand > 0.0 {
        let text = format!(
            "{}  {:.0}/{:.0}",
            data.label("power"),
            power.generated,
            power.demand
        );
        let rect = Rect::new(x, 5.0, 206.0, 46.0);
        let color = if power.generated + 0.1 < power.demand {
            BAD
        } else if ui.hovered(rect) {
            ACCENT
        } else {
            CYAN
        };
        label_fit(&text, x + 12.0, 17.0, 186.0, TEXT_BODY, color);
        if ui.hit(rect) {
            if play.overlay != Some(Overlay::Colony) {
                ui.act(UiAction::Open(Overlay::Colony));
            }
            ui.act(UiAction::PanelIndex(super::overlays::colony::STORES));
        }
    }
}

pub fn draw_top_bar(ui: &mut Ui, play: &PlayState) {
    let bar = Rect::new(0.0, 0.0, VIRTUAL_WIDTH, TOP_BAR_HEIGHT);
    ui.block(bar);
    draw_rectangle(
        bar.x,
        bar.y,
        bar.w,
        bar.h,
        Color::new(0.06, 0.07, 0.08, 0.95),
    );
    draw_line(0.0, bar.h, bar.w, bar.h, 1.0, LINE);
    let data = game_data();
    label(
        &play.sim.colony.setup.colony_name.to_uppercase(),
        PAD,
        6.0,
        TEXT_SMALL,
        ACCENT,
    );
    label(&date_line(play), PAD, 26.0, TEXT_BODY, TEXT);
    let weather = &play.sim.world.weather;
    let weather_text = format!(
        "{} {:.0}°",
        data.label(weather.current.key()),
        weather.temperature
    );
    label(
        &weather_text,
        380.0,
        16.0,
        TEXT_BODY,
        if weather.current.is_severe() {
            WARN
        } else {
            TEXT_DIM
        },
    );
    draw_resources(ui, play);
    draw_speed_controls(ui, play);
}

fn draw_speed_controls(ui: &mut Ui, play: &PlayState) {
    for index in 0..4 {
        let rect = Rect::new(VIRTUAL_WIDTH - 398.0 + index as f32 * 70.0, 6.0, 64.0, 44.0);
        let tone = if play.speed == index {
            Tone::Selected
        } else {
            Tone::Quiet
        };
        ui.action_button(rect, "", tone, true, UiAction::SetSpeed(index));
        let color = if play.speed == index { ACCENT } else { TEXT };
        let c = rect.center();
        if index == 0 {
            for dx in [-7.0, 2.0] {
                draw_rectangle(c.x + dx, c.y - 9.0, 5.0, 18.0, color);
            }
        } else {
            for i in 0..index {
                let x = c.x - index as f32 * 6.0 + i as f32 * 12.0;
                draw_triangle(
                    vec2(x, c.y - 9.0),
                    vec2(x, c.y + 9.0),
                    vec2(x + 11.0, c.y),
                    color,
                );
            }
        }
    }
    ui.action_button(
        Rect::new(VIRTUAL_WIDTH - 106.0, 6.0, 90.0, 44.0),
        game_data().label("menu"),
        Tone::Normal,
        true,
        UiAction::OpenMenu,
    );
}

pub fn draw_toolbar(ui: &mut Ui, play: &PlayState) {
    let data = game_data();
    let y = VIRTUAL_HEIGHT - TOOLBAR_HEIGHT + 10.0;
    let buttons = [
        ("tool_build", None),
        ("tool_colony", Some(Overlay::Colony)),
        ("tool_colonists", Some(Overlay::Colonists)),
        ("explore", Some(Overlay::Expeditions)),
        ("journal", Some(Overlay::Chronicle)),
    ];
    let mut x = (VIRTUAL_WIDTH - 872.0) * 0.5;
    for (key, overlay) in buttons {
        let rect = Rect::new(x, y, 168.0, 54.0);
        let active = match overlay {
            Some(Overlay::Colony) => matches!(
                play.overlay,
                Some(Overlay::Colony | Overlay::Research | Overlay::Council)
            ),
            Some(Overlay::Colonists) => {
                matches!(play.overlay, Some(Overlay::Colonists | Overlay::Relations))
            }
            Some(o) => play.overlay == Some(o),
            None => play.build_open,
        };
        let tone = if active { Tone::Selected } else { Tone::Normal };
        let action = match overlay {
            Some(o) if play.overlay == Some(o) => UiAction::CloseOverlay,
            Some(o) => UiAction::Open(o),
            None => UiAction::ToggleBuild,
        };
        ui.action_button(rect, data.label(key), tone, true, action);
        x += 176.0;
    }
    if play.overlay.is_none() {
        camera_controls(ui, play, y);
    }
}

fn camera_controls(ui: &mut Ui, play: &PlayState, y: f32) {
    let tone = if play.camera_open {
        Tone::Selected
    } else {
        Tone::Quiet
    };
    ui.action_button(
        Rect::new(PAD, y, 118.0, 54.0),
        game_data().label("camera"),
        tone,
        true,
        UiAction::ToggleCamera,
    );
    if play.camera_open {
        for (x, w, text, action) in [
            (142.0, 54.0, "-", UiAction::ZoomBy(0.8)),
            (204.0, 54.0, "+", UiAction::ZoomBy(1.25)),
            (
                266.0,
                126.0,
                game_data().label("recenter"),
                UiAction::Recenter,
            ),
        ] {
            ui.action_button(Rect::new(x, y, w, 54.0), text, Tone::Normal, true, action);
        }
    }
}
