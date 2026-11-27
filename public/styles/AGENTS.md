# AGENTS.md: Dark appearance

## 1. Identity & Context
- Role: Keep the UI dark, readable and responsive.
- Scope: base is tokens/compact layout/controls, board is rotated physical layout, lighting is board-wide settings, editor is bindings, profiles is sidebar, responsive is media rules.
- Inherits: Follows the architecture and constraints in `public/AGENTS.md` and the root `ARCHITECTURE.md`.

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
- Style work prioritizes the hot reload loop inherited from `public/AGENTS.md`.
  Keep new/moved stylesheets watched and linked from the local entry page. Edit
  these sources and let the watcher update served copies; CSS-only edits must not
  require native/WASM compilation or a full page reload.

## 3. Component Architecture
| File/Path | Responsibility | Key pattern |
| --- | --- | --- |
| `base.css` | Tokens, controls and header-free flex workspace | Shared layout |
| `sidebar.css` | Device dropdown/status, collapsed rail, drag edge and pinned shutdown footer | Local display layout |
| `devices.css` | Header-free mouse photos/hotspots, 18 controls, immediate settings and assignment editor | Independent device workspace |
| `board.css` | Stable-slot key positions and knob edge for four orientations | CSS grid |
| `lighting.css` | One compact row of effect, color, speed and decimal percentage entry | Aligned control grid |
| `color-picker.css` | Shared native swatch, unknown-color state, RGB/hex fields and copy buttons | Compact color entry |
| `editor.css` | editor | Single responsibility |
| `profiles.css` | Shared keyboard/mouse Profiles, matching New/status, full-width details and row actions | Local styling |
| `responsive.css` | Container-responsive editor and mobile top sidebar; retain equal-width New/status | Container/media queries |

## 4. Data Flow (Inbound/Outbound)
- Input: inherited domain contracts, validated user draft/profile data or actual HID replies.
- Processing: data-orientation moves keys/knobs without rotating readable labels; responsive rules preserve these positions. Each stylesheet owns one visual domain.
- Sidebar width comes from a bounded local CSS custom property; collapsed width is
  52px. Hide the profiles wrapper without unmounting it. Below 640px use a full-width
  top panel, keep collapse/connection status and hide the horizontal resize separator.
  The editor switches columns at 700px of main-container space, so sidebar resizing
  cannot force a desktop editor wider than the remaining workspace.
- The shutdown footer stays below the scrolling Profiles area and uses margin-top
  auto to remain at the bottom when collapsed. Preserve its power icon, accessible
  name and keyboard focus; hide only the visual label/details in the compact rail.
- Keep lighting in four equal columns at the normal workspace width, with aligned control
  heights and a percent suffix inside the number field. Below 440px it wraps to
  two columns. Invalid numeric entries remain visibly marked without moving the row.
- Each lighting field uses an 18px label row, 7px gap and 38px value area with
  consistent label/value typography. Make the range block-level to remove inline
  baseline spacing. The native swatch is a 38px square left of both code rows;
  RGB/hex use equal stacked rows with right-hand copy icons. Retain selectable
  text and direct native picker access without an intermediate color dialog.
- Output: typed state/results to the next boundary. Valid edits apply immediately through one serialized request.
- End-to-end: USB read -> Snapshot -> Leptos edits -> validation -> serialized
  changes -> acknowledgement/readback -> saved profile and installed state. Save profile is disk only.

## 5. Typical AI Task Patterns
- Refactor by semantic responsibility and retain crate boundaries.
- Verify a saved CSS edit appears automatically in the open browser while selected
  controls and editor state remain intact. Use root `start.ps1`/`dev.ps1` watch mode.
- Test function-key coverage, firmware normalization, stale reads, partial failures and no mutation retries.
- Run native contract tests, build native/WASM, launch the real app and inspect browser/device state.
- Hardware verification retains current settings in memory and restores temporary test changes.
