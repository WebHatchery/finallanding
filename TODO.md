# The Final Landing TODO

Reviewed 2026-11-17 against the current source and project plans. Agent-only work,
ordered by priority: P1 fixes/reliability, then P2 improvements. Verification uses
local builds and agent-driven input; investigation items are not confirmed bugs.

- [ ] **P2 — Run the current checkout through local runtime verification.** Use pooled Windows/WASM
  builds and agent-driven input for construction, overlays, drag/pinch, save recovery, and endings
  at 1920x1080 and 1280x720. Measure first terrain-bake latency and fix reproducible input or
  startup stalls.
