//! Expeditions overlay: known sites, the volunteer call, parties in the
//! field and past reports.

use crate::data::{fill_template, game_data};
use crate::sim::commands::Command;
use crate::sim::expeditions::available_sites;
use crate::state::play::PlayState;
use crate::ui::actions::UiAction;
use crate::ui::context::*;
use crate::ui::theme::*;
use crate::world::Calendar;
use macroquad::prelude::*;

fn danger_color(danger: f32) -> Color {
    if danger < 0.3 {
        GOOD
    } else if danger < 0.55 {
        WARN
    } else {
        BAD
    }
}

fn sites(ui: &mut Ui, play: &PlayState, rect: Rect) {
    let data = game_data();
    let sites = available_sites(&play.sim);
    let Some(site) = sites
        .iter()
        .find(|s| Some(s.id.as_str()) == play.destination.as_deref())
        .or(sites.first())
    else {
        label(
            data.label("nothing_recorded"),
            rect.x,
            rect.y,
            TEXT_BODY,
            TEXT_DIM,
        );
        return;
    };
    heading(data.label("sites"), rect.x, rect.y);
    for (index, option) in sites.iter().enumerate() {
        let row = Rect::new(rect.x, rect.y + 36.0 + index as f32 * 65.0, 316.0, 54.0);
        super::choice(
            ui,
            row,
            &option.name,
            site.id == option.id,
            UiAction::Destination(option.id.clone()),
        );
    }
    let card = super::inset(Rect::new(rect.x + 342.0, rect.y, rect.w - 342.0, rect.h));
    label(&site.name, card.x, card.y, TEXT_HEADING, TEXT);
    let y = card.y + 56.0;
    paragraph(&site.description, card.x, y, card.w, TEXT_BODY, TEXT_DIM);
    let freshness = play.sim.colony.expeditions.reward_factor(&site.id);
    let danger = fill_template(
        data.label("danger"),
        &[("percent", &format!("{:.0}", site.danger * 100.0))],
    );
    label(
        &danger,
        card.x,
        y + 120.0,
        TEXT_LARGE,
        danger_color(site.danger),
    );
    let days = fill_template(
        data.label("days"),
        &[("days", &format!("{:.1}", site.days))],
    );
    label(&days, card.x + 210.0, y + 120.0, TEXT_LARGE, TEXT);
    let yield_text = fill_template(
        data.label("yield"),
        &[("percent", &format!("{:.0}", freshness * 100.0))],
    );
    label(
        &yield_text,
        card.x,
        y + 202.0,
        TEXT_BODY,
        if freshness > 0.6 { TEXT } else { WARN },
    );
    let mut rewards: Vec<String> = site
        .rewards
        .iter()
        .map(|(r, _)| data.label(r.key()).to_owned())
        .collect();
    if site.relics > 0.0 {
        rewards.push(data.label("relics").to_owned());
    }
    if site.recruits {
        rewards.push(data.label("survivors").to_owned());
    }
    if site.reveals_tech {
        rewards.push(data.label("knowledge").to_owned());
    }
    paragraph(
        &rewards.join(" · "),
        card.x,
        y + 242.0,
        card.w,
        TEXT_BODY,
        CYAN,
    );
    if play.sim.colony.expeditions.call.is_none() {
        ui.action_button(
            Rect::new(card.x, card.bottom() - 56.0, card.w, 56.0),
            data.label("call_volunteers"),
            Tone::Primary,
            true,
            UiAction::Command(Command::OpenExpedition(site.id.clone())),
        );
    }
}

fn status(ui: &mut Ui, play: &PlayState, rect: Rect) {
    let data = game_data();
    let expeditions = &play.sim.colony.expeditions;
    let mut y = rect.y;
    heading(data.label("in_progress"), rect.x, y);
    y += 30.0;
    if let Some(call) = &expeditions.call {
        let site = data
            .expedition_site(&call.site)
            .map(|s| s.name.clone())
            .unwrap_or_default();
        label(
            &fill_template(data.label("calling_for"), &[("site", &site)]),
            rect.x,
            y,
            TEXT_BODY,
            ACCENT,
        );
        y += 30.0;
        let names: Vec<String> = call
            .volunteers
            .iter()
            .filter_map(|id| play.sim.agent(*id))
            .map(|a| a.given_name.clone())
            .collect();
        let text = if names.is_empty() {
            data.label("no_volunteers_yet").to_owned()
        } else {
            names.join(", ")
        };
        y += paragraph(&text, rect.x, y, rect.w, TEXT_SMALL + 1.0, TEXT_DIM) + 6.0;
        paragraph(
            data.label("volunteer_help"),
            rect.x,
            y,
            rect.w,
            TEXT_SMALL,
            TEXT_FAINT,
        );
        y += 48.0;
        let cancel = Rect::new(rect.x, y, 200.0, 46.0);
        ui.action_button(
            cancel,
            data.label("cancel_call"),
            Tone::Danger,
            true,
            UiAction::Command(Command::CancelExpedition),
        );
        y += 60.0;
    }
    for active in &expeditions.active {
        let site = data
            .expedition_site(&active.site)
            .map(|s| s.name.clone())
            .unwrap_or_default();
        let back = (active.return_tick / Calendar::ticks_per_day()) + 1;
        let names: Vec<String> = active
            .members
            .iter()
            .filter_map(|id| play.sim.agent(*id))
            .map(|a| a.given_name.clone())
            .collect();
        let text = fill_template(
            data.label("party_away"),
            &[
                ("site", &site),
                ("names", &names.join(", ")),
                ("day", &back.to_string()),
            ],
        );
        y += paragraph(&text, rect.x, y, rect.w, TEXT_BODY, CYAN) + 10.0;
    }
    if expeditions.call.is_none() && expeditions.active.is_empty() {
        label(data.label("no_parties"), rect.x, y, TEXT_BODY, TEXT_DIM);
        y += 30.0;
    }
    y += 20.0;
    if expeditions.reports.is_empty() {
        return;
    }
    heading(data.label("reports"), rect.x, y);
    y += 30.0;
    for report in expeditions.reports.iter().rev() {
        if y + paragraph_height(&report.summary, rect.w - 80.0, TEXT_SMALL) > rect.bottom() {
            break;
        }
        label(
            &format!("{} {}", data.label("day"), report.day),
            rect.x,
            y,
            TEXT_SMALL,
            TEXT_FAINT,
        );
        y += paragraph(
            &report.summary,
            rect.x + 80.0,
            y,
            rect.w - 80.0,
            TEXT_SMALL,
            TEXT_DIM,
        ) + 8.0;
    }
}

pub(super) fn has_updates(play: &PlayState) -> bool {
    let trips = &play.sim.colony.expeditions;
    trips.call.is_some() || !trips.active.is_empty() || !trips.reports.is_empty()
}

pub fn draw(ui: &mut Ui, play: &PlayState, content: Rect) {
    if !play.sim.world.built().any(|s| s.def().expedition) {
        paragraph(
            game_data().label("needs_gate"),
            content.x,
            content.y + 20.0,
            content.w,
            TEXT_LARGE,
            WARN,
        );
        return;
    }
    if !has_updates(play) {
        sites(ui, play, content);
        return;
    }
    let split = content.w * 0.59;
    sites(
        ui,
        play,
        Rect::new(content.x, content.y, split - 30.0, content.h),
    );
    status(
        ui,
        play,
        Rect::new(content.x + split, content.y, content.w - split, content.h),
    );
}
