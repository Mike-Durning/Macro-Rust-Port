# AGENTS.md: Leptos crate

## 1. Identity & Context
- Role: Compile the browser UI into WebAssembly.
- Scope: Leptos CSR only, shared core types and same-origin HTTP. No direct Windows calls.
- Inherits: Follows the architecture and constraints in `crates/AGENTS.md` and the root `ARCHITECTURE.md`.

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
- Prioritize hot reload for all UI work. Use root `start.ps1`/`dev.ps1` watch mode,
  and preserve watch coverage when adding/moving modules or shared core inputs.
  Rust view/logic edits rebuild WASM and reload; CSS swaps retain page state.
  UI-only edits must not require a native service restart. Follow the development
  flow in root `ARCHITECTURE.md` and keep its commands/boundaries current.

## 3. Component Architecture
| File/Path | Responsibility | Key pattern |
| --- | --- | --- |
| `Cargo.toml` | Browser crate metadata and Leptos/WASM dependencies | Crate boundary |
| `src/` | Inherited domain; see its AGENTS.md | Module boundary |

## 4. Data Flow (Inbound/Outbound)
- Input: inherited domain contracts, validated user draft/profile data or actual HID replies.
- Processing: Leptos CSR only, shared core types and same-origin HTTP. No direct Windows calls.
- Output: typed state/results to the next boundary. Valid edits apply immediately through one serialized request.
- End-to-end: USB read -> Snapshot -> Leptos edits -> validation -> serialized
  changes -> acknowledgement/readback -> saved profile and installed state. Save profile is disk only.

## 5. Typical AI Task Patterns
- Refactor by semantic responsibility and retain crate boundaries.
- Verify a saved UI source edit reaches the open browser automatically through the
  watcher. Reload initialization must never queue a board mutation or replay edits.
- Test function-key coverage, firmware normalization, stale reads, partial failures and no mutation retries.
- Run native contract tests, build native/WASM, launch the real app and inspect browser/device state.
- Hardware verification retains current settings in memory and restores temporary test changes.
