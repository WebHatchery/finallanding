# Local runtime verification — 2026-11-17

## Build and focused checks

- `..\rust_management\cargo.ps1 fmt --check` — passed.
- `..\rust_management\cargo.ps1 build --release` — passed for Windows.
- `..\rust_management\cargo.ps1 build --target wasm32-unknown-unknown --release` — passed.
- `..\rust_management\cargo.ps1 clippy --all-targets --all-features '--' -D warnings` — passed.
- `..\rust_management\cargo.ps1 test --test code_standards --test data_catalog` — passed (6 tests).
- In `macroquad-toolkit`, `..\rust_management\cargo.ps1 test --lib input::gestures` and `..\rust_management\cargo.ps1 test --lib camera::transform` — passed (5 tests each). These cover gesture recognition and camera transform math, including claimed pan/pinch composition and zoom anchoring.

## Live Windows sessions

The current pooled release executable was run at 1920×1080 and 1280×720. The original local colony and preferences were held in memory and restored after each session. Their final SHA-256 values match the originals: colony `9742233E26359CF4E7470F4042C2908D56A50DDB3E56ABB0BDC8C3CA636686C7`; preferences `47AAFBCD68AAD34BD4A40392890240F6B1E474388691F138864A7CE5F8609135`.

- At 1920×1080, the old version-2 colony showed a recoverable load error (`unknown variant 'glowfruit'`), and the title remained usable with New Colony available. The test colony reached the map after about 3 seconds from Land. The opt-in timer reported `TFL first terrain bake: 572.3 ms`.
- At both sizes, New Colony setup, tent placement, Build and Colony overlays, policy changes, Menu → Save and Exit, and Continue were exercised. Continue returned to the same Day 1 colony. The 1280×720 run also returned to the setup screen after selecting New Colony.
- The deterministic results scene was opened at both sizes. The epilogue, colony record, highlights, survivor fates, and title/new-colony actions fit within the window and remained usable.
- The `TFL_INTERACTIVE_SCENE` launch option was used to open existing deterministic scenes in a live window. `TFL_REPORT_TERRAIN_BAKE=1` prints the first terrain texture bake duration without affecting normal launches.

## Input evidence and limits

The CUA driver moved the pointer across the map during drag attempts, but the camera did not visibly move. It exposes a drag action without a sustained mouse hold, so this does not establish whether the game's mouse-pan path works. It has no multi-touch API, so a live two-finger pinch could not be delivered. The existing recognizer and transform tests passed, but they do not replace an end-to-end touch-device check. No gameplay input defect or startup stall was confirmed; no input-path code was changed.
