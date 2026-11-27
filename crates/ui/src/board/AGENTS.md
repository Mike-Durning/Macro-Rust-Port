# AGENTS.md: Physical board

## 1. Identity & Context
- Role: Present the 16 keys and nine encoder actions in the board's physical orientation.
- Scope: Display geometry, selection and a browser-local orientation preference.
- Inherits: Follows `crates/ui/src/AGENTS.md` and root `ARCHITECTURE.md`.

## 2. Invariants & Constraints
- Aim below 200 lines per file and preserve all 25 original slot identities.
- Orientation changes positions only; labels remain upright and firmware data is untouched.
- Do not queue board writes from selection or orientation changes.
- Use core KnobAction for all encoder slots, labels and symbols. Firmware order is
  press/counter-clockwise/clockwise. Left arrow selects CCW, right selects CW in
  every display orientation; never swap persisted assignments to fix a label.
- Missing/unavailable localStorage falls back to 0 degrees without blocking the editor.
- Only state/sync.rs may initiate automatic application; no USB calls in views.

## 3. Component Architecture
| File/Path | Responsibility | Key pattern |
| --- | --- | --- |
| `mod.rs` | Board view and compact orientation selector | Composition |
| `controls.rs` | Key and encoder selection using shared KnobAction identities | Stable firmware slots |
| `orientation.rs` | Rotation geometry, localStorage and native geometry tests | Pure position mapping |

## 4. Data Flow (Inbound/Outbound)
- Input: Model selection/bindings and remembered orientation.
- Processing: Map each key to a grid cell; place/reverse encoders along its rotated edge.
- Encoder directions remain core slots 17/18, 20/21 and 23/24 for CCW/CW, regardless
  of orientation. Titles, editor headings and arrow glyphs share core's identity.
- Output: Selection signal and display preference. Assignment changes flow through the editor.

## 5. Typical AI Task Patterns
- Verify all four orientations and persistence after browser reload.
- Verify keys and knob press/CW/CCW still edit their original slots.
- Keep board.css and this guide aligned when changing geometry.
