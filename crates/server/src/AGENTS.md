# AGENTS.md: Service orchestration

## 1. Identity & Context
- Role: Coordinate device state, profiles and macro registrations.
- Scope: main starts the service; service serializes application; storage owns atomic local files.
- Inherits: Follows the architecture and constraints in `crates/server/AGENTS.md` and the root `ARCHITECTURE.md`.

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
| `api/` | Inherited domain; see its AGENTS.md | Module boundary |
| `device/` | Inherited domain; see its AGENTS.md | Module boundary |
| `peripherals/` | Independent Naga X session, snapshots and acknowledged edits; see its AGENTS.md | Separate device boundary |
| `development/` | Feature-gated local shell and asset revisions; see its AGENTS.md | Development boundary |
| `main.rs` | Native service startup | Composition |
| `connections.rs` | Independent three-second device monitors, including with browser closed | Read-only recovery |
| `shutdown.rs` | Latched API request plus Ctrl+C/Ctrl+Break graceful shutdown | Service lifecycle |
| `runtime/` | Inherited domain; see its AGENTS.md | Module boundary |
| `service.rs` | Board session/application plus local profile rename/delete routing | Serialized ownership |
| `storage/` | Atomic profiles/installed state, unique-name checks and legacy repair; see its AGENTS.md | Local persistence |
| `profile_transfer/` | Native file choice and bounded portable JSON; see its AGENTS.md | File transfer boundary |
| `service_tests.rs` | Application preflight and metadata-only profile rename/delete | Service boundary check |

## 4. Data Flow (Inbound/Outbound)
- Input: inherited domain contracts, validated user draft/profile data or actual HID replies.
- Processing: main starts the service; service serializes application; storage owns atomic local files.
- The peripheral API has a separate registry/lock for exact Naga X discovery,
  snapshots and typed configuration transactions. It never touches keyboard
  profiles/macros/settings. Presence alone never enables edits; a full read is required.
  The native monitor retries connection/read every three seconds only while disconnected
  or invalidated. Healthy handles get presence checks; GET endpoints return cached state.
  Successful reads increment read_generation so UI recovery clears old pending writes.
- Storage repairs legacy duplicate names before startup reads installed state.
  Shared core rules reject conflicting names before USB/runtime changes and saves;
  duplicate-name rejection retains the current board session and snapshot.
- Rename updates only saved/installed names under the service lock; preserve the
  installed bindings/snapshot even if the saved preset contains offline edits.
  Local rename/delete never opens a device or reconfigures macro registrations.
  Delete permits the applied/last saved preset and retains the independent
  installed copy, snapshot and running macros; reads/startup never recreate it.
- Import/export file tasks run without the service lock. Native pickers start on
  Desktop and return selected paths internally; endpoints accept no file paths.
  Export does not mutate app/data; import only returns validated data to UI sync.
- Lighting-only edits use metadata/lighting reads and one final lighting write. Other
  control changes use complete readback. Unchanged macro bindings keep their registrations.
- Failed writes invalidate cached settings and stop keyboard macros. Automatic reads
  recover connection only; no failed mutation or saved preset is replayed. Mouse
  preset storage and full-profile transactions remain under the separate registry lock.
- Watch mode reads generated assets from `LEPTOS_SITE_ROOT`, retaining `MACROPAD_ROOT`
  for profiles and installed state. The development module adds local reload infrastructure only.
- Guarded shutdown stops the verified development watcher, signals Axum and drains
  in-flight requests. main then cancels macro execution and exits, releasing local
  ports and device handles. OS build-restart signals do not stop the watcher.
- Output: typed state/results to the next boundary. Valid edits apply immediately through one serialized request.
- End-to-end: USB read -> Snapshot -> Leptos edits -> validation -> serialized
  changes -> acknowledgement/readback -> saved profile and installed state. Save profile is disk only.

## 5. Typical AI Task Patterns
- Refactor by semantic responsibility and retain crate boundaries.
- Test function-key coverage, firmware normalization, stale reads, partial failures and no mutation retries.
- Run native contract tests, build native/WASM, launch the real app and inspect browser/device state.
- Hardware verification retains current settings in memory and restores temporary test changes.
