# AGENTS.md: Native profile transfer

## 1. Identity & Context
- Role: Import/export portable profile JSON through Windows file dialogs.
- Scope: Inherits `crates/server/src/AGENTS.md` and root `ARCHITECTURE.md`.
  User-selected files only; no USB, macro registration or preset persistence.

## 2. Invariants & Constraints
- Paths come only from a native picker, never from an HTTP path parameter.
- Start pickers on the user's Windows Desktop known folder, including redirection.
- One picker at a time, on a fresh STA thread. Cancellation is a successful no-op.
- Run outside the async runtime and never hold the device service lock while waiting.
- Validate profiles and bound actual reads to 1 MB; accept JSON files only.
- Export atomically; use the native overwrite prompt. Do not retry file writes.
- Import returns a validated profile; only the UI sync workflow may apply it.
- Keep files below 200 lines, grouped by intent.

## 3. Component Architecture
| File | Responsibility | Pattern |
| --- | --- | --- |
| `mod.rs` | Safe suggested filenames, bounded JSON reads and atomic export | Transfer boundary |
| `dialogs.rs` | Desktop location, COM lifetime and Save/Open pickers | STA adapter |
| `tests.rs` | Portable round trips, invalid/oversized input and filename safety | File contracts |

## 4. Data Flow
- Input: Export draft or explicit Import action from the guarded loopback API.
- Processing: Native file choice -> validated JSON read/write on a blocking task.
- Output: Confirmed export path, imported Profile, cancellation or actionable error.
  Export never changes app/data or hardware. Import does not mutate either here.

## 5. Typical AI Task Patterns
- Verify actual Desktop output and native picker cancellation in the running app.
- Round-trip unknown entries, function keys, lighting and host macros unchanged.
