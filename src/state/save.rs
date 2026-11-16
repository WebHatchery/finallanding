//! Saving and loading the colony through the toolkit's persistence layer.

use crate::sim::{jobs, Sim};
use macroquad_toolkit::persistence::{
    delete_json_key, json_key_exists, load_json_key, save_json_key,
};
use serde::{Deserialize, Serialize};

const GAME: &str = "finallanding";
const SLOT: &str = "colony";
const PREFERENCES: &str = "preferences";
pub const SAVE_VERSION: u32 = 3;

#[derive(Serialize, Deserialize)]
struct SaveFile {
    version: u32,
    sim: Sim,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Preferences {
    pub tutorial_done: bool,
    pub runs_completed: u32,
    pub endings_seen: Vec<String>,
    pub fullscreen: bool,
    pub master_volume: f32,
    pub effects_volume: f32,
    pub audio_muted: bool,
}

impl Default for Preferences {
    fn default() -> Self {
        Self {
            tutorial_done: false,
            runs_completed: 0,
            endings_seen: Vec::new(),
            fullscreen: false,
            master_volume: 0.8,
            effects_volume: 0.85,
            audio_muted: false,
        }
    }
}

pub fn has_save() -> bool {
    json_key_exists(GAME, SLOT)
}

pub fn save(sim: &Sim) -> Result<(), String> {
    let file = SaveFile {
        version: SAVE_VERSION,
        sim: sim.clone(),
    };
    save_json_key(GAME, SLOT, &file)
}

pub fn load() -> Result<Sim, String> {
    let file: SaveFile = load_json_key(GAME, SLOT)?;
    if file.version != SAVE_VERSION {
        return Err(format!("save version {} is not supported", file.version));
    }
    let mut sim = file.sim;
    sim.colony.refresh_derived();
    jobs::refresh(&mut sim);
    Ok(sim)
}

pub fn delete() {
    if let Err(error) = delete_json_key(GAME, SLOT) {
        eprintln!("could not delete save: {error}");
    }
}

pub fn load_preferences() -> Preferences {
    load_json_key(GAME, PREFERENCES).unwrap_or_default()
}

pub fn save_preferences(preferences: &Preferences) -> Result<(), String> {
    save_json_key(GAME, PREFERENCES, preferences)
}
