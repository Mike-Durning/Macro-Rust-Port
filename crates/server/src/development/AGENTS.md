# AGENTS.md: Development integration

## 1. Identity & Context
- Role: Adapt cargo-leptos watch to the existing client-rendered UI.
- Scope: Inherits `../AGENTS.md` and root ARCHITECTURE.md. Development shell,
  asset revisions and reload-only CSP; no profile, USB or macro mutations.

## 2. Invariants & Constraints
- Compile only with the `development` feature and activate only under LEPTOS_WATCH.
- Serve the generated site separately from persistent `app/data`.
- All routes inherit the API host/origin policy; reload connects only to loopback 3402.
- CSS-only changes preserve the page and its state. Code/backend changes reload
  only after successful builds. Never replay hardware writes on reload.
- Remain CSR. Leptos SSR template patching is not supported by this render path.
- Keep files below 200 lines and update ownership/data flow documentation.

## 3. Component Architecture
| Path | Responsibility | Pattern |
| --- | --- | --- |
| `mod.rs` | Development activation, shell injection, site root and CSP | Feature gate |
| `revisions.rs` | Separate CSS changes from WASM/JS/server changes | Content fingerprint |
| `watcher.rs` | Verify recorded watcher path/start time and stop its held process handle | Scoped process ownership |
| `public/development.js` | Watch socket, stylesheet swap, successful-build reload | Browser adapter |

## 4. Data Flow
- Input: LEPTOS_WATCH/site environment and generated site files.
- Processing: cargo-leptos builds/copies -> WebSocket notification -> revision check.
- Output: CSS link swap when only styles changed; browser reload for other changes.
- UI startup reads real state without mutation. Persistent profiles stay in app/data.
- Explicit sidebar shutdown derives this workspace from the known native executable
  path, reads target/development-watch.json, and verifies cargo-leptos executable
  and .NET UTC creation ticks before terminating that process. The held handle
  prevents PID reuse races. No shell command or caller-provided path/PID is accepted.
  The browser adapter stops socket reconnects after the shutdown acknowledgement.

## 5. Typical AI Task Patterns
- Verify CSS preserves selected controls and does not restart the backend.
- Verify Rust changes rebuild the relevant crate and appear without manual refresh.
- Test revision classification; keep the portable release free of reload integration.

