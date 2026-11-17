# The Final Landing TODO

Reviewed 2026-11-17 against the current source and project plans. Agent-only work,
ordered by priority: P1 fixes/reliability, then P2 improvements. Verification uses
local builds and agent-driven input; investigation items are not confirmed bugs.

- [ ] **P2 — Verify live camera pan and pinch with sustained pointer and two-contact input.** The
  current CUA driver moves the cursor but does not produce visible map pan, and it cannot send
  multi-touch. Gesture-recognizer and camera-transform checks pass; no gameplay defect is confirmed.
