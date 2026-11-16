# The Final Landing TODO

Reviewed 2026-11-16 against the current source and project plans. Agent-only work,
ordered by priority: P1 fixes/reliability, then P2 improvements. Verification uses
local builds and agent-driven input; investigation items are not confirmed bugs.

- [ ] **P1 — Add accessible persisted display settings.** Extend `src/state/save.rs`,
  `src/ui/screens.rs`, and dispatch with a visible Settings route and Fullscreen choice. Apply
  native preferences on startup, require a browser gesture for entry, and report failed preference
  writes.

- [ ] **P1 — Add two-finger camera zoom.** Extend `src/ui/input.rs` through toolkit gestures while
  preserving the visible +/- controls. Pinch must cancel pending taps/placement and keep the world
  point under the gesture stable.

- [ ] **P1 — Rebalance Beacon support from reproducible campaign evidence.** Inspect
  `src/autoplay.rs` and campaign-choice rules against current survival outcomes. Add a
  lore-consistent source of Beacon support beyond deaths/hardship, then compare all three endings
  across the existing seed/scenario matrix.

- [ ] **P2 — Measure and tune late-campaign pacing.** Record active simulation time and meaningful
  decisions through Acts IV/V with the existing autoplay tooling. Adjust authored objectives or
  durations from those measurements; avoid padding time solely with waiting.

- [ ] **P2 — Expand portrait and species presentation.** Generate and integrate additional portraits
  plus distinct resource/species shapes using the current art style and registry. Preserve
  deterministic identity and make tubers, fungi, shells, crystals, and glyph sites distinguishable
  without colour alone.

- [ ] **P2 — Add procedural audio and volume controls.** Connect construction, discovery, danger,
  seasons, and endings to toolkit audio, with persisted mute/volume and browser activation handling.

- [ ] **P2 — Run the current checkout through local runtime verification.** Use pooled Windows/WASM
  builds and agent-driven input for construction, overlays, drag/pinch, save recovery, and endings
  at 1920x1080 and 1280x720. Measure first terrain-bake latency and fix reproducible input or
  startup stalls.
