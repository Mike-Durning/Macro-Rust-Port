# Macro / Rust

A focused Rust + Leptos configurator for the user's **SIDE-KEYBOARD 6D7D:DCFC,
firmware 101**, with 16 keys and three pushable knobs. The application lives
at `D:\Main\Projects\Hardware\Macro-Rust-Port`.

- All 25 actions: 16 buttons plus each knob's press, clockwise and counter-clockwise.
- Keyboard shortcuts, **F1-F24**, all eight left/right modifiers and media actions.
- Multi-step local macros: keystrokes, Unicode text, media and delays; reorderable steps.
- Off, Solid, Breathing, Blink and Tide lighting; custom colors and 0-100% dimming.
- Named local profiles: save, duplicate, delete, JSON import/export and apply.
  Delete removes the saved preset immediately without confirmation, including the
  applied profile; the board's current settings and running macros keep working.
- Dark Leptos WebAssembly UI and a Rust Axum service bound to `127.0.0.1:3401`.
- Device dropdown with a separate Razer Naga X editor for all 12 side buttons,
  left/right, wheel press/up/down and the cycle button, using the supplied photos.
  Keyboard shortcuts include F1-F24 and eight modifiers, plus native mouse/media,
  disable and factory bindings. Wired polling: 125/500/1000 Hz; DPI: 100-18000;
  linked Solid RGB color/brightness for wheel and side buttons, using the same
  native picker, RGB/hex copy/paste and decimal percentage controls as the keyboard.
  Mouse edits apply with acknowledged readback and autosave to separate named presets.
  New copies current settings locally; rename/delete never change hardware. Selecting
  a saved mouse preset applies it once. Reload/device selection never applies defaults.
- Both devices reconnect automatically every three seconds while disconnected. Healthy
  connections retain their handles; monitoring continues when the browser is closed.

## Open

From a fresh clone, install the build tools listed below and run `build.ps1` to
generate the release app and launcher. Double-click **Macro-Rust.exe** in the
project folder to start the app and open its website in your default browser.
Keep it beside `start.ps1`, `tools/` and `app/`. Create a Windows shortcut if
you want to launch it from elsewhere. Run `build.ps1` again to rebuild the
release app and launcher after source changes.

Run `start.ps1` in PowerShell. Development watch mode is the default: it starts
the local service and opens http://127.0.0.1:3401 . Click **Shut down** at the bottom
of the sidebar to stop the service and close its localhost port. In development
mode this also stops the watcher, preventing automatic restarts. `stop.ps1` remains
available from PowerShell. Repeated starts reuse the running watcher.
The portable `app/` folder contains the executable, web assets and local data.
The app uses the existing Microsoft HID class driver and runs entirely locally.

Click a physical control, choose its assignment and edit it. Assignments, macros,
lighting and profile names apply immediately.
Selecting or importing a profile also applies it. Successful changes are saved on
this PC and verified on the board. **Save profile** remains available for offline
edits. New profile duplicates the current setup. The sidebar shows profiles for
the selected device. Automatic reconnection reads actual settings without replaying
old edits. Use **Orientation** to match the board's physical placement; all
four directions keep labels readable and the choice is remembered in this browser.
The service reuses its HID connection. Lighting changes send one final lighting
block after checking the current device/lighting; its acknowledgement confirms the
block. Control changes write only differences and verify the complete board.
Profiles and installed state are automatically saved on this PC. There are no
per-change backups or automatic restoration writes. Incomplete edits wait for correction.
After a failed apply, automatic writes stop and pending writes are discarded on
a successful recovery read. Connection attempts run every three seconds; failed
writes are never retried. Only new edits or an explicitly selected preset can apply.

Profiles are named local presets, with no fixed count. Applying a preset writes
the board's currently active stored profile. The firmware reports six internal
profiles; switching those slots is deliberately not exposed because that command
has not been verified on this board. Each local profile contains all 25 actions
and its lighting settings.

Keyboard/media assignments and lighting work after closing the app. Multi-step
macros need the Rust service running. Each macro reserves a unique F13-F24 chord
with Ctrl+Alt, Ctrl+Alt+Shift or Alt+Shift. Windows global hotkey registration
reports conflicts before reporting successful application. Those same reserved
chords on another keyboard will also trigger the macro. Normal one-chord
assignments use the board directly. Macros wait for trigger modifiers to release,
run one at a time, ignore repeats and can be stopped from the sidebar. Windows
prevents a normal app from typing into an elevated application; no administrator
privileges are requested. Multi-step firmware macro tables are not written.

Brightness accepts 0.00-100.00% beside Effect, Color and Speed in one compact row.
Press Enter or leave the field to apply; Escape cancels. The displayed percentage
reflects the hardware's 256 levels (lowest nonzero about 0.39%); 0.00% is off.
The four lighting controls have equal width and aligned labels/value areas. Color
shows RGB above hex, each with a copy button on its right and a square swatch to
their left. Click the swatch to open the browser's color picker
directly, or paste into either inline value and press Enter. Hex accepts 3/6-digit
codes; RGB accepts three 0-255 values or rgb(...). Pasting replaces the whole value.
Copy updates Windows and the embedded-browser clipboard from the same click.
Color edits keep the chosen brightness.
Raising brightness from the Off
effect selects Solid. Zero preserves the selected non-Off effect and color for
the next increase. Profiles retain their existing 0-255 HSV Value format.
Off clears the firmware's lighting fields. Tide has its own color cycle and
brightness; color and brightness controls are disabled for that effect. Colors
are board-wide. Firmware 101 briefly blacks out the LEDs when lighting writes
arrive; the number field sends a completed value rather than each typed character.
Breathing fades smoothly inside the board without per-frame USB writes. Tested
per-key RGB updates also caused blackouts and are not exposed as a workaround.

## Fast development and portable builds

Hot reload is the default workflow for Leptos UI work. Use the running watcher for
routine edits, and prioritize preserving its fast feedback in all changes and
refactors. Keep new/moved modules, shared core inputs and assets within watch
coverage. Verify a saved edit appears in the open browser automatically; the
root and inherited `AGENTS.md` files make this an ongoing development requirement.

Install Rust (MSVC), `rustup target add wasm32-unknown-unknown`, and
`cargo install wasm-bindgen-cli --version 0.2.122 --locked`, and
`cargo install cargo-leptos --version 0.3.7 --locked`.

```powershell
cargo test -p macro_core -p macro-rust-port -p macro_ui --locked
.\start.ps1                  # Default: incremental build, watch, open browser
.\dev.ps1                    # Same watcher, followed by its build log
.\stop.ps1                   # Stop this project's watcher and service
.\build.ps1
.\start.ps1 -Release         # Run the portable app without watching
```

CSS saves update styles in place, retaining selection and editor state. Rust UI
changes compile incremental WASM and automatically refresh the page after a
successful build; UI-only edits leave the USB service running. Backend changes
rebuild and restart the service gracefully, then refresh the browser. Shared core
changes rebuild both. This is a client-rendered UI: Rust template edits also need
a WASM rebuild, so cargo-leptos' SSR-only template patcher is not enabled.

The first development build warms a separate dependency cache. Later builds use
unoptimized edited workspace code, cached lightly optimized UI dependencies,
incremental compilation and Leptos component type erasure. Production optimization
and wasm-opt are skipped in watch mode. Generated assets live exclusively in
`target/development-site`; profiles and installed state remain in `app/data`.
Native service output is in `target/development.log`; watcher activity and compiler diagnostics use
`target/development-error.log`. `dev.ps1` follows that build log; Ctrl+C leaves
the watcher running, and `stop.ps1` stops it. A failed compilation keeps the last
successful UI. Start with `-NoBrowser` to reuse the current tab.

`build.ps1 -DebugBuild` uses a debug native service and an optimized WASM UI.
The lockfile pins dependencies. The first build downloads Cargo dependencies;
the running application makes no internet requests. Sources are split by intent,
usually below 200 lines, with inherited `AGENTS.md` files in source domains.
See ARCHITECTURE.md for ownership and protocol boundaries.

## Profiles

Profile exports are portable editable presets. The active profile and last
acknowledged board state are saved locally for startup and macro restoration.
**Export** opens a Windows Save dialog on Desktop with the profile's name and
reports the confirmed path after saving. **Import** opens a Windows JSON picker
on Desktop, validates the file (up to 1 MB), and imports it under an available
profile name before normal automatic application. Cancelling either picker does
nothing. This works in embedded browsers without browser download/file-input support.


