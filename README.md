# The Final Landing

A colony simulation of autonomous minds. The colony ship *Meridian* has broken
apart over an unknown world; three survivors crawl from the wreck. You are
MERIDIAN, the ship's intelligence. You cannot command anyone. You shape the
world they live in — what gets built, what the colony asks for, what it
researches, where expeditions go and, eventually, which future the colony
votes on — and you watch them think, love, quarrel and choose.

`GAME_DESIGN.md` holds the full design: the review of the original MVP, the
five-act campaign, the dynamic technology tree, and the Prometheus agent
design behind the survivors.

## What is in the game

- **Survivors as BDI agents (Prometheus methodology).** Each survivor perceives
  only what is near them, keeps beliefs that can go stale, generates goals from
  needs, personality, skills and ambitions, and chooses among several plans per
  goal. Failed plans correct beliefs and trigger another plan; exhausted goals
  back off and can become a help request. Survivors exchange messages: warnings,
  knowledge, gossip, help requests, courtship.
- **Relationships with consequences.** Opinions grow from conversation, shared
  work and help; trait clashes and tempers produce arguments, fights, rivalries
  and reconciliations. Partners move into family quarters and raise children.
  Grief, breakdowns and departures follow neglect.
- **A technology tree grown from what each colony finds.** Every landing draws
  its own native foods, fibres, stones, ores and ruins (22 species in all) and
  scatters them in territories, so each crew gathers different things in a
  different order. Gathering a species inspires the technologies it suggests;
  technologies tied to species this world lacks never appear. The crew's own
  knowledge is re-wired from the seed as well: prerequisites change, some starts
  hidden until a eureka, forks lock alternatives, and practice makes a branch
  cheaper. Orchards grow whichever native food the colony gathers most.
- **A five-act campaign** (Landfall, Roots, Echoes, Divergence, The Final
  Landing) over five in-game years with three endings — Beacon, Rootbound and
  Ascendant — chosen by a colony vote that can divide it.
- **Replayability:** seeded maps and native species, three landing sites, three
  difficulties, generated crews, a tree that grows from each run's finds, a
  36-card event deck and three endings.
- **Persistence:** daily autosave through the toolkit (native files or browser
  storage); Continue resumes the run.
- **Procedural audio:** short toolkit-synthesized cues mark construction,
  discovery, major danger, season changes and endings. The shared settings page
  saves master and effects volume; browsers unlock playback on the first input.

## Quick start

Requirements: Rust stable and the sibling `macroquad-toolkit` crate at
`..\macroquad-toolkit`.

```powershell
..\rust_management\cargo.ps1 run --release
..\rust_management\cargo.ps1 test
..\rust_management\cargo.ps1 clippy '--' -D warnings
.\publish.ps1
```

## Viewport contract

The game is composed for a fixed **1920×1080** virtual canvas and letterboxed
to the window. 1920×1080 is the normal size; **1280×720** is the minimum
supported window (the canvas renders at 0.67 scale). Touch controls are at
least 44 virtual pixels tall; buttons fire on release; every action has a
visible control and keyboard shortcuts are only supplements.

## Screen brief

| Phase | Current decision | Dominant focus | Primary action | Supporting information | Deferred information |
| --- | --- | --- | --- | --- | --- |
| Title | Start, continue, change display or quit | Crash-site art and the menu | New Colony / Continue | Save presence | Settings details |
| Settings | Set volume or fullscreen | The shared toolkit settings page | Adjust a row, then Apply | Current values | — |
| New colony | Choose a landing site and difficulty | Selected climate and risks | Land | Site names, difficulty, seed | Other sites’ details |
| Observation | Who needs attention? | Survivors on the map | Tap a portrait to inspect needs and thoughts | Activity, mood, urgent warnings and one objective | Full checklist, beliefs, bonds and history |
| Placement | Does this building fit here? | Ghost footprint | Tap to place / Close | Cost and blocking reason at the pointer | Other categories |
| Inspection | Why is this survivor doing that? | Inspector beside the map | Close or Follow | Activity, mood, needs and thoughts | Mind, bonds and life story in tabs |
| Colony | Which pressure to address | Selected work, policy or supply page | Adjust priorities or policies | Prerequisites and effects | Colony record |
| Research | Which technology next | Available projects and selected outcome | Set focus | Progress, cost, inspiration, requirements and forks | Full tree, completed work and native finds |
| Expeditions | Where to call for volunteers | Selected destination | Call for volunteers | Duration, danger, rewards and party status | Earlier reports |
| People | Who needs attention? | Portraits and current goals | Inspect a survivor | Mood, activity, location and danger | Skills, traits and history |
| Relations | Who is close or in conflict | Relationship web | Tap a survivor | Two-sided opinions | Thought history |
| Journal | What happened and why? | Dated events or one daily report | Filter or browse days | Time and category | Other days and reports |
| Help | How do I use a tool? | One topic | Choose a topic or replay the tutorial | Visible control names | Other topics |
| Council | Which future to propose | Selected proposal | Propose this future | Support, capstone and dissent | Other proposals |
| Results | Read the outcome | Verdict and epilogue | New Colony or Title | Summary | Highlights and survivor fates on demand |

The map opens close to the wreck. The left column shows up to eleven survivors
at the site, with a link to the full roster when more are present. Tap the
column heading to collapse it. Tap a portrait for needs and thoughts, then
tap it again to centre the camera. The right inspector replaces the act
summary while a selection is open. Tap the act to expand its objectives.
When a relationship changes, tap the brief Bonds message to find a participant
and see their relationships. Journal retains the event after the message fades.

The top strip shows time, weather, food, meals, salvage and active power
infrastructure. Tap a stock count to see all stores. The floating toolbar
groups Build, Colony (including Research and, from Act IV, Council), People
(including Relations), Explore (expeditions) and Journal (chronicle).

## Controls

- **Tap / click** a survivor, building, resource site or creature to inspect it;
  tap empty ground to dismiss.
- **Drag** the map to pan; **pinch** with two fingers to zoom around their
  midpoint; **scroll** or open **Camera** for **- / +**. **Recenter** or Home returns
  to the crash site.
- **Build:** tap Build, pick a category and a building, then tap the map.
  Back returns to the building list. Close puts the drawer away.
- Speed buttons **II > >> >>>** (Space, 1, 2, 3). Open Help with F1 or Menu.
  Menu (or Esc with nothing to cancel) opens the shared pause menu:
  Resume, Settings, Help, Save Game, Exit to Menu (saves first) and Exit Game.
- Settings is available on the title screen and in Menu; the title also has
  Quit. Fullscreen and audio preferences persist; browser fullscreen and audio
  playback use the player's first gesture.
- Keyboard supplements: WASD / arrows pan, Q / E zoom, B build, C colony,
  R research, P people, L relations, X expeditions, J chronicle, Esc cancel.

## Architecture

- `src/data/` — typed schemas, the embedded JSON catalog (`assets/data/*.json`
  loaded with `macroquad_toolkit::include_json!`, including the native species
  in `finds.json`) and semantic validation.
- `src/world/` — tile map, structures, landscape features, fauna, weather,
  calendar and seeded map generation.
- `src/agents/` — the BDI survivor: personality, needs, beliefs, goals,
  plans, intentions, messages, deliberation and the plan library.
- `src/colony/` — stockpile, priorities, policies, the species the colony has
  found, the per-run tech tree, research, expeditions, campaign state,
  chronicle and the job board.
- `src/sim/` — the tick: perception, inbox, cognition, step execution,
  movement, social outcomes, environment, fauna, director, expeditions,
  campaign and the Divergence vote. `sim::commands` is the player's only lever.
- `src/state/`, `src/game.rs`, `src/game/audio.rs` — screens, play state, action
  dispatch, autosave, generated audio cues and capture scenes.
- `src/ui/` — immediate-mode UI on the toolkit's `VirtualUi` and `Pointer`;
  UI code returns `UiAction`s and never mutates the simulation.
- `src/autoplay.rs` — a scripted colony AI that plays through the same
  commands, used for the pacing report and tests.

Simulation randomness uses the run's state-owned `SeededRng`; the same seed
replays identically (covered by tests).

## Verification

- `cargo test` — data coverage, BDI agent properties, tech tree, native
  species and inspiration, campaign, simulation (determinism, save round-trip,
  expeditions), painted assets standing on
  their footprints, interface geometry and the 800-line source gate.
- `.\scripts\capture_ui_smoke.ps1` — every scene at 1920×1080 (including an
  `assets` gallery of every building, landscape feature and creature plus a
  `species` gallery of every native find) and selected scenes at 1280×720,
  written to `docs\verification\ui_<scene>.png`.
- `.\scripts\capture_playthrough_report.ps1` — headless campaign matrix at
  `docs\verification\campaign_report.md`.
- `docs\verification\manual_playtest.md` — the hands-on checklist.

Capture environment variables: `TFL_CAPTURE_MANIFEST` (scene⇥path rows),
`TFL_CAPTURE_FRAMES`, `TFL_WINDOW_WIDTH` / `TFL_WINDOW_HEIGHT`,
`TFL_CAMPAIGN_REPORT_PATH`, `TFL_CAMPAIGN_MAX_DAYS`.
