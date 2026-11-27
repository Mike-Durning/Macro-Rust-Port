# AGENTS.md: Local profile storage

## 1. Identity & Context
- Role: Persist separate keyboard/mouse presets and keyboard installed state.
- Scope: Inherits `../AGENTS.md` and root `ARCHITECTURE.md`. Filesystem only; no USB/runtime.

## 2. Invariants & Constraints
- Trim names and enforce case-insensitive uniqueness within each device's preset list.
- UUID IDs only; reject arbitrary paths. Validate schema before atomic writes.
- Keyboard service lock and mouse registry lock serialize their separate stores.
- Keep app/data/active.json independent of editable presets. Deletion never changes hardware.
- No per-edit backups. Keep files below 200 lines.

## 3. Component Architecture
| File | Responsibility | Pattern |
| --- | --- | --- |
| `mod.rs` | Keyboard profiles, installed state and shared atomic JSON | Persistence |
| `name_migration.rs` | Idempotent legacy keyboard name repair | Metadata migration |
| `tests.rs` | Keyboard disk and name contracts | Disk integration |
| `mouse.rs` | Naga X full preset validation, list/save/rename/delete | Separate store |
| `mouse_tests.rs` | Reopen, collisions, exact settings and keyboard isolation | Disk integration |

## 4. Data Flow
- Input: Validated keyboard Profile or independent MouseProfile.
- Processing: Schema/UUID/name checks -> atomic JSON write under the owning lock.
- Output: Saved presets. Keyboard files use app/data/profiles; mouse files use
  app/data/naga-x/profiles. Mouse presets retain both DPI axes and raw zone levels.
- Keyboard startup repairs legacy names before installed-state loading. Mouse profile
  creation/rename/delete never opens hardware, selects a preset or touches active.json.

## 5. Typical AI Task Patterns
- Verify save/update/reopen, duplicate create/rename rejection and path safety.
- Verify metadata operations preserve preset contents and the other device's data.
