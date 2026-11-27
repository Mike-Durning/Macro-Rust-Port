# AGENTS.md: Loopback API

## 1. Identity & Context
- Role: Translate local JSON requests into serialized service operations.
- Scope: mod owns routes; guard checks host/origin/header; handlers use spawn_blocking.
- Inherits: Follows the architecture and constraints in `crates/server/src/AGENTS.md` and the root `ARCHITECTURE.md`.

## 2. Invariants & Constraints
- Group functions by intent; aim below 200 lines per file. Update this document and
  ARCHITECTURE.md when responsibility or data flow changes. Every source directory
  needs an inherited AGENTS.md. Build artifacts are not source domains.
- Keyboard editing supports only VID 6D7D/PID DCFC, MI_02, usage FF00/2, firmware 101 and layer 1.
- Keyboard protocol commands are limited to 05, 08, 0A, 0B and 10 (hex). No reset, bootloader,
  firmware writes, guessed profile switching or firmware macro-table writes.
- Preserve unrelated/unknown entries and validate device identity. Never retry mutations.
- Keep blocking I/O off the browser/async runtime. Own handles and bound transactions.
- Dark mode is default. No telemetry, external assets, arbitrary scripts or custom drivers.
- Retain F1-F24, eight modifiers, all 25 controls, lighting and named local profiles.

## 3. Component Architecture
| File/Path | Responsibility | Key pattern |
| --- | --- | --- |
| `guard.rs` | guard | Single responsibility |
| `handlers.rs` | handlers | Single responsibility |
| `peripherals.rs` | Cached mouse status and explicit read/apply blocking tasks | Typed mouse boundary |
| `mouse_profiles.rs` | Separate mouse list/save/rename/delete and explicit full-preset application | Typed preset boundary |
| `transfer.rs` | Import/export blocking tasks without the device service lock | File dialog adapter |
| `shutdown.rs` | Null-only guarded shutdown request and development watcher stop | Native lifecycle adapter |
| `mod.rs` | Routes, static serving, optional development routes and shared guard/CSP | Router composition |

## 4. Data Flow (Inbound/Outbound)
- Input: inherited domain contracts, validated user draft/profile data or actual HID replies.
- Processing: mod owns routes; guard checks host/origin/header; handlers use spawn_blocking.
- `/api/devices/naga-x` reports presence/cached mouse snapshot; `/connect` accepts
  null only for a diagnostic full read. Native monitoring owns automatic recovery. `/apply`
  accepts MouseApplyRequest with a typed change/expected snapshot; no raw reports
  or paths. All share an independent registry lock and existing origin/write guards.
  No mouse endpoint touches keyboard settings/profiles or retries failed writes.
  `/api/state` is cached too; native connections.rs runs both monitors every three
  seconds even with the UI closed. read_generation changes only after a full read.
  Mouse `/profiles` lists complete independent presets; save/rename/delete are local
  metadata operations. `/profiles/apply` accepts a typed expected snapshot/preset,
  validates names/schema before USB and performs one acknowledged full transaction.
  An apply error requests a read on the next monitor tick, including preflight
  rejection; no failed request is resent. This avoids requiring a hidden refresh action.
  Lighting carries optional RGB plus an exact level. Responses keep the last
  acknowledged color in separate session metadata, never as hardware effect readback.
- `/api/profiles/rename` accepts ID/name and invokes metadata-only service rename.
  `/api/profiles/delete` removes any saved preset, including the applied/last one,
  and returns updated summaries while preserving installed state. Neither applies a preset.
- `/api/shutdown` accepts null only, under the same host/origin/JSON/custom-header
  guards. It stops the owned watcher on a blocking task in active development mode,
  then signals graceful shutdown; Axum finishes the JSON response and in-flight
  requests before exit. No caller paths/PIDs, USB writes or profile changes.
- `/api/profiles/export` accepts a Profile; `/api/profiles/import` opens a native
  picker without a path argument. Both inherit write guards, run blocking file
  work without the service lock, and return null on cancellation. Export reports
  the actual saved path; import returns validated data without applying hardware.
- Development routes are installed before shared headers and origin guards. Only
  feature-enabled watch mode permits the loopback reload WebSocket in CSP. The
  release policy and hardware request contracts stay identical.
- Output: typed state/results to the next boundary. Valid edits apply immediately through one serialized request.
- End-to-end: USB read -> Snapshot -> Leptos edits -> validation -> serialized
  changes -> acknowledgement/readback -> saved profile and installed state. Save profile is disk only.

## 5. Typical AI Task Patterns
- Refactor by semantic responsibility and retain crate boundaries.
- Test function-key coverage, firmware normalization, stale reads, partial failures and no mutation retries.
- Run native contract tests, build native/WASM, launch the real app and inspect browser/device state.
- Hardware verification retains current settings in memory and restores temporary test changes.
