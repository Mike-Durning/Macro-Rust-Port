# AGENTS.md: Development launch tools

## 1. Identity & Context
- Role: Start, reuse and stop this project's development watcher and portable app.
- Scope: Inherits root AGENTS.md and ARCHITECTURE.md. PowerShell process ownership
  and launch environment only; never writes profiles or USB configuration.

## 2. Invariants & Constraints
- Default start is development; `start.ps1 -Release` selects the portable app.
- Track watcher PID plus start time and executable path; never stop unrelated processes.
- Bind only loopback. Keep generated site under target, persistent data under app/data.
- Background processes use WindowStyle Hidden. Restore parent environment after launch.
- Source changes must not start duplicate watchers or rebuild the backend for CSS/UI edits.
- Target files stay below 200 lines.

## 3. Component Architecture
| File | Responsibility | Pattern |
| --- | --- | --- |
| `processes.ps1` | Verify service ownership, identify watcher, scoped shutdown | Ownership record |
| `launch.ps1` | Development/release launch and readiness checks | Lifecycle adapter |
| `launcher.rs`, `desktop-launch.ps1` | Windowless double-click release entry, serialized starts and visible errors | Native launcher adapter |
| `../start.ps1` | Default mode selection and browser opening | Entrypoint |
| `../dev.ps1` | Watcher/compiler log streaming | Terminal adapter |

## 4. Data Flow
- Input: requested mode, root path, verified process record.
- Processing: resolve owned processes -> launch/reuse -> wait for HTTP/reload readiness.
- Output: local URL and an owned watcher record under target.
- Root `Macro-Rust.exe` invokes desktop-launch.ps1 -> start.ps1 -Release -> owned
  service/readiness -> default browser. Keep the launcher beside start.ps1 and tools/.
- Native sidebar shutdown also consumes development-watch.json: keep Id and
  StartTicks (.NET UTC ticks) stable. It independently verifies executable/start
  time, stops only the recorded watcher, and gracefully drains the native service.

## 5. Typical AI Task Patterns
- Check start is idempotent, mode switches stop the old owned process and stop prevents respawn.
- First build warms caches; subsequent source edits use cargo-leptos incremental paths.

