# The Final Landing TODO

Reviewed 2026-11-17 against the current source and project plans. Agent-only work,
ordered by priority: P1 fixes/reliability, then P2 improvements. Verification uses
local builds and agent-driven input; investigation items are not confirmed bugs.

No agent-only tasks are currently outstanding.

## UI Simplification

Use Carriage Run’s Routes screen as a composition reference. Give the current
choice room, show one selection in depth and leave the artwork exposed.
On dense views aim to cut roughly half the default facts and seven in ten
ornaments. Make lighter cuts on sparse views. Preserve the art, palette,
type, atmosphere, focus cues, danger signals and control sizes.

These are design findings from source and selected snapshots in
`docs/verification/`. Treat fit and input risks as checks pending live
reproduction. For each task compare before and after at desktop and minimum
size, including the embedded browser canvas. Try long translated labels and
enlarged text. Verify selection, disclosure, dismissal and recovery by touch
without hover. Reflow before shrinking anything. Leave options alone.

### P1

- [ ] **Landing and building** (`src/ui/hud.rs`, `src/ui/tracker.rs`, `src/ui/world_view.rs`, `src/ui/build_panel.rs`).
  The stock ribbon, tracker and build shelf compress the wreck. Group urgent
  shortages and time controls at one edge. Remove per-resource plates and defer
  stable stocks. Keep selected footprint, inputs and obstruction by placement.
  Check landing and late colony.

- [ ] **People and bonds** (`src/ui/inspector_agent.rs`, `src/ui/inspector.rs`, `src/ui/overlays/people.rs`, `src/ui/overlays/relations.rs`).
  The grid and inspector repeat vitals. Remove nested stat tracks and show current
  drive, danger and location first. Open one mind, needs, bonds or life history
  view on tap. Check child, absent survivor and long relationship list.

### P2

- [ ] **Council, expeditions, research and colony** (`src/ui/overlays/council.rs`, `src/ui/overlays/expeditions.rs`, `src/ui/overlays/research.rs`, `src/ui/overlays/colony.rs`).
  Replace equal boxed proposals with short alternatives and selected consequences.
  Keep costs, participants and decision action together. Defer past votes and
  completed work. Verify blocked dispatch and last research tier.

- [ ] **Chronicle and help** (`src/ui/overlays/chronicle.rs`, `src/ui/overlays.rs`, `src/ui/overlays/help.rs`).
  Drop repeated event separators and permanent explanations. Keep date and
  incident aligned with a selected account. Open Help separately. Check empty and
  long histories.

- [ ] **Title, site choice and ending** (`src/ui/screens.rs`).
  Shorten pitch and collapse final lists behind the verdict. Remove inner report
  rules and let the landscape frame site risks, colony start or return. Verify
  Continue absent and late Rootbound outcome.
