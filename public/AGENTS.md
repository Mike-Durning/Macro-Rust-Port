# AGENTS.md: Static assets

## 1. Identity & Context
- Role: Serve local CSS and WASM bootstrap.
- Scope: WASM loading, styling and a development-only reload adapter; no external resources.
- Inherits: Follows the architecture and constraints in `AGENTS.md` and the root `ARCHITECTURE.md`.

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
- Hot reload is the default asset development workflow. Keep new/moved styles and
  bootstrap assets watched; edit sources here and let the watcher update generated
  copies under `target/development-site`. Follow root `ARCHITECTURE.md` development flow.

## 3. Component Architecture
| File/Path | Responsibility | Key pattern |
| --- | --- | --- |
| `bootstrap.js` | Load the release WASM filename or development override | Mode-specific bootstrap |
| `development.js` | Loopback watch socket, CSS swaps and successful-build refresh | Development-only adapter |
| `shell.html` | HTML shell; packaged as index.html for portable builds | Shared entry document |
| `styles/` | Inherited domain; see its AGENTS.md | Module boundary |
| `images/` | Unchanged user-supplied mouse reference photos; see its AGENTS.md | Local assets |

## 4. Data Flow (Inbound/Outbound)
- Input: inherited domain contracts, validated user draft/profile data or actual HID replies.
- Processing: Load the WASM module. In watch mode only, compare local asset revisions
  after build notifications and socket reconnects; CSS swaps retain state, other changes refresh the page.
- The development script is injected by the feature-gated server and excluded from
  portable packaging. Never call hardware/profile mutation endpoints from reloading.
- Acknowledged UI shutdown emits macro-rust-shutdown; the development adapter closes
  its socket and stops reconnecting/reloading. It never initiates native shutdown.
- Output: typed state/results to the next boundary. Valid edits apply immediately through one serialized request.
- End-to-end: USB read -> Snapshot -> Leptos edits -> validation -> serialized
  changes -> acknowledgement/readback -> saved profile and installed state. Save profile is disk only.

## 5. Typical AI Task Patterns
- Refactor by semantic responsibility and retain crate boundaries.
- Verify saved asset edits update the open browser automatically in watch mode;
  CSS-only edits preserve editor state and leave the native service running.
- Test function-key coverage, firmware normalization, stale reads, partial failures and no mutation retries.
- Run native contract tests, build native/WASM, launch the real app and inspect browser/device state.
- Hardware verification retains current settings in memory and restores temporary test changes.
