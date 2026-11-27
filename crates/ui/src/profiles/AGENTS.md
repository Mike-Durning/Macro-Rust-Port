# AGENTS.md: Profile UI

## 1. Identity & Context
- Role: Manage named local presets and portable JSON exchange.
- The parent sidebar owns device selection/connection status, resizing and collapse. This
  component renders keyboard Profiles and stays mounted while collapsed or while
  the independent mouse editor and its own Profiles are selected.
- Scope: mod owns sidebar/name/save controls; list_item owns row selection and
  inline rename/delete; status_notice renders a compact badge and full feedback
  below the profile heading; transfer owns import/export. Only state/sync.rs sends apply requests.
- Inherits: Follows the architecture and constraints in `crates/ui/src/AGENTS.md` and the root `ARCHITECTURE.md`.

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
| `mod.rs` | Profile list/name feedback, offline save/delete and transfer controls | Reactive view |
| `list_item.rs` | Separate row selection, stacked equal-height rename/delete buttons and inline editor | Row component |
| `status_notice.rs` | Compact state badge with full operation details beneath the header controls | Accessible live region |
| `transfer.rs` | Native picker requests, confirmed export paths and unique imported names | Local transfer |

## 4. Data Flow (Inbound/Outbound)
- Input: inherited domain contracts, validated user draft/profile data or actual HID replies.
- The Profiles heading spans the header. New/status controls share equal width and
  height, with short status labels; full messages span both columns underneath.
  Preserve actionable errors, busy/offline/pending feedback and the single live
  region. Rendering status must not mutate Model state.
- Processing: Valid imported presets and selected profiles enter the editable Profile and queue automatic application. Export and standalone Save remain local operations.
- Import/export buttons use guarded JSON requests for native Windows pickers, not
  browser downloads or file inputs. Export reports the confirmed location. Import
  validates the returned Profile, clears its ID, chooses a unique name, then queues
  normal sync. Cancellation leaves the current draft and apply queue unchanged.
- Name edits show inline collision feedback; invalid names cannot apply/save.
  Imported copies clear their external ID and receive a unique local name before sync.
- Each row has separate rename/delete actions beside selection. Rename offers
  Save/Cancel, Enter to save and Escape to cancel, with shared name validation.
  These actions never select/apply that preset. Delete immediately without a
  confirmation, including the applied or last preset; disable actions only while
  busy. The separate installed settings keep running after saved-preset deletion.
- Output: typed state/results to the next boundary. Valid edits apply immediately through one serialized request.
- End-to-end: USB read -> Snapshot -> Leptos edits -> validation -> serialized
  changes -> acknowledgement/readback -> saved profile and installed state. Save profile is disk only.

## 5. Typical AI Task Patterns
- Refactor by semantic responsibility and retain crate boundaries.
- Test function-key coverage, firmware normalization, stale reads, partial failures and no mutation retries.
- Run native contract tests, build native/WASM, launch the real app and inspect browser/device state.
- Hardware verification retains current settings in memory and restores temporary test changes.
