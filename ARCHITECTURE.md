# Architecture

Macro / Rust is a Windows user-mode USB application with a loopback web UI.
Settings editing supports SIDE-KEYBOARD 6D7D:DCFC firmware 101, one layer, 25 actions.
Razer Naga X 1532:0096 firmware 1.0 has a separate 18-control mouse editor.

## Ownership

| Domain | Responsibility | Excluded |
| --- | --- | --- |
| `crates/core/src/` | Shared models, key catalog, binding/profile validation, lighting conversion, protocol framing | OS I/O, browser state |
| `crates/server/src/device/` | Exact HID selection, reused session, control readback and targeted lighting updates | Profiles on disk, UI |
| `crates/server/src/peripherals/` | Exact Naga X session, full mouse snapshots and acknowledged setting/remap transactions | Keyboard packets/profiles, input events, firmware updates |
| `crates/server/src/runtime/` | Windows hotkeys, bounded macro queue, SendInput | Firmware macros, shell execution |
| `crates/server/src/storage/` | Atomic keyboard profiles/installed state, legacy name repair and separate Naga X presets | USB |
| `crates/server/src/profile_transfer/` | Native Desktop file pickers, bounded profile JSON and atomic export | USB, installed state |
| `crates/server/src/service.rs` | Serialize profile application, hardware and runtime consistency | HTTP parsing |
| `crates/server/src/api/` | Loopback JSON endpoints and same-origin guard | Protocol composition |
| `crates/server/src/development/` | Feature-gated development shell, local asset revision fingerprints and reload policy | USB or profile mutations |
| `crates/server/src/connections.rs` | Independent native three-second connection monitors | Settings writes, preset replay |
| `crates/server/src/shutdown.rs` | Latched API/OS graceful shutdown signal | USB/profile mutations |
| `crates/ui/src/state/` | Edit revisions, immediate serialized application, polling and profile workflow | Direct USB/OS access |
| `crates/ui/src/board/` | Physical control selection and remembered display orientation | Firmware slot remapping |
| `crates/ui/src/sidebar/` | Device dropdown/status, Profiles, width/collapse and pinned shutdown control | Profile/USB mutations |
| `crates/ui/src/lifecycle.rs` | Shutdown request/state, polling/editor pause and reload-stop notification | Direct OS access |
| `crates/ui/src/devices/` | Local device selection, Naga X editor/presets and independent apply queue | Keyboard profiles/apply queue, direct USB |
| `crates/ui/src/lighting/` | Shared color/brightness fields, parsing/copy, decimal conversion and keyboard lighting adapter | USB I/O, animation rendering |
| `crates/ui/src/` | Compact workspace, assignment editor, profiles and lighting | Direct USB/OS access |
| `public/` | Local CSS, WASM bootstrap and development-only reload adapter | USB/application behavior |
| `tools/` | Scoped watcher/service process ownership, startup and readiness | Application configuration |

## Data flow

1. Native startup opens only VID 6D7D/PID DCFC, usage FF00/2, path MI_02. A fresh
   metadata read validates firmware 101, one layer and metadata current-layer 1.
2. Read metadata → two 56-byte table blocks → 11-byte lighting block → metadata
   again. Stable identity/profile plus strict frame validation produces Snapshot.
   The normal keymap uses wire selector 0 for both reads and entry writes. Metadata's
   layer value is not this selector. Selector 1 accesses a different table whose
   readback does not describe normal button presses; it is never edited by the app.
3. Axum serves local assets and JSON only on 127.0.0.1:3401. Host and Origin are
   checked; writes require JSON plus a custom header. No CORS or remote assets.
4. Leptos loads Snapshot plus matching installed Profile → editable Profile →
   physical control → binding editor. Assignment, macro, lighting and name edits
   queue application immediately. Selecting or importing a
   preset also queues application. Initial loads and display rotation do not.
   The orientation is stored in browser localStorage, outside profiles and USB data.
   There is no global header. The sidebar shows a device dropdown and connection
   status above that device's Profiles. The mouse has no extra title/refresh row,
   explanatory sidebar note, status banner or lighting/default action footer.
   The native monitor retries opens/full reads every three seconds only for
   disconnected or invalidated devices. Healthy connections retain their handles
   and receive lightweight presence checks. Monitoring continues with the browser
   closed; GET status endpoints only return cached state.
   Pointer capture and arrows/Home/End resize the sidebar within 180-360px.
   Collapse leaves a 52px rail with connection status and reopen controls.
   Width/collapse persist in localStorage without application.
   Hidden profile forms stay mounted. Main-container width selects the editor's
   columns; below 640px the sidebar becomes a collapsible top panel without resizing.
   A bottom-pinned Shut down control remains accessible in the collapsed rail.
   It waits for active UI operations, then makes editors inert and sends guarded
   POST /api/shutdown with null. Acknowledgement pauses polling, reports Service
   stopped and tells the development adapter to stop reconnecting. Errors unlock
   the UI and remain visible in an accessible footer live region.
   Brightness accepts 0.00-100.00% in a number field beside effect, color and speed.
   Enter/blur validates and maps the completed input to the existing 0-255 HSV Value;
   typing and invalid entries do not apply. Escape cancels the entry. Two decimals
   display the actual hardware level; positive inputs use at least Value 1 (~0.39%).
   Zero darkens the current effect while preserving its selection and color.
   Explicit Off displays zero; increasing its brightness selects Solid. This input
   sets brightness, not the internal position of an animation.
   The four lighting controls occupy equal-width columns with identical label rows,
   value-area heights and typography. RGB and hex stack inline with separate copy
   buttons on their right. A square native color input to their left spans both
   rows and opens the browser picker directly, without an intermediate dialog.
   color_value validates three RGB bytes or 3/6-digit hex; color_code commits completed
   entries on Enter/blur through Model::edit, updating hue/saturation while retaining
   brightness. Escape cancels; paste replaces the entire entry even while focused.
   copy_color writes canonical rgb(...) or #RRGGBB via selected-text copy and a
   synchronously started Clipboard API call inside the same click, then restores
   focus. Always update both paths: embedded-browser paste can retain a separate
   clipboard cache even when Windows already has the newly copied value.
   Opening/cancelling/copying never applies a profile. Color styles
   remain linked from public/shell.html and watched.
   The Profiles heading spans the sidebar above matching New/status controls in
   equal-width columns. Status uses a short summary (Ready/Working/Saving/Error/
   Offline/Pending), while full operation details render below across both columns
   in one accessible live region. Rendering/reloading status never queues application.
5. The sync controller validates the complete Profile, then sends it plus the
   Snapshot the UI last read. Only one UI operation runs at a time; editing stays
   available during application. Revision checks retain newer edits and queue them
   against the verified response. Poll responses from before an operation are ignored.
   Invalid/incomplete edits remain pending. An apply failure blocks automatic writes
   until a successful recovery read; reconnects never retry failed mutations.
   A separate baseline Snapshot changes only on full-read hydration or verified
   application. Successful full reads increment read_generation. Ordinary same-
   generation status cannot replace the draft/baseline; a fresh generation hydrates
   actual settings and clears pending old writes instead of replaying them.
   Service reuses its validated board session, rejects stale state and validates
   preserved entries. All HTTP work shares one service lock; blocking
   USB/filesystem operations run on Tokio's blocking pool.
   Shared `crates/core/src/profile_names.rs` rules reject names already owned by another ID
   after trimming and case-insensitive comparison. The UI reports collisions at
   the name field and keeps them pending; storage repeats the check under the
   service lock before any USB/runtime mutation and before standalone saves.
   New copies, imports and unnamed board drafts choose an available numbered name.
   Import/export uses dedicated loopback POST endpoints and native Windows Save/Open
   dialogs starting on the Desktop known folder. A fresh STA thread owns COM; file
   work runs on a blocking task without the service lock. Paths come only from the
   picker. Export validates the draft, writes atomically and reports the actual path;
   import reads at most 1 MB and validates before returning a Profile to UI sync.
   Cancellation does not change drafts, saved profiles or hardware. Browser Blob
   downloads and HTML file inputs are not used, so embedded-browser support is unnecessary.
6. Reconfigure macro registrations when bindings change. Control updates write
   differences once, then compare full readback of all 25 controls, lighting and
   device metadata. Lighting-only updates check metadata/current lighting, send
   one final block and accept its strict echo acknowledgement. Save the named
   profile, configure changed macro triggers and atomically save installed state.
7. An apply failure invalidates the board session and cached snapshot, disables
   macros and reports the error. Mutations are never resent. The native monitor
   reads settings again; UI recovery discards failed/pending writes and accepts
   only subsequent new edits or explicit preset selection.
8. Installed state includes the applied Profile and exact Snapshot separately from
   editable profile files. Successful automatic application also saves the named
   profile locally. The standalone Save profile action remains disk only for offline edits.
   Startup/reload enables macros only when the board matches installed state.
   The UI reloads matching installed definitions so host macro sequences survive
   automatic recovery reads. Selecting a saved profile loads and automatically applies its preset.
   Native monitoring checks USB serial/presence every three seconds and clears macro
   registrations on disconnect. Reconnection reads configuration bytes once and
   restores host macros only when actual settings match installed state.
   Before service startup reads installed state, storage repairs legacy duplicate
   names with available numbered suffixes. The installed profile keeps its name;
   every profile retains its ID, bindings and lighting, and active.json is unchanged.
   Profile-row rename/delete controls send dedicated local operations without
   selecting a preset or queuing USB application. Rename changes only the saved
   name, plus the matching installed name when applicable; installed bindings and
   Snapshot remain intact even when the saved preset has offline edits. Delete
   removes any saved preset immediately without confirmation, including the
   applied or last preset. Its separate installed copy and running macros stay
   intact. Deleting the editable preset retains its draft with a cleared saved ID
   while cancelling pending application that would recreate it. Polling/reloading
   never saves a deleted preset; subsequent explicit edits follow normal autosave.
9. Macro hotkey thread → single bounded queue → executor waits for released
   modifiers → atomic press/release input batches or Unicode text → cancellable
   pauses. Generation changes cancel execution when switching profiles or stopping.
   No arbitrary scripts, process launches, services, kernel drivers or firmware edits.

## Device selection and Naga X editing

The device dropdown persists only a localStorage display choice. Switching devices
does not edit/apply a Profile or change the board baseline. The keyboard editor and
profile forms stay mounted together, hidden while the mouse view is selected.

`GET /api/devices/naga-x` reports cached presence and the verified mouse snapshot.
The native three-second monitor opens exact MI_03 consumer 0C/1 when disconnected,
validates firmware/serial/layout and reads all settings. It stops full reads once
healthy. A retained read-only POST /connect supports diagnostics; the UI needs no
refresh buttons. POST /apply accepts a typed change and expected snapshot. A fresh
full preflight must match before any mutation; each write is sent once and fully
read back. Failed transactions invalidate settings until automatic read recovery.
Each successful full read increments read_generation; UI hydration discards old
pending edits. Presence, reload and reconnection never apply settings or presets.

The selected device gets its own Profiles sidebar. MouseProfile is independent
of keyboard Profile: it stores 18 typed bindings, polling, both DPI axes, both raw
brightness levels and optional saved RGB intent. app/data/naga-x/profiles contains
atomic UUID JSON files with shared trimmed/case-insensitive name rules. New copies
current verified settings locally; rename/delete are disk only. Ordinary field
edits autosave only acknowledged settings. Selected preset ID is a local display
preference; reload restores it only when numeric/button settings match, with no write.
Explicit preset selection sends a complete target through /profiles/apply: validate
name/schema/unknown preservation before any write, compare fresh expected state,
write differences once and verify the complete final snapshot. Mouse files never
change keyboard profiles, active.json or macro registrations.

The mouse editor uses the supplied top/side photos, all 12 numbered side buttons,
left/right/wheel press/up/down and cycle. It supports keyboard keys/F1-F24 with
eight modifiers, native mouse actions, media, disable and factory bindings.
Polling is 125/500/1000 Hz; linked DPI is 100-18000; Solid RGB lighting brightness is
0-100%, with an exact RGB color linked across the wheel and side-button lighting
zones. Defaults are 1000 Hz, 1000 DPI and green at 10%; there is no visible defaults action.
Mouse lighting uses the same Color, ColorCode and Brightness components, clipboard
code, percentage conversion and CSS as the keyboard. Signal/callback adapters own
device edits: keyboard RGB converts to its existing HSV representation; the mouse
retains all three RGB bytes and sends one Lighting change with the selected raw level.
Both panels show Effect, Color, Speed and Brightness; mouse Solid is fixed and
Speed is disabled. Completed mouse field edits apply immediately without action buttons.
Color edits preserve brightness, brightness edits preserve the chosen color and
zero retains it. Readback checks both brightness selectors. last_lighting_color
is separate last-acknowledged session metadata, not a hardware effect read. It is
cleared on a fresh session or failure. An unknown color displays empty code fields
and a neutral swatch; brightness-only edits then preserve the current effects.
Loading, copying, cancelling and refreshing never apply a color. Visible color
still requires physical verification because there is no validated effect read.

Mouse contracts, queue and registry lock are independent of keyboard profiles and
runtime. Detailed ownership, commands, layer normalization and hardware evidence
live in [the peripheral architecture](crates/server/src/peripherals/ARCHITECTURE.md).

## Development flow

`start.ps1` defaults to cargo-leptos watch; `-Release` selects the portable app.
`build.ps1` also compiles `tools/launcher.rs` to root `Macro-Rust.exe`. Double-click
launches the hidden `tools/desktop-launch.ps1`, serializes concurrent starts,
delegates ownership/readiness to `start.ps1 -Release`, then opens the default browser.
Startup errors appear in a dialog. Keep this launcher with the project scripts;
the separate `app/` directory remains the portable service/assets/data package.
Hot reload is the default UI development workflow. Every change and refactor must
preserve watch coverage for UI modules, shared core inputs, styles/assets and
relevant build inputs. Prioritize short edit-to-browser feedback and verify saved
UI edits appear automatically while UI-only changes leave the service running.

`tools/` records watcher PID plus start time and verifies executable paths before
stopping this project's processes. Child builds use the project's `target/` cache;
the native child receives `MACROPAD_ROOT=app` to preserve the existing data store.
The generated site is confined to `target/development-site`, never `app/data`.
Sidebar shutdown uses the same watcher record from native development/watcher.rs:
derive the workspace from the known executable location, verify its recorded
cargo-leptos path and creation time, then terminate through the verified process
handle and remove the record. Never accept a path/PID from the browser. Release
shutdown needs no watcher or external script. The latched shutdown signal stops
Axum accepting connections while draining the response and in-flight operations;
main cancels macro execution before exiting. Saved data and onboard settings are
untouched. Build-restart OS signals keep the watcher running.
`public/shell.html` avoids cargo-leptos' reserved index.html asset name; development
serves that shell at `/`, while portable packaging copies it to `site/index.html`.

File watcher -> incremental native/WASM build or asset copy -> loopback WebSocket
on 127.0.0.1:3402 -> development adapter -> local revision endpoint. CSS content
changes replace stylesheet links in place. WASM/JS/HTML changes or a new server
PID refresh the page. Only successful builds trigger a refresh. UI-only builds
leave the native process running. Native rebuilds use Windows Ctrl+Break, handled
alongside Ctrl+C so Axum can finish in-flight requests before exiting.

The `development` Cargo feature and `LEPTOS_WATCH` jointly enable shell injection,
revision routes and the narrowly scoped WebSocket CSP permission. Release builds
exclude that module, and portable packaging excludes `development.js`. No reload
path calls an apply endpoint; initial UI load reads installed state without
queuing hardware writes. The CSR architecture is retained: CSS is hot swapped,
while Rust view/logic changes rebuild WASM and reload. SSR template patching is
not applicable. Fast profiles omit release optimization, debug symbols and WASM
debug assertions; dependencies are cached, edited workspace code stays opt-level 0.

## Protocol

The report payload is 64 bytes with a zero report ID in the 65-byte Windows buffer.
Only opcodes 05, 08, 0A, 0B and 10 (hexadecimal) are permitted. Reads can retry
within 1.5 seconds; writes are never retransmitted. hidapi's native Windows backend
uses the Windows HID driver and a bounded overlapped write.

- Info: 06 05 → AA 05; validate PID, firmware and profile/layer metadata.
- Table read: 06 08 3A offset 00 00 00 → AA 07 3A with matching echo. Data at
  byte 8; concatenate offsets 0 and 56, decode first 100 bytes into 25 entries.
- Entry write: 06 10 07 (slot*4) 00 00 00 00 type c1 c2 c3. Ack AA 10 length 1
  must echo offset/selector and the four bytes. Full snapshot verification follows.
  Core fixes the base selector at 0; callers cannot pass metadata's layer value.
  Vendor packets and physical Windows input established this distinction: normal
  Key 4 emitted Numpad minus from selector 0 even when selector 1 contained F5.
- Lighting read: 06 0A → AA 0A 0B; block bytes 5..15.
- Lighting write: 06 0B 0B 00 00 + block; AA 0B length 1 echoes block. Readback
  contains firmware-normalized state; Off clears fields 3..10, custom modes set
  flag=1/index=FF, Tide sets flag=0/index=7/HSV=FF. Preserve reserved fields.

### Lighting write behavior on firmware 101

Physical observation on this exact board separates smooth onboard animation from
smooth USB updates. Breathing fades internally after one configuration write.
Refresh settings does not black out the LEDs. Lighting writes do: removing UI debounce
and reusing the handle did not eliminate the blackout during brightness dragging.

User-approved diagnostic probes also tested vendor RGB table read 13, bulk RGB
write 12 and single-LED write 14, plus Custom mode 5. The device acknowledged and
retained the requested colors, but repeated identical bulk writes and repeated
identical writes to key 1 both visibly flashed the whole board. These paths are
not a verified workaround and are not enabled in the application. A partial 0B
write of only HSV Value was ignored. Every diagnostic restored the original
lighting/RGB state from memory and verified it; no backup files were created.

The vendor configurator's `setBrightness` method is empty; its brightness UI calls
the full `setLightConfig` write. No separate live brightness command was found in
that API. USB acknowledgement latency cannot establish flicker-free LED behavior;
future alternatives require physical observation before claiming a fix.
An additional documented-mode probe tried Breathing at speed 0: an initial hold
was reported as steady, but a 20-second test repeatedly writing a fixed Value of
96 kept the LEDs off until restoration. Speed 0 is not a verified way to control
the animation's position or provide live static brightness.
Protocol sources: [vendor API](https://www.sdcx-tech.com/_next/static/chunks/app/page-d9d5d77b708a6b59.js),
[exact board layout](https://www.sdcx-tech.com/_next/static/chunks/2064.0f654b01b0113a16.js).

Slots 0..15 are keys. Slots 16..24 are knobs 1..3, each press/CCW/CW: 16/17/18,
19/20/21 and 22/23/24. The user's physical test exposed the previous reversed
direction labels: counter-clockwise emitted the Volume Up stored in slot 20,
while clockwise emitted Volume Down in slot 21. core/controls.rs owns the shared
KnobAction slot/label/symbol mapping; the UI uses it for direction selection and
editor titles in every orientation. This fixes interpretation without moving
bindings, rewriting profiles or changing device settings. Keyboard entries are
20 modifiers usage 00; unassigned is 13 00 00 00; media is 30 usageLo usageHi 00.
Unknown entries remain exact bytes in the same slot until intentionally replaced.

## Scope and size

Three small crates separate shared contracts, native service and browser UI.
Runtime uses a native executable and local
WASM assets. Cargo build caches are development artifacts, excluded from Git and
the portable app. No database, SSR runtime or Node/npm.
`build.ps1` packages the native executable and local site assets into `app/`.
Every source directory inherits a nearby AGENTS.md, updated with file ownership
and input/processing/output. Target files stay near 200 lines; cohesive tables or
tests may be larger when documented.

