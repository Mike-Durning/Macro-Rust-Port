# AGENTS.md: Core models and protocol

## 1. Identity & Context
- Role: Turn validated profiles into exact protocol bytes.
- Scope: Bindings, keyboard catalog, lighting, shared models, protocol and profile validation.
- Inherits: Follows the architecture and constraints in `crates/core/AGENTS.md` and the root `ARCHITECTURE.md`.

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
| `bindings.rs` | bindings | Single responsibility |
| `catalog.rs` | catalog | Single responsibility |
| `controls.rs` | Shared physical knob actions, firmware slots, labels/symbols and direction regression | Stable control identity |
| `lib.rs` | lib | Single responsibility |
| `lighting.rs` | lighting | Single responsibility |
| `model.rs` | State/profile requests and confirmed export path results | Typed boundaries |
| `peripherals.rs` | Exact Naga X IDs and descriptor-only status/identity DTOs | Separate connection contract |
| `naga/` | Exact mouse controls, bindings, presets, snapshot/changes, limits and protocol | Independent mouse contract |
| `profiles.rs` | Profile schema, bindings and snapshot conversion | Pure validation |
| `profile_names.rs` | Name length/uniqueness and bounded numbered copy names | Shared UI/storage rules |
| `protocol.rs` | Base-keymap framing, strict acknowledgements and metadata validation | Fixed wire selector |

## 4. Data Flow (Inbound/Outbound)
- Input: inherited domain contracts, validated user draft/profile data or actual HID replies.
- Processing: Bindings, keyboard catalog, lighting, shared models, protocol and profile validation.
- Peripheral status and its MouseSnapshot/MouseProfile are separate from keyboard Snapshot/Profile.
  AppState and PeripheralStatus expose read_generation for successful full reads;
  routine presence polls and setting writes do not increment it.
  Naga contracts frame all 18 controls, polling/DPI/static RGB and brightness for both LED zones, preserving
  unknown functions and fixing normal profile/layer selectors to zero.
- Key-table reads and writes always frame base selector 0. Metadata still requires
  current-layer 1; it must never supply a table selector. Callers cannot select a bank.
- Firmware 101 encoder slots are press/counter-clockwise/clockwise: 16/17/18,
  19/20/21 and 22/23/24. KnobAction owns this mapping for UI selection and names.
  Correcting a direction label must never reorder saved bindings or wire entries.
- Name validation consumes the draft ID/name plus saved summaries, excluding only
  the same nonempty ID. Trim/case normalization and available-name generation are
  shared by browser validation, service preflight and legacy storage migration.
- Output: typed state/results to the next boundary. Valid edits apply immediately through one serialized request.
- End-to-end: USB read -> Snapshot -> Leptos edits -> validation -> serialized
  changes -> acknowledgement/readback -> saved profile and installed state. Save profile is disk only.

## 5. Typical AI Task Patterns
- Refactor by semantic responsibility and retain crate boundaries.
- Test function-key coverage, firmware normalization, stale reads, partial failures and no mutation retries.
- Run native contract tests, build native/WASM, launch the real app and inspect browser/device state.
- Hardware verification retains current settings in memory and restores temporary test changes.
