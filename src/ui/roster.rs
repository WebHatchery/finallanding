//! Direct access to the people on the map.
use super::actions::{Selection, UiAction};
use super::art::Art;
use super::context::*;
use super::theme::*;
use crate::agents::Agent;
use crate::data::{game_data, Need};
use crate::state::play::PlayState;
use macroquad::prelude::*;

const WIDTH: f32 = 222.0;
const ROW: f32 = 76.0;
const LIMIT: usize = 11;

pub(super) fn expression(x: f32, y: f32, mood: f32) {
    let color = level_color(mood);
    draw_circle(x, y, 11.0, color);
    for dx in [-3.5, 3.5] {
        draw_circle(x + dx, y - 2.5, 1.5, PANEL_SOLID);
    }
    let curve = if mood >= 60.0 {
        2.5
    } else if mood < 30.0 {
        -2.5
    } else {
        0.0
    };
    for dx in [-4.5, 4.5] {
        draw_line(
            x + dx,
            y + 3.0 - curve * 0.5,
            x,
            y + 3.0 + curve * 0.5,
            2.0,
            PANEL_SOLID,
        );
    }
}

fn preview(agent: &Agent, y: f32) {
    let data = game_data();
    let x = PAD + WIDTH + 10.0;
    let rect = Rect::new(x, y.min(824.0), 382.0, 162.0);
    panel_solid(rect);
    let x = x + 16.0;
    let y = rect.y + 12.0;
    label_fit(
        &format!(
            "{} · {}",
            agent.name(),
            data.label(agent.activity.label_key())
        ),
        x,
        y,
        350.0,
        TEXT_BODY,
        ACCENT,
    );
    let mut needs = Need::ALL;
    needs.sort_by(|a, b| agent.needs.get(*a).total_cmp(&agent.needs.get(*b)));
    for (i, need) in needs.iter().take(2).enumerate() {
        let value = agent.needs.get(*need);
        let top = y + 34.0 + i as f32 * 28.0;
        label(
            data.label(&format!("need_{}", need.key())),
            x,
            top,
            TEXT_BODY,
            TEXT,
        );
        meter(
            Rect::new(x + 140.0, top + 7.0, 206.0, 9.0),
            value / 100.0,
            level_color(value),
        );
    }
    if let Some(thought) = agent
        .mind
        .thoughts
        .iter()
        .max_by(|a, b| a.mood.abs().total_cmp(&b.mood.abs()))
    {
        let text = data
            .thought(&thought.id)
            .map_or_else(|| data.label(&thought.id), |t| t.text.as_str());
        paragraph(text, x, y + 94.0, 350.0, TEXT_SMALL, TEXT);
    } else if let Some(goal) = agent.ambition_def() {
        label_fit(&goal.name, x, y + 94.0, 350.0, TEXT_BODY, TEXT);
    }
}

pub fn draw(ui: &mut Ui, art: &Art, play: &PlayState) {
    let data = game_data();
    let count = play.sim.present().count();
    let top = TOP_BAR_HEIGHT + 12.0;
    let header = Rect::new(PAD, top, WIDTH, 46.0);
    let title = format!(
        "{}  {}      {}",
        data.label("tool_colonists"),
        count,
        if play.roster_open { "-" } else { "+" }
    );
    ui.action_button(header, &title, Tone::Quiet, true, UiAction::ToggleRoster);
    if !play.roster_open {
        return;
    }
    for (index, a) in play.sim.present().take(LIMIT).enumerate() {
        let y = top + 50.0 + ROW * index as f32;
        let row = Rect::new(PAD, y, WIDTH, ROW - 4.0);
        let selected = play.selection == Some(Selection::Agent(a.id));
        let hovered = ui.hovered(row);
        draw_rectangle(
            row.x,
            y,
            row.w,
            row.h,
            if selected || hovered {
                PANEL_HOVER
            } else {
                PANEL
            },
        );
        art.draw_portrait(a.portrait, a.hue, Rect::new(PAD + 6.0, y + 6.0, 60.0, 60.0));
        if selected {
            draw_rectangle(PAD, y, 4.0, row.h, ACCENT);
        }
        label_fit(
            &a.given_name,
            PAD + 76.0,
            y + 10.0,
            104.0,
            TEXT_LARGE,
            if selected { ACCENT } else { TEXT },
        );
        label_fit(
            data.label(a.activity.label_key()),
            PAD + 76.0,
            y + 41.0,
            138.0,
            TEXT_SMALL + 1.0,
            TEXT_DIM,
        );
        expression(PAD + 200.0, y + 23.0, a.mood);
        if a.health.ill
            || a.health.hp < 50.0
            || a.mental_break.is_some()
            || a.needs.get(Need::Food) < 20.0
            || a.needs.get(Need::Warmth) < 20.0
        {
            draw_circle(PAD + 59.0, y + 55.0, 12.0, BAD);
            label_centered("!", PAD + 59.0, y + 44.0, TEXT_BODY, PANEL_SOLID);
        }
        if hovered {
            preview(a, y);
        }
        if ui.hit(row) {
            if selected {
                ui.act(UiAction::JumpTo(a.tile));
            } else {
                ui.act(UiAction::Select(Selection::Agent(a.id)));
            }
        }
    }
    if count > LIMIT {
        ui.action_button(
            Rect::new(PAD, top + 50.0 + ROW * LIMIT as f32, WIDTH, 44.0),
            &format!("+ {} {}", count - LIMIT, data.label("people_short")),
            Tone::Quiet,
            true,
            UiAction::Open(super::actions::Overlay::Colonists),
        );
    }
}
