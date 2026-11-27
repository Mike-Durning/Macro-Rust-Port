# AGENTS.md: Core contract checks

## 1. Identity & Context
- Role: Verify wire and configuration contracts without USB.
- Scope: Function-key coverage, malformed frames, normalization, limits and preservation.
- Inherits: Follows the architecture and constraints in `crates/core/AGENTS.md` and the root `ARCHITECTURE.md`.

## 2. Invariants & Constraints
- Group functions by intent; aim below 200 lines per file. Update this document and
  ARCHITECTURE.md when responsibility or data flow changes. Every source directory
  needs an inherited AGENTS.md. Build artifacts are not source domains.
- Only VID 6D7D/PID DCFC, MI_02, usage FF00/2, firmware 101 and layer 1 are supported.
- Keyboard protocol commands are limited to 05, 08, 0A, 0B and 10 (hex). No reset, bootloader,
  firmware writes, guessed profile switching or firmware macro-table writes.
- Preserve unrelated/unknown entries and validate device identity. Never retry mutations.
- Keep blocking I/O off the browser/async runtime. Own handles and bound transactions.
- Dark mode is default. No telemetry, external assets, arbitrary scripts or custom drivers.
- Retain F1-F24, eight modifiers, all 25 controls, lighting and named local profiles.

## 3. Component Architecture
| File/Path | Responsibility | Key pattern |
| --- | --- | --- |
| `binding_contracts.rs` | binding contracts | Single responsibility |
| `protocol_contracts.rs` | Exact base-table packets, acknowledgements, metadata and lighting | Captured wire contracts |
| `profile_name_contracts.rs` | Case/whitespace collisions, same-ID updates and bounded copy names | Name contracts |
| `naga_contracts.rs` | Captured 18-control layout, all keys/modifiers, ranges, framing and normal selectors | Mouse contracts |
| `naga_lighting_contracts.rs` | Both LED selectors, exact RGB framing, byte bounds and brightness echo rejection | Two-zone lighting contracts |

## 4. Data Flow (Inbound/Outbound)
- Input: inherited domain contracts, validated user draft/profile data or actual HID replies.
- Processing: Function-key coverage, malformed frames, normalization, limits and preservation.
- Keep the regression separating metadata current-layer 1 from wire selector 0.
  Self-consistent read/write round trips alone cannot prove physical key output.
- Output: typed state/results to the next boundary. Valid edits apply immediately through one serialized request.
- End-to-end: USB read -> Snapshot -> Leptos edits -> validation -> serialized
  changes -> acknowledgement/readback -> saved profile and installed state. Save profile is disk only.

## 5. Typical AI Task Patterns
- Refactor by semantic responsibility and retain crate boundaries.
- Test function-key coverage, firmware normalization, stale reads, partial failures and no mutation retries.
- Run native contract tests, build native/WASM, launch the real app and inspect browser/device state.
- Hardware verification retains current settings in memory and restores temporary test changes.
