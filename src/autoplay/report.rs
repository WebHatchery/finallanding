//! Headless campaign runs: play several seeds with the scripted colony AI and
//! summarise pacing, outcomes and colony life as Markdown.

use super::plan;
use crate::colony::campaign::Outcome;
use crate::colony::RunSetup;
use crate::data::game_data;
use crate::sim::vote::projected_support;
use crate::sim::Sim;
use crate::world::Calendar;
use std::collections::BTreeMap;

/// Average real minutes per in-game day for the documented speed mix.
pub const MIXED_SPEED_MINUTES_PER_DAY: f32 = 5.2;
const PLANS_PER_DAY: u64 = 6;

#[derive(Clone, Debug)]
pub struct EndingSupport {
    pub ending: String,
    pub score: f32,
    pub supporters: usize,
    pub voters: usize,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct DecisionCounts {
    pub blueprints: usize,
    pub research_focus_changes: usize,
    pub expedition_calls: usize,
    pub policy_changes: usize,
    pub votes: usize,
}

#[derive(Clone, Debug, Default)]
struct DecisionSnapshot {
    blueprints: usize,
    research_focus: Option<String>,
    expedition_call: Option<String>,
    policies: BTreeMap<String, String>,
    vote_held: bool,
}

#[derive(Clone, Debug)]
pub struct RunSummary {
    pub site: String,
    pub difficulty: String,
    pub seed: u64,
    pub act_days: Vec<u32>,
    pub final_day: u32,
    pub outcome: String,
    pub population: usize,
    pub peak_population: usize,
    pub deaths: u32,
    pub births: u32,
    pub techs: usize,
    pub relics: f32,
    pub expeditions: u32,
    pub friendships: u32,
    pub average_mood: f32,
    /// Native species of the landing.
    pub species: Vec<String>,
    /// Species in the order the colony first gathered them.
    pub finds: Vec<String>,
    /// Inspired technologies revealed, and how many of them were researched.
    pub inspired: (usize, usize),
    /// All ending projections captured immediately before the autoplay vote.
    pub ending_support: Vec<EndingSupport>,
    pub proposed_ending: Option<String>,
    pub vote_passed: Option<bool>,
    pub deaths_at_vote: u32,
    pub lifeboat_beacon_recovered: bool,
    /// State-changing autoplay choices; index 0 is Act IV, index 1 is Act V.
    pub late_decisions: [DecisionCounts; 2],
}

impl RunSummary {
    pub fn estimated_hours(&self) -> f32 {
        self.final_day as f32 * MIXED_SPEED_MINUTES_PER_DAY / 60.0
    }
}

/// Play one campaign to its end, or to `max_days`.
pub fn run_campaign(setup: RunSetup, max_days: u32) -> RunSummary {
    let mut sim = Sim::new(setup.clone());
    let mut act_days = vec![1];
    let mut ending_support = None;
    let mut deaths_at_vote = 0;
    let mut lifeboat_beacon_recovered = false;
    let mut late_decisions = [DecisionCounts::default(); 2];
    let ticks_per_plan = Calendar::ticks_per_day() / PLANS_PER_DAY;
    while !sim.colony.campaign.is_over() && sim.calendar.day() <= max_days {
        if ending_support.is_none()
            && sim.colony.campaign.act >= 4
            && sim.world.count_built("council_hall") > 0
            && sim.colony.campaign.vote.is_none()
        {
            ending_support = Some(projected_endings(&sim));
            deaths_at_vote = sim.colony.stats.deaths;
            lifeboat_beacon_recovered = sim
                .colony
                .expeditions
                .visited_sites
                .iter()
                .any(|site| site == "fallen_lifeboat");
        }
        let act = sim.colony.campaign.act;
        let before = (4..=5)
            .contains(&act)
            .then(|| DecisionSnapshot::capture(&sim));
        plan(&mut sim);
        if let Some(before) = before {
            let after = DecisionSnapshot::capture(&sim);
            record_decisions(act, &before, &after, &mut late_decisions);
        }
        sim.run_ticks(ticks_per_plan);
        if sim.colony.campaign.act as usize > act_days.len() {
            act_days.push(sim.calendar.day());
        }
    }
    let outcome = match &sim.colony.campaign.outcome {
        Some(Outcome::Victory { ending, .. }) => format!("Victory ({ending})"),
        Some(Outcome::Failure { reason, .. }) => format!("Failure ({reason})"),
        None => format!("Unfinished (act {})", sim.colony.campaign.act),
    };
    RunSummary {
        site: setup.site,
        difficulty: setup.difficulty,
        seed: setup.seed,
        act_days,
        final_day: sim.calendar.day(),
        outcome,
        population: sim.population(),
        peak_population: sim.colony.stats.peak_population,
        deaths: sim.colony.stats.deaths,
        births: sim.colony.stats.births,
        techs: sim.colony.tree.researched_count(),
        relics: sim.colony.stats.relics_found,
        expeditions: sim.colony.expeditions.completed,
        friendships: crate::sim::campaign::friendship_count(&sim),
        average_mood: sim.average_mood(),
        species: sim.world.species.iter().map(|id| find_name(id)).collect(),
        finds: sim
            .colony
            .finds
            .found
            .iter()
            .map(|f| find_name(&f.id))
            .collect(),
        inspired: inspired_counts(&sim),
        ending_support: ending_support.unwrap_or_default(),
        proposed_ending: sim
            .colony
            .campaign
            .vote
            .as_ref()
            .map(|vote| vote.ending.clone()),
        vote_passed: sim.colony.campaign.vote.as_ref().map(|vote| vote.passed()),
        deaths_at_vote,
        lifeboat_beacon_recovered,
        late_decisions,
    }
}

impl DecisionSnapshot {
    fn capture(sim: &Sim) -> Self {
        Self {
            blueprints: sim.world.structures.len(),
            research_focus: sim.colony.research.focus.clone(),
            expedition_call: sim
                .colony
                .expeditions
                .call
                .as_ref()
                .map(|call| call.site.clone()),
            policies: sim.colony.policies.clone(),
            vote_held: sim.colony.campaign.vote.is_some(),
        }
    }
}

fn record_decisions(
    act: u8,
    before: &DecisionSnapshot,
    after: &DecisionSnapshot,
    decisions: &mut [DecisionCounts; 2],
) {
    let counts = &mut decisions[act as usize - 4];
    counts.blueprints += after.blueprints.saturating_sub(before.blueprints);
    counts.research_focus_changes += usize::from(before.research_focus != after.research_focus);
    counts.expedition_calls +=
        usize::from(before.expedition_call.is_none() && after.expedition_call.is_some());
    counts.policy_changes += after
        .policies
        .iter()
        .filter(|(policy, option)| before.policies.get(*policy) != Some(*option))
        .count();
    counts.votes += usize::from(!before.vote_held && after.vote_held);
}

fn projected_endings(sim: &Sim) -> Vec<EndingSupport> {
    game_data()
        .campaign
        .endings
        .iter()
        .map(|ending| {
            let ballots = projected_support(sim, &ending.id);
            EndingSupport {
                ending: ending.id.clone(),
                score: ballots.iter().map(|(_, support)| *support).sum(),
                supporters: ballots.iter().filter(|(_, support)| *support > 0.0).count(),
                voters: ballots.len(),
            }
        })
        .collect()
}

fn find_name(id: &str) -> String {
    crate::data::game_data()
        .find(id)
        .map_or_else(|| id.to_owned(), |f| f.name.clone())
}

fn inspired_counts(sim: &Sim) -> (usize, usize) {
    let inspired = sim.colony.tree.nodes.iter().filter(|node| {
        crate::data::game_data()
            .tech(&node.id)
            .is_some_and(|t| t.is_inspired())
    });
    inspired.fold((0, 0), |(revealed, researched), node| {
        (
            revealed + usize::from(node.revealed),
            researched + usize::from(node.researched),
        )
    })
}

pub fn markdown(runs: &[RunSummary]) -> String {
    let mut out = String::from("# The Final Landing — Campaign Pacing Report\n\n");
    out.push_str("Headless campaigns played by the scripted colony AI (`src/autoplay.rs`) through the same commands as the player. ");
    out.push_str(&format!(
        "Estimated hours assume the documented speed mix of {MIXED_SPEED_MINUTES_PER_DAY} real minutes per in-game day, before pauses.\n\n"
    ));
    out.push_str("| Site | Difficulty | Seed | Act start days | Final day | Est. hours | Outcome | Pop (peak) | Deaths | Births | Techs | Relics | Expeditions | Friendships | Mood |\n");
    out.push_str("| --- | --- | ---: | --- | ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |\n");
    for run in runs {
        let acts = run
            .act_days
            .iter()
            .map(|d| d.to_string())
            .collect::<Vec<_>>()
            .join(" / ");
        out.push_str(&format!(
            "| {} | {} | {} | {} | {} | {:.1} | {} | {} ({}) | {} | {} | {} | {:.0} | {} | {} | {:.0} |\n",
            run.site, run.difficulty, run.seed, acts, run.final_day, run.estimated_hours(), run.outcome,
            run.population, run.peak_population, run.deaths, run.births, run.techs, run.relics,
            run.expeditions, run.friendships, run.average_mood,
        ));
    }
    out.push_str("\n## Late-campaign activity\n\nDurations are active simulation days with mixed-speed hours estimated at the documented 5.2 minutes per day. Decision counts list new blueprints / research-focus changes / expedition calls / policy changes / votes; repeated no-op plans are excluded.\n\n");
    out.push_str("| Site | Difficulty | Seed | Act IV active time | Act IV decisions | Act V active time | Act V decisions |\n");
    out.push_str("| --- | --- | ---: | --- | ---: | --- | ---: |\n");
    for run in runs {
        out.push_str(&format!(
            "| {} | {} | {} | {} | {} | {} | {} |\n",
            run.site,
            run.difficulty,
            run.seed,
            act_duration_cell(run, 3),
            decision_cell(run.late_decisions[0]),
            act_duration_cell(run, 4),
            decision_cell(run.late_decisions[1]),
        ));
    }
    out.push_str("\n## Divergence vote\n\nProjected support is recorded immediately before the scripted vote. Scores sum individual support; yes counts are survivors with positive support. Autoplay chooses the future with the most yes votes, breaking ties by score.\n\n");
    out.push_str("| Site | Difficulty | Seed | Deaths at vote | Lifeboat beacon | Beacon (score; yes) | Rootbound (score; yes) | Ascendant (score; yes) | Proposed | Passed? |\n");
    out.push_str("| --- | --- | ---: | ---: | --- | ---: | ---: | ---: | --- | --- |\n");
    for run in runs {
        out.push_str(&format!(
            "| {} | {} | {} | {} | {} | {} | {} | {} | {} | {} |\n",
            run.site,
            run.difficulty,
            run.seed,
            run.deaths_at_vote,
            if run.lifeboat_beacon_recovered {
                "yes"
            } else {
                "no"
            },
            ending_support_cell(run, "beacon"),
            ending_support_cell(run, "rootbound"),
            ending_support_cell(run, "ascendant"),
            run.proposed_ending.as_deref().unwrap_or("not held"),
            run.vote_passed
                .map_or("not held", |passed| if passed { "yes" } else { "no" }),
        ));
    }
    out.push_str("\n## Discovery\n\nEach landing draws its own native species; the colony finds them in an order set by where their territories fall. Inspired technologies are revealed by gathering those species.\n\n");
    out.push_str(
        "| Site | Seed | Native species | Order found | Inspired techs revealed / researched |\n",
    );
    out.push_str("| --- | ---: | --- | --- | ---: |\n");
    for run in runs {
        out.push_str(&format!(
            "| {} | {} | {} | {} | {} / {} |\n",
            run.site,
            run.seed,
            run.species.join(", "),
            run.finds.join(" → "),
            run.inspired.0,
            run.inspired.1,
        ));
    }
    out
}

fn act_duration_cell(run: &RunSummary, act_index: usize) -> String {
    let Some(start) = run.act_days.get(act_index) else {
        return "not reached".to_owned();
    };
    let end = run
        .act_days
        .get(act_index + 1)
        .copied()
        .unwrap_or(run.final_day);
    let days = end.saturating_sub(*start);
    format!(
        "{days} days ({:.1} h)",
        days as f32 * MIXED_SPEED_MINUTES_PER_DAY / 60.0
    )
}

fn decision_cell(counts: DecisionCounts) -> String {
    format!(
        "{} / {} / {} / {} / {}",
        counts.blueprints,
        counts.research_focus_changes,
        counts.expedition_calls,
        counts.policy_changes,
        counts.votes
    )
}

fn ending_support_cell(run: &RunSummary, id: &str) -> String {
    run.ending_support
        .iter()
        .find(|projection| projection.ending == id)
        .map_or_else(
            || "not held".to_owned(),
            |projection| {
                format!(
                    "{:+.2}; {}/{}",
                    projection.score, projection.supporters, projection.voters
                )
            },
        )
}

/// The standard report matrix: every site at Standard, plus Gentle and Harsh.
pub fn standard_matrix(max_days: u32) -> Vec<RunSummary> {
    let mut runs = Vec::new();
    let setups = [
        ("verdant_basin", "standard", 11),
        ("frost_shelf", "standard", 23),
        ("ashen_steppe", "standard", 37),
        ("verdant_basin", "gentle", 41),
        ("verdant_basin", "harsh", 53),
    ];
    for (site, difficulty, seed) in setups {
        runs.push(run_campaign(
            RunSetup {
                colony_name: "Report".into(),
                site: site.into(),
                difficulty: difficulty.into(),
                seed,
            },
            max_days,
        ));
    }
    runs
}
