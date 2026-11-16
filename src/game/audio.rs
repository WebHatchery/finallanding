//! Generated colony cues routed through the toolkit's managed audio groups.

use crate::colony::chronicle::Category;
use crate::data::Season;
use crate::sim::Sim;
use crate::state::save::Preferences;
use macroquad_toolkit::audio::{AudioGroup, SoundManager};
use macroquad_toolkit::settings::GameSettings;
use macroquad_toolkit::synth::{render_wav, SynthConfig, Voice, Wave};
use std::collections::VecDeque;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Cue {
    Construction,
    Discovery,
    Danger,
    Season,
    Ending,
}

impl Cue {
    const ALL: [Self; 5] = [
        Self::Construction,
        Self::Discovery,
        Self::Danger,
        Self::Season,
        Self::Ending,
    ];

    fn seed(self) -> u64 {
        match self {
            Self::Construction => 0xB017D,
            Self::Discovery => 0xD15C0,
            Self::Danger => 0xDA66E,
            Self::Season => 0x5EA50,
            Self::Ending => 0xE0D1A6,
        }
    }

    fn voices(self) -> Vec<Voice> {
        match self {
            Self::Construction => vec![
                Voice::tone(0.0, 0.12, 196.0, 0.64).wave(Wave::Triangle),
                Voice::tone(0.04, 0.1, 392.0, 0.4).wave(Wave::Noise),
                Voice::tone(0.11, 0.18, 392.0, 0.55).wave(Wave::Triangle),
            ],
            Self::Discovery => vec![
                Voice::tone(0.0, 0.18, 523.25, 0.48),
                Voice::tone(0.1, 0.2, 659.25, 0.44),
                Voice::tone(0.21, 0.32, 783.99, 0.42),
            ],
            Self::Danger => vec![
                Voice::tone(0.0, 0.32, 246.94, 0.52)
                    .glide(164.81)
                    .wave(Wave::Triangle),
                Voice::tone(0.0, 0.07, 880.0, 0.26).wave(Wave::Noise),
            ],
            Self::Season => vec![
                Voice::tone(0.0, 0.28, 392.0, 0.3),
                Voice::tone(0.12, 0.3, 493.88, 0.28),
                Voice::tone(0.24, 0.36, 587.33, 0.25),
            ],
            Self::Ending => vec![
                Voice::tone(0.0, 0.35, 392.0, 0.34),
                Voice::tone(0.12, 0.4, 493.88, 0.3),
                Voice::tone(0.24, 0.46, 587.33, 0.29),
                Voice::tone(0.38, 0.62, 783.99, 0.27),
            ],
        }
    }
}

pub struct AudioDirector {
    sounds: SoundManager<Cue>,
    pending: VecDeque<Cue>,
    seen_entries: usize,
    built_count: u32,
    season: Season,
    ending_seen: bool,
}

impl AudioDirector {
    pub fn new() -> Self {
        Self {
            sounds: SoundManager::new(),
            pending: VecDeque::new(),
            seen_entries: 0,
            built_count: 0,
            season: Season::Spring,
            ending_seen: false,
        }
    }

    /// Macroquad's browser audio backend installs its first-gesture unlock when
    /// the context is created, so loading here is safe before the first click.
    pub async fn load(&mut self) {
        for cue in Cue::ALL {
            let bytes = render_wav(&cue.voices(), &SynthConfig::default(), cue.seed());
            if let Err(error) = self.sounds.load_sound_bytes(cue, &bytes).await {
                eprintln!("could not load generated {cue:?} cue: {error}");
            }
        }
    }

    pub fn apply_preferences(&mut self, preferences: &Preferences) {
        let settings = GameSettings {
            master_volume: if preferences.audio_muted {
                0.0
            } else {
                preferences.master_volume
            },
            sfx_volume: preferences.effects_volume,
            ..GameSettings::default()
        };
        self.sounds.apply_settings(&settings, true);
    }

    /// Establish the run's baseline so loading an old chronicle never replays it.
    pub fn begin_run(&mut self, sim: &Sim) {
        self.pending.clear();
        self.seen_entries = sim.colony.chronicle.entries.len();
        self.built_count = sim.colony.stats.structures_built;
        self.season = sim.calendar.season();
        self.ending_seen = sim.colony.campaign.outcome.is_some();
    }

    pub fn sync_simulation(&mut self, sim: &Sim) {
        let entries = &sim.colony.chronicle.entries;
        let first_new = self.seen_entries.min(entries.len());
        for entry in &entries[first_new..] {
            match entry.category {
                Category::Danger if entry.importance >= 2 => self.queue(Cue::Danger),
                Category::Discovery => self.queue(Cue::Discovery),
                _ => {}
            }
        }
        self.seen_entries = entries.len();

        let built = sim.colony.stats.structures_built;
        if built > self.built_count {
            self.queue(Cue::Construction);
        }
        self.built_count = built;

        let season = sim.calendar.season();
        if season != self.season {
            self.queue(Cue::Season);
        }
        self.season = season;

        let ending = sim.colony.campaign.outcome.is_some();
        if ending && !self.ending_seen {
            self.queue(Cue::Ending);
        }
        self.ending_seen = ending;

        if let Some(cue) = self.pending.pop_front() {
            self.sounds.play_group(cue, AudioGroup::Sfx, 1.0, false);
        }
    }

    fn queue(&mut self, cue: Cue) {
        if self.pending.len() < 5 && !self.pending.contains(&cue) {
            self.pending.push_back(cue);
        }
    }
}

impl Default for AudioDirector {
    fn default() -> Self {
        Self::new()
    }
}
