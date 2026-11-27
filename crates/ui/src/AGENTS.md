# AGENTS.md: Workspace UI

## 1. Identity & Context
- Role: Render board, assignment, lighting and profile workflows.
- Scope: app owns layout/polling, sidebar owns connection controls and local sizing,
  board owns 25 controls/orientation, lighting owns settings, state owns automatic
  application, widgets owns key/modifier inputs.
- Inherits: Follows the architecture and constraints in `crates/ui/AGENTS.md` and the root `ARCHITECTURE.md`.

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
- All view/state work inherits the hot reload priority in `crates/ui/AGENTS.md`.
  Keep new/moved modules watched and safe to initialize after a Rust/WASM reload;
  initialization must not itself enqueue profile application or replay draft edits.

## 3. Component Architecture
| File/Path | Responsibility | Key pattern |
| --- | --- | --- |
| `app.rs` | Header-free workspace, lifecycle context and polling timer | Composition |
| `lifecycle.rs` | Shutdown request, pending/stopped/error state and reload-stop notification | Service lifecycle |
| `sidebar/` | Device dropdown, connection status, per-device profiles, collapse and width | Display state boundary |
| `devices/` | Local selection and independent 18-control Naga X editor; see its AGENTS.md | Separate reactive state |
| `board/` | Physical controls and local orientation | Stable slot identity |
| `editor/` | Inherited domain; see its AGENTS.md | Module boundary |
| `lib.rs` | lib | Single responsibility |
| `lighting/` | Shared color/decimal brightness fields and keyboard lighting row; see its AGENTS.md | Device adapters |
| `profiles/` | Sidebar, profile actions and shared status notice; see its AGENTS.md | Module boundary |
| `state/` | Inherited domain; see its AGENTS.md | Module boundary |
| `widgets.rs` | widgets | Single responsibility |

## 4. Data Flow (Inbound/Outbound)
- Input: inherited domain contracts, validated user draft/profile data or actual HID replies.
- Processing: Controlled inputs update Model; state validates and serializes automatic writes. Display orientation stays outside profile data.
- Sidebar displays device selection and automatic connection status above device-specific Profiles. Width and collapse stay
  in localStorage, never in Profile or Snapshot. Collapse retains mounted profile
  forms and leaves connection status available in a compact rail. The main
  editor responds to its available container width as the sidebar resizes.
- Bottom-pinned shutdown stays available in the collapsed rail. Disable it during
  device/profile operations. Pending/acknowledged shutdown makes editors inert and
  pauses status polling; failures unlock the UI and show an actionable footer error.
  Successful shutdown notifies the development adapter to stop reconnecting.
- Device selection persists only in localStorage. The mouse view hides mounted
  keyboard profiles/editor and shows mouse profiles, photos, bindings and settings.
  Selection cannot enter the keyboard apply queue or change its snapshot/draft.
  Native reconnection reads increment read_generation; UI hydration discards old
  queued edits and never applies a preset. Mouse operation feedback lives in its
  Profiles header, without a second mouse heading/status or lighting action footer.
- Brightness accepts 0.00-100.00%, committed on Enter/blur and converted to the
  existing 0-255 HSV Value. Typing/invalid input never queues writes. Two-decimal
  display reflects the hardware step; any positive input keeps a nonzero level.
  Zero retains the chosen effect/color. Raising explicit Off selects Solid.
  Tide remains board controlled. All four lighting controls share one row.
- Lighting columns have equal width. RGB and hex entries stack inline, each with
  a copy button on its right and a full-height square swatch on their left.
  The native swatch opens the browser picker directly. Labels/value areas share
  explicit row heights and typography, including the range control.
  Valid pasted RGB/hex commits through Model::edit without changing brightness;
  copying only writes the chosen format to the clipboard. Copy starts inside the
  click and paste replaces a code completely, including an already-focused entry.
- Output: typed state/results to the next boundary. Valid edits apply immediately through one serialized request.
- End-to-end: USB read -> Snapshot -> Leptos edits -> validation -> serialized
  changes -> acknowledgement/readback -> saved profile and installed state. Save profile is disk only.

## 5. Typical AI Task Patterns
- Refactor by semantic responsibility and retain crate boundaries.
- Iterate through root `start.ps1`/`dev.ps1` watch mode and verify automatic browser
  updates after saving. UI-only changes must leave the native service running.
- Test function-key coverage, firmware normalization, stale reads, partial failures and no mutation retries.
- Run native contract tests, build native/WASM, launch the real app and inspect browser/device state.
- Hardware verification retains current settings in memory and restores temporary test changes.
