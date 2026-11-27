# AGENTS.md: Macro Rust Port

## 1. Identity & Context
- Role: Maintain the Windows Rust/Leptos SIDE-KEYBOARD configurator and separate Razer Naga X editor.
- Scope: All source domains; see ARCHITECTURE.md for the full data flow.
- Inherits: Grand strategy: follow ARCHITECTURE.md and the current Rust source contracts.

## 2. Invariants & Constraints
- Group functions by intent; aim below 200 lines per file. Update this document and
  ARCHITECTURE.md when responsibility or data flow changes. Every source directory
  needs an inherited AGENTS.md. Build artifacts are not source domains.
- Keyboard editing supports only VID 6D7D/PID DCFC, MI_02, usage FF00/2, firmware 101 and layer 1.
- Razer Naga X 1532:0096 settings use a separate typed feature-report protocol through
  physical MI_03, usage 0C/1. Validate responses and readback; never read input events.
  Device selection is local display state; never apply keyboard profiles to a mouse.
- Naga X firmware 1.0 exposes side controls 40-4B and main controls 01/02/03/09/0A/60.
  Its normal mappings use profile 0/layer selector 0 even when replies contain 1.
  Support all catalog keys/eight modifiers. Polling: 125/500/1000 Hz; DPI: 100-18000;
  linked static RGB color and brightness for wheel and side buttons: 0-100%. Defaults:
  1000 Hz, 1000 DPI, 10%; reload never applies. Read both lighting selectors and
  send effect/brightness to each; one successful brightness read cannot verify
  either the effect or both physical zones. Confirm lighting visually.
  Reuse the macropad's color/brightness fields and styles. Color changes retain
  brightness; brightness changes retain the selected color. Last acknowledged
  mouse color is session metadata, never fabricated hardware effect readback.
  See `crates/server/src/peripherals/ARCHITECTURE.md` for exact mouse ownership/protocol.
- Metadata current-layer 1 is validated separately from key-table addressing:
  normal/base keys use wire selector 0. Never copy metadata's layer value into a
  table request. Alternate selector 1 is outside the supported editing scope.
- Keyboard protocol commands are limited to 05, 08, 0A, 0B and 10 (hex). No reset, bootloader,
  firmware writes, guessed profile switching or firmware macro-table writes.
- Preserve unrelated/unknown entries and validate device identity. Never retry mutations.
- Keep blocking I/O off the browser/async runtime. Own handles and bound transactions.
- Dark mode is default. No telemetry, external assets, arbitrary scripts or custom drivers.
- Retain F1-F24, eight modifiers, all 25 controls, lighting and named local profiles.
- Profile names must be unique after trimming and case-insensitive comparison.
  Share the rule across UI/storage, reject before USB mutation, and preserve IDs
  and installed state when repairing legacy duplicates with numbered names.
- Per-profile rename/delete actions are local metadata operations; they must not
  select/apply a preset or alter board settings. Keep the installed profile's
  name consistent on disk and in memory. Delete any saved preset immediately,
  without confirmation, including the applied/last preset; retain installed state
  and running macros separately so deletion never changes the board.
- Import/export uses native Windows JSON file pickers starting on Desktop. Report
  confirmed export paths; cancellation does nothing. File dialogs never own the
  device service lock, and browser requests may not supply arbitrary file paths.
- Auto-apply valid edits immediately through one acknowledged transaction. Keep newer edits
  during a write. After failure, discard pending writes and wait for a fresh automatic read.
  A native monitor checks both devices every three seconds, reconnects/read-validates
  disconnected devices and stops opening/reading settings once healthy. Never replay edits.
  Connection monitoring continues with the browser closed.
- Board orientation is a local display preference; never remap firmware slots for it.
- Encoder wire order is press/counter-clockwise/clockwise, shared through core
  KnobAction. Direction-label fixes must not swap USB entries or saved bindings.
- The workspace has no global header. The device dropdown and connection status
  sit above the selected device's Profiles in the sidebar. There are no manual refresh
  buttons, mouse heading, explanatory sidebar note or lighting/default action footer. Sidebar width/collapse are local display preferences;
  dragging, keyboard resizing and collapse must never queue application.
- Default startup is incremental development watch mode; use `start.ps1 -Release`
  for portable execution. Preserve CSR and distinguish CSS hot swaps from Rust reloads.
- The sidebar's bottom Shut down control uses guarded POST /api/shutdown with null.
  Drain in-flight requests before exiting and stop only the verified project watcher
  in development mode. Never change saved profiles or device settings on shutdown.
- Hot reload is the default UI development workflow and a priority for every change.
  Use the running watcher for routine edits; preserve watch coverage when adding or
  moving modules, styles, assets or build inputs. Review effects on rebuild/reload
  behavior and keep development speed in mind when changing tooling or architecture.
- Keep development assets under `target/development-site` and data under `app/data`.
  Reloads must never queue an apply or replay edits; dev routes require feature and watch mode.

## 3. Component Architecture
| File/Path | Responsibility | Key pattern |
| --- | --- | --- |
| `Cargo.toml` | Workspace, fast development profiles and cargo-leptos watch settings | Separate build modes |
| `build.ps1` | Package the native executable and local web assets into `app/` | Portable build |
| `Macro-Rust.exe` | Generated double-click release launcher; requires adjacent scripts and app/ | Desktop entry |
| `crates/` | Inherited domain; see its AGENTS.md | Module boundary |
| `public/` | Inherited domain; see its AGENTS.md | Module boundary |
| `tools/` | Watcher/service lifecycle; see its AGENTS.md | Verified process ownership |
| `start.ps1`, `dev.ps1`, `stop.ps1` | Default watch launcher, activity log and shutdown | Thin entry points |

## 4. Data Flow (Inbound/Outbound)
- Input: inherited domain contracts, validated user draft/profile data or actual HID replies.
- Processing: All source domains; see ARCHITECTURE.md for the full data flow.
- Output: typed state/results to the next boundary. Valid edits apply immediately through one serialized request.
- End-to-end: USB read -> Snapshot -> Leptos edits -> validation -> serialized
  changes -> acknowledgement/readback -> saved profile and installed state. Save profile is disk only.

## 5. Typical AI Task Patterns
- Refactor by semantic responsibility and retain crate boundaries.
- Test function-key coverage, firmware normalization, stale reads, partial failures and no mutation retries.
- Profile autosave is persistence; do not create per-change backups or automatic board restoration.
- Test immediate queue handoff, edits during writes, failure blocking and rotated key positions.
- Test all 18 Naga X controls, setting limits and switching devices without
  configuration writes. Keep each device's profiles/editor mounted but hidden in the other view.
  Mouse presets are separate typed JSON under app/data/naga-x/profiles; create, rename
  and delete are disk only. Selecting a preset explicitly applies it once with readback.
  Autosave only acknowledged mouse settings, preserving exact DPI axes and zone levels.
- For development tooling, verify real CSS state preservation, automatic Rust reloads,
  backend restart, unchanged board/profile data and release isolation.
- For UI changes, verify a saved source edit appears in the open browser through
  watch mode. Reuse `start.ps1 -NoBrowser` or `dev.ps1 -NoBrowser` for the current tab;
  a manual refresh or successful compilation alone does not verify hot reload.
- The Profiles heading sits above equal-width, equal-height New/status controls.
  Use short status labels and show full operation details across the width below;
  preserve actionable errors and the accessible status live region.
- Run native contract tests, build native/WASM, launch the real app and inspect browser/device state.
- Hardware verification retains current settings in memory and restores temporary test changes.
- Verify lighting visually: on firmware 101, even identical approved diagnostic RGB
  writes (12/14) flashed the whole board. Breathing is an onboard animation; USB
  acknowledgement speed does not prove smooth dimming. See ARCHITECTURE.md.
