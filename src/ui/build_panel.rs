//! The build drawer: building categories, cards with costs and requirements,
//! and the armed placement tool.

use super::actions::UiAction;
use super::context::*;
use super::theme::*;
use crate::data::buildings::BuildingDef;
use crate::data::{game_data, BuildingCategory};
use crate::sim::commands::is_unlocked;
use crate::state::play::PlayState;
use macroquad::prelude::*;

const DRAWER_HEIGHT: f32 = 214.0;
const CARD_WIDTH: f32 = 298.0;
const CARD_HEIGHT: f32 = 128.0;

pub fn drawer_rect(play: &PlayState) -> Rect {
    let height = if play.tool.is_some() {
        90.0
    } else {
        DRAWER_HEIGHT
    };
    let width = 1560.0;
    Rect::new(
        (VIRTUAL_WIDTH - width) * 0.5,
        VIRTUAL_HEIGHT - TOOLBAR_HEIGHT - height - 8.0,
        width,
        height,
    )
}

fn summary(def: &BuildingDef) -> String {
    let data = game_data();
    let mut parts = Vec::new();
    if def.beds > 0 {
        parts.push(format!("{} {}", def.beds, data.label("beds")));
    }
    if def.storage > 0.0 {
        parts.push(format!("{:.0} {}", def.storage, data.label("storage")));
    }
    if def.power > 0.0 {
        parts.push(format!("+{:.0} {}", def.power, data.label("power")));
    } else if def.power < 0.0 {
        parts.push(format!("{:.0} {}", def.power, data.label("power")));
    }
    if def.research > 0.0 {
        parts.push(format!("{} ×{:.1}", data.label("research"), def.research));
    }
    if def.care_beds > 0 {
        parts.push(format!("{} {}", def.care_beds, data.label("care_beds")));
    }
    if def.recreation > 0.0 {
        parts.push(data.label("recreation").to_owned());
    }
    if def.heat > 0.0 {
        parts.push(data.label("heat").to_owned());
    }
    if def.farm.is_some() {
        parts.push(data.label("grows_food").to_owned());
    }
    parts.join(" · ")
}

fn draw_card(ui: &mut Ui, play: &PlayState, def: &BuildingDef, rect: Rect) {
    let data = game_data();
    let unlocked = is_unlocked(&play.sim, &def.id);
    let x = rect.x + 14.0;
    let width = rect.w - 28.0;
    if unlocked {
        draw_rectangle(
            rect.x,
            rect.y,
            rect.w,
            rect.h,
            if ui.hovered(rect) {
                PANEL_HOVER
            } else {
                PANEL_RAISED
            },
        );
    }
    label_fit(
        &def.name,
        x,
        rect.y + 12.0,
        width - 52.0,
        TEXT_BODY,
        if unlocked { TEXT } else { TEXT_DIM },
    );
    label_right(
        &format!("{}×{}", def.size[0], def.size[1]),
        rect.right() - 14.0,
        rect.y + 14.0,
        TEXT_SMALL,
        TEXT_DIM,
    );
    let benefit = summary(def);
    label_fit(
        if benefit.is_empty() {
            &def.description
        } else {
            &benefit
        },
        x,
        rect.y + 44.0,
        width,
        TEXT_SMALL,
        if unlocked { CYAN } else { TEXT_DIM },
    );
    if !unlocked {
        let tech = def
            .tech
            .as_ref()
            .and_then(|id| data.tech(id))
            .map(|t| t.name.as_str())
            .unwrap_or_default();
        paragraph(
            &fill_requires(tech),
            x,
            rect.y + 77.0,
            width,
            TEXT_SMALL,
            WARN,
        );
        return;
    }
    for (index, (resource, amount)) in def.cost_bag().nonzero().enumerate() {
        let short = play.sim.colony.stock.get(resource) < amount;
        let cost = format!("{amount:.0} {}", data.label(resource.key()));
        label_fit(
            &cost,
            x + (index % 2) as f32 * 140.0,
            rect.y + 74.0 + (index / 2) as f32 * 24.0,
            132.0,
            TEXT_SMALL,
            if short { BAD } else { TEXT },
        );
    }
    if ui.hit(rect) {
        ui.act(UiAction::ArmTool(def.id.clone()));
    }
}

fn placement(ui: &mut Ui, play: &PlayState, def: &BuildingDef, rect: Rect) {
    let data = game_data();
    let name = format!("{}   {}×{}", def.name, def.size[0], def.size[1]);
    label_fit(
        &name,
        rect.x + 20.0,
        rect.y + 12.0,
        400.0,
        TEXT_LARGE,
        ACCENT,
    );
    label_fit(
        &def.description,
        rect.x + 20.0,
        rect.y + 49.0,
        530.0,
        TEXT_SMALL,
        TEXT_DIM,
    );
    for (index, (resource, amount)) in def.cost_bag().nonzero().enumerate() {
        let x = rect.x + 580.0 + index as f32 * 172.0;
        let have = play.sim.colony.stock.get(resource);
        heading(data.label(resource.key()), x, rect.y + 14.0);
        label(
            &format!("{have:.0} / {amount:.0}"),
            x,
            rect.y + 44.0,
            TEXT_BODY,
            if have < amount { BAD } else { TEXT },
        );
    }
    ui.action_button(
        Rect::new(rect.right() - 254.0, rect.y + 18.0, 112.0, 54.0),
        data.label("back"),
        Tone::Normal,
        true,
        UiAction::DisarmTool,
    );
    ui.action_button(
        Rect::new(rect.right() - 130.0, rect.y + 18.0, 112.0, 54.0),
        data.label("close"),
        Tone::Quiet,
        true,
        UiAction::ToggleBuild,
    );
}

fn fill_requires(tech: &str) -> String {
    crate::data::fill_template(game_data().label("requires"), &[("tech", tech)])
}

pub fn draw(ui: &mut Ui, play: &PlayState) {
    let data = game_data();
    let rect = drawer_rect(play);
    ui.block(rect);
    panel_solid(rect);
    if let Some(def) = play.tool.as_deref().and_then(|id| data.building(id)) {
        placement(ui, play, def, rect);
        return;
    }
    let mut x = rect.x + 12.0;
    for category in BuildingCategory::ALL {
        let has_any = data
            .buildings
            .iter()
            .any(|b| b.category == category && b.is_player_buildable());
        if !has_any {
            continue;
        }
        let tab = Rect::new(x, rect.y + 10.0, 132.0, 44.0);
        let tone = if play.build_category == category {
            Tone::Selected
        } else {
            Tone::Quiet
        };
        let key = format!("cat_{}", category.key());
        ui.action_button(
            tab,
            data.label(&key),
            tone,
            true,
            UiAction::BuildCategory(category),
        );
        x += 138.0;
    }
    let cancel = Rect::new(rect.x + rect.w - 130.0, rect.y + 10.0, 118.0, 44.0);
    ui.action_button(
        cancel,
        data.label("close"),
        Tone::Quiet,
        true,
        UiAction::ToggleBuild,
    );
    let mut card_x = rect.x + 12.0;
    let buildings = data
        .buildings
        .iter()
        .filter(|b| b.category == play.build_category && b.is_player_buildable());
    for def in buildings {
        if card_x + CARD_WIDTH > rect.x + rect.w {
            break;
        }
        draw_card(
            ui,
            play,
            def,
            Rect::new(card_x, rect.y + 70.0, CARD_WIDTH, CARD_HEIGHT),
        );
        card_x += CARD_WIDTH + 10.0;
    }
}
