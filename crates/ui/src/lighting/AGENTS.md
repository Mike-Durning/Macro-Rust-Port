# AGENTS.md: Lighting controls

## 1. Identity & Context
- Role: Share device-neutral lighting fields and compose the keyboard lighting row.
- Scope: Inherits `crates/ui/src/AGENTS.md` and root `ARCHITECTURE.md`.
  Browser form state and shared lighting values only; no direct USB access.

## 2. Invariants & Constraints
- Keep modules below 200 lines and preserve automatic watch coverage.
- Brightness accepts 0.00-100.00%. Zero is off; positive values use at least the
  lowest nonzero hardware step. Adapters retain each device's raw 0-255 level.
- Typing never sends partial values. Enter or blur commits a valid entry through
  the supplied callback; Escape cancels. Invalid/unchanged values never queue a mutation.
- Format the acknowledged/requested hardware level with two decimals. Do not
  imply the firmware supports finer than 1/255 brightness resolution.
- Keyboard explicit Off displays zero; a positive brightness selects Solid. Zero otherwise
  retains the chosen effect/color. Tide's color/brightness remain board controlled.
- Stack editable RGB and hex values with a separate copy button to the right of
  each. A square swatch sits to the left and spans the full stacked-value height.
  The swatch is a native color input opening the actual browser picker
  directly; do not add an intermediate dialog duplicating the inline values.
- Accept 3/6 hex digits with optional # and three RGB bytes, optionally in rgb().
  Reject incomplete/out-of-range values. Enter/blur calls the supplied device
  adapter while preserving brightness; Escape cancels. Unknown colors remain
  blank with a neutral swatch; never present a guessed color as hardware readback.
- Copy writes the acknowledged/requested canonical color in the chosen format
  only on click. Opening/cancelling the picker or copying never queues board writes.
- Keep selected-text copy inside the click and always start the Clipboard API
  synchronously too: embedded-browser paste can use a separate clipboard cache.
  Show success only after a copy operation succeeds; do not skip the API just
  because selected-text copy succeeded.
  Paste replaces the entire code even when it already has focus; commit remains
  Enter/blur. Verify actual Ctrl+V, not only the browser automation clipboard.

## 3. Component Architecture
| File | Responsibility | Pattern |
| --- | --- | --- |
| `mod.rs` | Export shared fields and adapt the keyboard's HSV model to the row | Composition |
| `brightness.rs` | Device-neutral level signal/callback, decimal entry and validation | Commit on Enter/blur |
| `color.rs` | Native swatch and stacked RGB/hex composition | Direct browser picker |
| `color_model.rs` | Optional color signal, edit permission and normalized callback boundary | Device-neutral adapter |
| `color_code.rs` | Completed code entry, validation, cancel and per-format clipboard copy | Commit on Enter/blur |
| `color_value.rs` | RGB/hex parsing, formatting and clipboard contracts | Pure conversion |
| `copy_color.rs` | Synchronous selected-text and Clipboard API writes with focus restoration | Explicit user click |
| `percentage.rs` | Decimal percentage/byte conversion and boundary contracts | Pure conversion |

## 4. Data Flow
- Input: ColorControl/BrightnessControl signals and callbacks from a device adapter.
- Processing: Shared fields validate/normalize completed edits, convert percentages
  and invoke callbacks only for changes. Parsing/copy never accesses a device model.
- Output: Keyboard adapter calls Model::edit (HSV/profile autosave); mouse adapter
  calls MouseModel::edit (RGB/level, independent queue). IDs remain unique while
  both editors are mounted. Copy and cancellation never invoke an edit callback.

## 5. Typical AI Task Patterns
- Verify low nonzero percentages, zero, invalid/incomplete input and Enter/blur.
- Check the row remains compact and a saved source edit hot reloads automatically.
- Verify equal columns, stacked RGB/hex paste/Enter, both copy buttons and unchanged
  brightness. The swatch must open the real browser picker in a single click.
- Check all labels share a baseline/font and all value areas share top/bottom
  alignment and font size; the swatch must be square and as tall as both code rows.
