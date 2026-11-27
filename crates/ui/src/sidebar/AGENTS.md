# AGENTS.md: Workspace sidebar

## 1. Identity & Context
- Role: Compose per-device profiles, local sizing and connection status.
- Scope: Inherits `../AGENTS.md` and root `ARCHITECTURE.md`. Device models own I/O.

## 2. Invariants & Constraints
- Width/collapse are localStorage preferences, outside both apply queues.
- Keep both profile panels mounted when hidden or collapsed.
- No refresh buttons or mouse guidance paragraph. Recovery is automatic.
- Pointer capture and keyboard resizing share 180-360px bounds; collapsed rail is 52px.
- Keep files below 200 lines and preserve hot reload.

## 3. Component Architecture
| File | Responsibility | Pattern |
| --- | --- | --- |
| `mod.rs` | Retained keyboard/mouse Profiles and sidebar shell | Composition |
| `connection.rs` | Device dropdown, connected/retrying status and collapse toggle | Device adapters |
| `preferences.rs` | Bounded width/collapse persistence | Local preference |
| `resize_handle.rs` | Pointer capture and keyboard resizing | Input controller |
| `shutdown.rs` | Bottom-pinned shutdown button, busy gating and accessible status/error | Lifecycle view |

## 4. Data Flow
- Input: Cached device states, display choice and resize/collapse input.
- Processing: Show selected device's Profiles; update display preferences only.
- Output: Visibility and width. Switching devices never applies a preset.
- Native monitoring retries disconnected devices every three seconds, independently
  of this UI. A healthy connection only receives presence checks.
- Shutdown is shared by both device views and remains an accessible power icon
  when collapsed. Lifecycle state pauses UI polling and makes profile/editor areas
  inert after a shutdown request. Display Service stopped after acknowledgement.

## 5. Typical AI Task Patterns
- Verify device isolation, collapse, drag bounds and keyboard resizing.
- Verify source edits through the running watcher without manual refresh.
