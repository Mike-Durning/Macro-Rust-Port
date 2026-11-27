# AGENTS.md: Host macros

## 1. Identity & Context
- Role: Execute bounded macros through Windows user-mode input.
- Scope: hotkeys owns registrations, execution owns queue/cancellation, input owns SendInput encoding.
- Inherits: Follows the architecture and constraints in `crates/server/src/AGENTS.md` and the root `ARCHITECTURE.md`.

## 2. Invariants & Constraints
- Group functions by intent; aim below 200 lines per file. Update this document and
  ARCHITECTURE.md when responsibility or data flow changes. Every source directory
  needs an inherited AGENTS.md. Build artifacts are not source domains.
- Only VID 6D7D/PID DCFC, MI_02, usage FF00/2, firmware 101 and layer 1 are supported.
- Only protocol commands 05, 08, 0A, 0B and 10 (hex) may reach USB. No reset, bootloader,
  firmware writes, guessed profile switching or firmware macro-table writes.
- Preserve unrelated/unknown entries and validate device identity. Never retry mutations.
- Keep blocking I/O off the browser/async runtime. Own handles and bound transactions.
- Dark mode is default. No telemetry, external assets, arbitrary scripts or custom drivers.
- Retain F1-F24, eight modifiers, all 25 controls, lighting and named local profiles.

## 3. Component Architecture
| File/Path | Responsibility | Key pattern |
| --- | --- | --- |
| `execution.rs` | execution | Single responsibility |
| `hotkeys.rs` | hotkeys | Single responsibility |
| `input.rs` | input | Single responsibility |
| `mod.rs` | mod | Single responsibility |
| `tests.rs` | tests | Single responsibility |

## 4. Data Flow (Inbound/Outbound)
- Input: inherited domain contracts, validated user draft/profile data or actual HID replies.
- Processing: hotkeys owns registrations, execution owns queue/cancellation, input owns SendInput encoding.
- Output: typed state/results to the next boundary. Valid edits apply immediately through one serialized request.
- End-to-end: USB read -> Snapshot -> Leptos edits -> validation -> serialized
  changes -> acknowledgement/readback -> saved profile and installed state. Save profile is disk only.

## 5. Typical AI Task Patterns
- Refactor by semantic responsibility and retain crate boundaries.
- Test function-key coverage, firmware normalization, stale reads, partial failures and no mutation retries.
- Run native contract tests, build native/WASM, launch the real app and inspect browser/device state.
- Hardware verification retains current settings in memory and restores temporary test changes.
