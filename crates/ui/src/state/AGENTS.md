# AGENTS.md: Reactive keyboard state

## 1. Identity & Context
- Role: Keep editable, verified and saved keyboard state consistent.
- Scope: Inherits `../AGENTS.md` and root `ARCHITECTURE.md`. Mouse state is independent.

## 2. Invariants & Constraints
- Only supported firmware 101/one-layer board contracts may be edited.
- Validate names/profiles before applying. Preserve unknown entries and never retry writes.
- Keep an independent verified baseline; ordinary presence polling cannot replace it.
- A successful native reconnection read clears old pending edits and failure blocking.
  Never flush a disconnected/failed draft just because a device reappeared.
- Reload initialization is read-only. Keep files below 200 lines and preserve watch coverage.

## 3. Component Architecture
| File | Responsibility | Pattern |
| --- | --- | --- |
| `mod.rs` | Reactive signals, edit entry and serialized metadata tasks | Model facade |
| `apply_queue.rs` | Edit revisions, completion, discard and failure blocking | Pure state |
| `sync.rs` | Complete validation and immediate acknowledged application | One request |
| `device.rs` | Initial hydration and generation-aware connection polling | Snapshot ownership |
| `profiles.rs` | Save/select/copy, rename/delete and shared name rules | Local presets |
| `network.rs` | Same-origin typed JSON and custom write header | Transport |

## 4. Data Flow
- Input: Valid drafts or cached AppState every three seconds.
- Processing: Edits increment revisions. During a write retain newer edits and send
  them after acknowledgement; reject older polling epochs.
- Successful full reads change read_generation. Hydrate matching installed definitions
  (retaining host macros), replace the baseline and discard pending old writes.
- Output: One apply request or local metadata request. Initial/reconnect hydration
  never applies. Native connections.rs owns read-only reconnection with browser closed.
- Name collisions stay editable. Rename/delete do not select/apply; deleting a preset
  preserves the separate installed state and running macros.

## 5. Typical AI Task Patterns
- Test immediate handoff, newer edits, failure blocking and discarded reconnect queues.
- Verify source changes through watch mode and keep keyboard/mouse state independent.
