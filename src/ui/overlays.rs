//! Full-screen panels that replace the map focus: colony, research, people,
//! relationships, expeditions, chronicle, council and help.

pub mod chronicle;
pub mod colony;
pub mod council;
pub mod expeditions;
pub mod help;
pub mod people;
pub mod relations;
pub mod research;

use super::actions::{Overlay, UiAction};
use super::art::Art;
use super::context::*;
use super::theme::*;
use crate::data::game_data;
use crate::state::play::PlayState;
use macroquad::prelude::*;

pub fn overlay_rect() -> Rect {
    let top = TOP_BAR_HEIGHT + 12.0;
    Rect::new(
        12.0,
        top,
        VIRTUAL_WIDTH - 24.0,
        VIRTUAL_HEIGHT - TOOLBAR_HEIGHT - top - 12.0,
    )
}

fn bounds(play: &PlayState, overlay: Overlay) -> Rect {
    let mut rect = overlay_rect();
    let size = match overlay {
        Overlay::Research if play.panel_index == 0 => Some((1360.0, 882.0)),
        Overlay::Help => Some((1320.0, 544.0)),
        Overlay::Chronicle => Some((1520.0, 846.0)),
        Overlay::Colony => Some((1210.0, 716.0)),
        Overlay::Council => Some((1480.0, 850.0)),
        Overlay::Expeditions if !play.sim.world.built().any(|s| s.def().expedition) => {
            Some((1000.0, 254.0))
        }
        Overlay::Expeditions if expeditions::has_updates(play) => Some((1690.0, 806.0)),
        Overlay::Expeditions => Some((1160.0, 700.0)),
        _ => None,
    };
    if let Some((w, h)) = size {
        rect = Rect::new(rect.center().x - w * 0.5, rect.center().y - h * 0.5, w, h);
    }
    if overlay == Overlay::Colonists {
        let count = play.sim.agents.len();
        let rows = count.clamp(1, 12).div_ceil(3);
        let height = 102.0 + 186.0 * rows as f32 + if count > 12 { 64.0 } else { 0.0 };
        rect.y += (rect.h - height) * 0.5;
        rect.h = height;
    }
    rect
}

/// The left column chooses what the adjacent panel explains.
pub(super) fn choice(ui: &mut Ui, rect: Rect, name: &str, selected: bool, action: UiAction) {
    ui.action_button(
        rect,
        name,
        if selected {
            Tone::Selected
        } else {
            Tone::Normal
        },
        true,
        action,
    );
}

pub(super) fn inset(rect: Rect) -> Rect {
    panel_solid(rect);
    Rect::new(rect.x + 24.0, rect.y + 24.0, rect.w - 48.0, rect.h - 48.0)
}

/// Draw the shared frame and return the content area.
fn frame(ui: &mut Ui, rect: Rect, title: &str, subtitle: &str) -> Rect {
    ui.block(rect);
    draw_rectangle(
        rect.x,
        rect.y,
        rect.w,
        rect.h,
        Color::new(0.055, 0.065, 0.075, 0.98),
    );
    draw_rectangle_lines(rect.x, rect.y, rect.w, rect.h, 1.0, LINE_STRONG);
    label(title, rect.x + 24.0, rect.y + 16.0, TEXT_HEADING, TEXT);
    label(
        subtitle,
        rect.x + 24.0 + text_width(title, TEXT_HEADING) + 20.0,
        rect.y + 24.0,
        TEXT_BODY,
        TEXT_DIM,
    );
    let close = Rect::new(rect.x + rect.w - 150.0, rect.y + 12.0, 136.0, 46.0);
    ui.action_button(
        close,
        game_data().label("close"),
        Tone::Quiet,
        true,
        UiAction::CloseOverlay,
    );
    divider(rect.x + 16.0, rect.y + 70.0, rect.w - 32.0);
    Rect::new(rect.x + 24.0, rect.y + 86.0, rect.w - 48.0, rect.h - 102.0)
}

fn section_links(ui: &mut Ui, play: &PlayState, overlay: Overlay) {
    let colony = [
        (Overlay::Colony, "tool_colony"),
        (Overlay::Research, "tool_research"),
        (Overlay::Council, "tool_council"),
    ];
    let people = [
        (Overlay::Colonists, "tool_colonists"),
        (Overlay::Relations, "tool_relations"),
    ];
    let links = match overlay {
        Overlay::Colony | Overlay::Research | Overlay::Council => &colony[..],
        Overlay::Colonists | Overlay::Relations => &people[..],
        _ => return,
    };
    let rect = bounds(play, overlay);
    let mut x = rect.x + rect.w - 164.0;
    if overlay == Overlay::Research {
        let ready = play.panel_index == 0;
        x -= 226.0;
        ui.action_button(
            Rect::new(x, rect.y + 12.0, 216.0, 46.0),
            game_data().label(if ready { "full_tree" } else { "ready_projects" }),
            Tone::Normal,
            true,
            UiAction::PanelIndex(usize::from(ready)),
        );
    }
    for &(destination, key) in links.iter().rev() {
        if destination == overlay
            || (destination == Overlay::Council && play.sim.colony.campaign.act < 4)
        {
            continue;
        }
        x -= 166.0;
        let button = Rect::new(x, rect.y + 12.0, 156.0, 46.0);
        ui.action_button(
            button,
            game_data().label(key),
            Tone::Normal,
            true,
            UiAction::Open(destination),
        );
        let research = &play.sim.colony.research;
        if destination == Overlay::Research
            && research.focus.is_none()
            && research.active.is_none()
            && !play.sim.colony.tree.available().is_empty()
        {
            draw_circle(x + 140.0, button.center().y, 5.0, CYAN);
        }
    }
}

pub fn draw(ui: &mut Ui, art: &Art, play: &PlayState, overlay: Overlay) {
    let data = game_data();
    let rect = bounds(play, overlay);
    match overlay {
        Overlay::Colony => {
            let content = frame(
                ui,
                rect,
                data.label("tool_colony"),
                data.label("colony_subtitle"),
            );
            colony::draw(ui, play, content);
        }
        Overlay::Research => {
            let content = frame(
                ui,
                rect,
                data.label("tool_research"),
                data.label("research_subtitle"),
            );
            research::draw(ui, play, content);
        }
        Overlay::Colonists => {
            let content = frame(
                ui,
                rect,
                data.label("tool_colonists"),
                data.label("colonists_subtitle"),
            );
            people::draw(ui, art, play, content);
        }
        Overlay::Relations => {
            let content = frame(
                ui,
                rect,
                data.label("tool_relations"),
                data.label("relations_subtitle"),
            );
            relations::draw(ui, art, play, content);
        }
        Overlay::Expeditions => {
            let content = frame(
                ui,
                rect,
                data.label("tool_expeditions"),
                data.label("expeditions_subtitle"),
            );
            expeditions::draw(ui, play, content);
        }
        Overlay::Chronicle => {
            let content = frame(
                ui,
                rect,
                data.label("journal"),
                data.label("chronicle_subtitle"),
            );
            chronicle::draw(ui, play, content);
        }
        Overlay::Council => {
            let content = frame(
                ui,
                rect,
                data.label("tool_council"),
                data.label("council_subtitle"),
            );
            council::draw(ui, play, content);
        }
        Overlay::Help => {
            let content = frame(ui, rect, data.label("help"), data.label("help_subtitle"));
            help::draw(ui, play, content);
        }
    }
    section_links(ui, play, overlay);
}
