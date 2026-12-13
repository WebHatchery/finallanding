//! Colonists overlay: a roster to compare survivors and jump to one.

use crate::agents::{Agent, LifeState};
use crate::data::game_data;
use crate::state::play::PlayState;
use crate::ui::actions::{Selection, UiAction};
use crate::ui::art::Art;
use crate::ui::context::*;
use crate::ui::describe::goal_text;
use crate::ui::theme::*;
use macroquad::prelude::*;

const PAGE: usize = 12;

fn status_text(agent: &Agent) -> (String, Color) {
    let data = game_data();
    match &agent.life {
        LifeState::Present => (data.label(agent.activity.label_key()).to_owned(), TEXT_DIM),
        LifeState::Away { .. } => (data.label("away").to_owned(), CYAN),
        LifeState::Dead { day, .. } => (
            crate::data::fill_template(data.label("died_on"), &[("day", &day.to_string())]),
            BAD,
        ),
        LifeState::Departed { day } => (
            crate::data::fill_template(data.label("left_on"), &[("day", &day.to_string())]),
            WARN,
        ),
    }
}

fn concern(agent: &Agent) -> Option<String> {
    use crate::data::Need;
    let data = game_data();
    if agent.mental_break.is_some() {
        return Some(data.label("activity_breaking").to_owned());
    }
    if agent.health.ill {
        return Some(data.label("ill").to_owned());
    }
    if agent.health.hp < 50.0 {
        return Some(format!("{} {:.0}", data.label("health"), agent.health.hp));
    }
    let need = Need::ALL
        .into_iter()
        .min_by(|a, b| agent.needs.get(*a).total_cmp(&agent.needs.get(*b)))?;
    let value = agent.needs.get(need);
    (value < 20.0).then(|| {
        format!(
            "{} {:.0}",
            data.label(&format!("need_{}", need.key())),
            value
        )
    })
}

fn portrait(ui: &mut Ui, art: &Art, play: &PlayState, agent: &Agent, row: Rect) {
    let alive = agent.is_alive();
    let hovered = alive && ui.hovered(row);
    draw_rectangle(
        row.x,
        row.y,
        row.w,
        row.h,
        if hovered { PANEL_HOVER } else { PANEL_SOLID },
    );
    art.draw_portrait(
        agent.portrait,
        agent.hue,
        Rect::new(row.x + 16.0, row.y + 16.0, 136.0, 136.0),
    );
    let x = row.x + 172.0;
    let width = row.w - 192.0;
    label_fit(
        &agent.name(),
        x,
        row.y + 20.0,
        width - 44.0,
        TEXT_HEADING,
        if alive { TEXT } else { TEXT_DIM },
    );
    let (status, color) = status_text(agent);
    label_fit(&status, x, row.y + 62.0, width, TEXT_BODY, color);
    if !alive {
        return;
    }
    crate::ui::roster::expression(row.x + row.w - 32.0, row.y + 34.0, agent.mood);
    if agent.is_present() {
        if let Some(place) = agent.inside.and_then(|id| play.sim.world.structure(id)) {
            label_fit(
                &place.def().name,
                x,
                row.y + 90.0,
                width,
                TEXT_BODY,
                TEXT_DIM,
            );
        }
        if let Some(danger) = concern(agent) {
            label_fit(&danger, x, row.y + 124.0, width, TEXT_BODY, BAD);
        } else {
            let goal = agent
                .current_goal()
                .map(|goal| goal_text(&play.sim, &goal))
                .unwrap_or_default();
            let activity = status.to_lowercase();
            let detail = if goal.is_empty() || activity.starts_with(&goal.to_lowercase()) {
                agent
                    .ambition_def()
                    .map(|a| a.name.as_str())
                    .unwrap_or_default()
            } else {
                &goal
            };
            label_fit(detail, x, row.y + 124.0, width, TEXT_BODY, CYAN);
        }
    }
    if ui.hit(row) {
        ui.act(UiAction::Select(Selection::Agent(agent.id)));
    }
}

pub fn draw(ui: &mut Ui, art: &Art, play: &PlayState, content: Rect) {
    let mut agents: Vec<_> = play.sim.agents.iter().collect();
    agents.sort_by_key(|a| (!a.is_alive(), a.joined_day, a.id));
    let offset = (play.scroll.max(0.0) as usize).min(agents.len().saturating_sub(1));
    let step = (content.w + 18.0) / 3.0;
    for (index, agent) in agents.iter().skip(offset).take(PAGE).enumerate() {
        let rect = Rect::new(
            content.x + (index % 3) as f32 * step,
            content.y + (index / 3) as f32 * 186.0,
            step - 18.0,
            168.0,
        );
        portrait(ui, art, play, agent, rect);
    }
    if agents.len() > PAGE {
        let y = content.bottom() - 54.0;
        let x = content.right() - 324.0;
        label_right(
            &format!(
                "{} – {} / {}",
                offset + 1,
                (offset + PAGE).min(agents.len()),
                agents.len()
            ),
            x - 20.0,
            y + 14.0,
            TEXT_BODY,
            TEXT_DIM,
        );
        ui.action_button(
            Rect::new(x, y, 152.0, 50.0),
            game_data().label("back"),
            Tone::Quiet,
            offset > 0,
            UiAction::Scroll(-(PAGE as f32)),
        );
        ui.action_button(
            Rect::new(x + 164.0, y, 152.0, 50.0),
            game_data().label("next"),
            Tone::Quiet,
            offset + PAGE < agents.len(),
            UiAction::Scroll(PAGE as f32),
        );
    }
}
