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

The CUA driver can move the pointer but cannot sustain a mouse hold or send two contacts. To exercise the app's touch route, `TFL_INTERACTIVE_GESTURE=pan` or `pinch` feeds deterministic contact frames through the existing recognizer, UI eligibility check, `CameraTransform`, and live render loop. This bypasses only the platform's `touches()` event acquisition.

- Pan visibly moved the map at both sizes. At 1920×1080 the UI scale was 0.982 and the 120×60 screen delta became 122.1×61.1 virtual units. At 1280×720 the UI scale was 0.667 and the same screen delta became 180×90 virtual units, preserving the same on-screen movement.
- The first 1280×720 probe exposed an under-pan: its unconverted 120×60 delta moved the camera by the same world distance as at 1920×1080. `prepare_touch_frame` now converts both the touch centroid and its pan delta through `VirtualUi::screen_to_ui`.
- Pinch visibly zoomed from 1.30× to 1.95× at both sizes while keeping the centroid fixed. The results fit within the map view.
- No reproducible startup stall or further input defect was found. The first terrain texture bake measured 572.3 ms; the earlier Land-to-first-map observations were about 3 seconds.

## Desktop settings and sizing verification - 2026-12-12

- The native `window_conf` requests a resizable 1920x1080 window by default,
  with fullscreen off. No resolution picker or global display override is used.
- A hidden capture using the normal default (no capture size override) measured
  1904x1022 on this 1920x1080 Windows desktop. The OS/window frame clamps the
  visible work area; the project keeps the requested 1920x1080 client default
  rather than making an oversized outer window or forcing fullscreen.
- The shared full-window Settings page was reviewed at explicit 1920x1080
  (`ui_settings.png`) and 1280x720 (`ui_settings_min.png`). The Fullscreen
  toggle, master/music/effects volume, background mute, Defaults, Cancel and
  Apply fit at both sizes. Fullscreen remains opt-in and initially Off.
- Finallanding already installs shared settings with audio and fullscreen
  enabled. The title Settings action calls `open_settings`; Escape opens the
  in-game menu and its Settings action. Shared menu tests verify that settings
  opened from the title return to the title, in-game settings return to pause,
  and Apply/Cancel preserve the committed preferences. Finallanding's handler
  reapplies saved audio settings after Apply.
- Pointer mapping is consistent: the game maps its pointer through the same
  `VirtualUi` transform used by its controls; the shared Settings page receives
  the toolkit pointer in its own screen coordinates. Toolkit layout and pointer
  tests passed. The hidden screenshot review does not simulate a physical click
  or toggle fullscreen in a live session.

Focused validation: `cargo.ps1 fmt --check`, the `code_standards` and
`data_catalog` tests (6 passed), and strict all-target Clippy passed in
Finallanding. Shared toolkit menu (12), settings (9), UI layout (4), and pointer
(24) tests passed. Hidden release captures passed at 1920x1080 and 1280x720;
no game or settings files were changed.
