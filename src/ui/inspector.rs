//! The right-hand inspector for whatever is selected.

use super::actions::{Selection, UiAction};
use super::art::Art;
use super::context::*;
use super::inspector_agent;
use super::theme::*;
use crate::data::{fill_template, game_data};
use crate::sim::commands::Command;
use crate::sim::Sim;
use crate::world::{CropStage, ResourceNode, Structure};
use macroquad::prelude::*;

pub fn selection_rect(selection: Selection) -> Rect {
    let top = TOP_BAR_HEIGHT + 12.0;
    Rect::new(
        VIRTUAL_WIDTH - INSPECTOR_WIDTH - 12.0,
        top,
        INSPECTOR_WIDTH,
        match selection {
            Selection::Agent(_) => VIRTUAL_HEIGHT - TOOLBAR_HEIGHT - top - 12.0,
            Selection::Structure(_) => 620.0,
            Selection::Node(_) => 460.0,
            Selection::Creature(_) => 300.0,
        },
    )
}

fn structure_status(sim: &Structure) -> String {
    let data = game_data();
    if !sim.is_built() {
        return fill_template(
            data.label("under_construction"),
            &[(
                "percent",
                &format!("{:.0}", sim.construction_fraction() * 100.0),
            )],
        );
    }
    if sim.def().needs_power() && !sim.powered {
        return data.label("unpowered").to_owned();
    }
    data.label("operational").to_owned()
}

fn draw_materials(structure: &Structure, x: f32, mut y: f32, width: f32) -> f32 {
    let data = game_data();
    heading(data.label("materials"), x, y);
    y += 26.0;
    for (resource, needed) in structure.def().cost_bag().nonzero() {
        let have = structure.delivered.get(resource);
        label(data.label(resource.key()), x, y, TEXT_BODY, TEXT);
        label_right(
            &format!("{have:.0}/{needed:.0}"),
            x + width,
            y,
            TEXT_BODY,
            TEXT_DIM,
        );
        y += 30.0;
    }
    y + 6.0
}

fn draw_structure(ui: &mut Ui, sim: &Sim, structure: &Structure, rect: Rect) {
    let data = game_data();
    let def = structure.def();
    let x = rect.x + 14.0;
    let width = rect.w - 28.0;
    let mut y = rect.y + 14.0;
    label_fit(&def.name, x, y, width, TEXT_HEADING, TEXT);
    y += 40.0;
    label(
        &structure_status(structure),
        x,
        y,
        TEXT_BODY,
        if structure.is_operational() || !structure.is_built() {
            CYAN
        } else {
            WARN
        },
    );
    y += 32.0;
    y += paragraph(&def.description, x, y, width, TEXT_SMALL + 1.0, TEXT_DIM) + 12.0;
    if !structure.is_built() {
        y = draw_materials(structure, x, y, width);
        label(data.label("construction"), x, y, TEXT_BODY, TEXT);
        meter(
            Rect::new(x + 170.0, y + 9.0, width - 170.0, 8.0),
            structure.construction_fraction(),
            ACCENT,
        );
        let cancel = Rect::new(x, rect.y + rect.h - 60.0, 220.0, 46.0);
        ui.action_button(
            cancel,
            data.label("cancel_blueprint"),
            Tone::Danger,
            true,
            UiAction::Command(Command::CancelBlueprint(structure.id)),
        );
    } else {
        label(data.label("condition"), x, y, TEXT_BODY, TEXT);
        meter(
            Rect::new(x + 170.0, y + 9.0, width - 170.0, 8.0),
            structure.condition / 100.0,
            level_color(structure.condition),
        );
        y += 34.0;
        y = draw_function(sim, structure, x, y, width);
        draw_residents(ui, sim, structure, x, y, width);
    }
    let close = Rect::new(rect.x + rect.w - 154.0, rect.y + rect.h - 60.0, 140.0, 46.0);
    ui.action_button(
        close,
        data.label("close"),
        Tone::Quiet,
        true,
        UiAction::Deselect,
    );
}

fn draw_function(sim: &Sim, structure: &Structure, x: f32, mut y: f32, width: f32) -> f32 {
    let data = game_data();
    let def = structure.def();
    if let Some(crop) = &structure.crop {
        let key = match crop.stage {
            CropStage::Fallow => "crop_fallow",
            CropStage::Growing => "crop_growing",
            CropStage::Ripe => "crop_ripe",
        };
        label(data.label(key), x, y, TEXT_BODY, TEXT);
        meter(
            Rect::new(x + 170.0, y + 9.0, width - 170.0, 8.0),
            crop.growth,
            GOOD,
        );
        y += 34.0;
        if let Some(find) = structure
            .crop_species
            .as_deref()
            .and_then(|id| data.find(id))
        {
            let text = fill_template(data.label("crop_species"), &[("find", &find.name)]);
            label_fit(&text, x, y, width, TEXT_SMALL, TEXT_DIM);
            y += 28.0;
        }
    }
    if let Some(recipe) = structure.craft_recipe.as_ref().and_then(|r| data.recipe(r)) {
        label_fit(&recipe.name, x, y, 160.0, TEXT_BODY, TEXT);
        meter(
            Rect::new(x + 170.0, y + 9.0, width - 170.0, 8.0),
            structure.craft_progress / recipe.work,
            CYAN,
        );
        y += 34.0;
    } else if def.station.is_some() {
        label(data.label("station_idle"), x, y, TEXT_SMALL, TEXT_DIM);
        y += 28.0;
    }
    if def.research > 0.0 {
        let project = sim
            .colony
            .research
            .active
            .as_ref()
            .and_then(|id| data.tech(id))
            .map(|t| t.name.clone())
            .unwrap_or_else(|| data.label("no_project").to_owned());
        label_fit(
            &format!("{} {}", data.label("researching"), project),
            x,
            y,
            width,
            TEXT_BODY,
            CYAN,
        );
        y += 30.0;
    }
    if def.power != 0.0 {
        label(
            &format!("{} {:+.0}", data.label("power"), def.power),
            x,
            y,
            TEXT_BODY,
            if def.power > 0.0 { CYAN } else { TEXT_DIM },
        );
        y += 30.0;
    }
    y
}

fn draw_residents(ui: &mut Ui, sim: &Sim, structure: &Structure, x: f32, mut y: f32, width: f32) {
    let data = game_data();
    if structure.def().beds == 0 {
        return;
    }
    heading(
        &format!(
            "{} {}/{}",
            data.label("residents"),
            structure.residents.len(),
            structure.def().beds
        ),
        x,
        y,
    );
    y += 26.0;
    for (index, resident) in structure
        .residents
        .iter()
        .filter_map(|id| sim.agent(*id))
        .enumerate()
    {
        let row = Rect::new(
            x + (index % 2) as f32 * width * 0.5,
            y + (index / 2) as f32 * 52.0,
            width * 0.5 - 6.0,
            46.0,
        );
        ui.action_button(
            row,
            &resident.name(),
            Tone::Quiet,
            true,
            UiAction::Select(Selection::Agent(resident.id)),
        );
    }
}

/// A landscape feature: its species once the colony has found it, what
/// gathering it has given and will give, and how much is left.
fn node_lines(sim: &Sim, node: &ResourceNode) -> (String, Vec<String>) {
    let data = game_data();
    let kind = data.label(&format!("node_{}", node.kind.key())).to_owned();
    let found = node
        .find
        .as_deref()
        .and_then(|id| sim.colony.finds.get(id))
        .and_then(|found| Some((found, data.find(&found.id)?)));
    let mut lines = Vec::new();
    let title = match found {
        Some((found, find)) => {
            lines.push(find.description.clone());
            lines.push(fill_template(
                data.label("species_gathered"),
                &[("amount", &format!("{:.0}", found.gathered))],
            ));
            let waiting = sim.colony.tree.awaiting_inspiration(&find.id).len();
            if waiting > 0 {
                lines.push(fill_template(
                    data.label("species_inspires"),
                    &[("count", &waiting.to_string())],
                ));
            }
            find.name.clone()
        }
        None => {
            if node.find.is_some() {
                lines.push(data.label("species_unknown").to_owned());
            }
            kind
        }
    };
    let knowers = sim
        .agents
        .iter()
        .filter(|a| a.is_alive() && a.beliefs.nodes.contains_key(&node.id))
        .count();
    lines.push(fill_template(
        data.label("node_amount"),
        &[
            ("amount", &format!("{:.0}", node.amount)),
            ("resource", data.label(node.resource().key())),
        ],
    ));
    let regrowth = if node.regrows() {
        "node_regrows"
    } else {
        "node_spent"
    };
    lines.push(data.label(regrowth).to_owned());
    lines.push(fill_template(
        data.label("node_known"),
        &[("count", &knowers.to_string())],
    ));
    (title, lines)
}

fn draw_simple(ui: &mut Ui, title: &str, lines: &[String], rect: Rect) {
    let data = game_data();
    let x = rect.x + 14.0;
    let mut y = rect.y + 14.0;
    label_fit(title, x, y, rect.w - 28.0, TEXT_HEADING, TEXT);
    y += 44.0;
    for line in lines {
        y += paragraph(line, x, y, rect.w - 28.0, TEXT_BODY, TEXT_DIM) + 8.0;
    }
    let close = Rect::new(rect.x + rect.w - 154.0, rect.y + rect.h - 60.0, 140.0, 46.0);
    ui.action_button(
        close,
        data.label("close"),
        Tone::Quiet,
        true,
        UiAction::Deselect,
    );
}

pub fn draw(ui: &mut Ui, art: &Art, play: &crate::state::play::PlayState, selection: Selection) {
    let sim = &play.sim;
    let data = game_data();
    let rect = selection_rect(selection);
    ui.block(rect);
    panel_solid(rect);
    match selection {
        Selection::Agent(id) => {
            if let Some(agent) = sim.agent(id) {
                inspector_agent::draw(ui, art, play, agent, rect);
            }
        }
        Selection::Structure(id) => {
            if let Some(structure) = sim.world.structure(id) {
                draw_structure(ui, sim, structure, rect);
            }
        }
        Selection::Node(id) => {
            if let Some(node) = sim.world.node(id) {
                let (title, lines) = node_lines(sim, node);
                draw_simple(ui, &title, &lines, rect);
            }
        }
        Selection::Creature(id) => {
            if let Some(creature) = sim.world.creatures.iter().find(|c| c.id == id) {
                let title = data
                    .label(&format!("creature_{}", creature.kind.key()))
                    .to_owned();
                let lines = vec![
                    data.label(&format!("creature_{}_text", creature.kind.key()))
                        .to_owned(),
                    format!("{} {:.0}", data.label("health"), creature.health.max(0.0)),
                ];
                draw_simple(ui, &title, &lines, rect);
            }
        }
    }
}
