# The Final Landing TODO

Reviewed 2026-11-16 against the current source and project plans. Agent-only work,
ordered by priority: P1 fixes/reliability, then P2 improvements. Verification uses
local builds and agent-driven input; investigation items are not confirmed bugs.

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
