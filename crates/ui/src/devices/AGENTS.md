# AGENTS.md: Device workspace selection

## 1. Identity & Context
- Role: Keep keyboard and Naga X workspaces independent.
- Scope: Inherits `../AGENTS.md` and root `ARCHITECTURE.md`. Local selection/status only.

## 2. Invariants & Constraints
- Selection is a localStorage display preference, never a USB mutation.
- Hide inactive editors and Profiles while retaining their state.
- Detection alone cannot enable editing; require a fully verified snapshot.
- Polls cannot overwrite newer apply responses. Recovery never replays an edit.
- Keep files below 200 lines and preserve UI-only watch coverage.

## 3. Component Architecture
| File | Responsibility | Pattern |
| --- | --- | --- |
| `mod.rs` | Mouse workspace/model/Profiles exports | Facade |
| `selection.rs` | Persisted choice, cached mouse polling and operation epochs | Reactive boundary |
| `naga/` | Independent controls, settings, presets and serialized writes | Mouse domain |

## 4. Data Flow
- Input: Device choice or cached `/api/devices/naga-x` status every three seconds.
- Processing: Fence stale polls during apply; publish successful native read_generation.
- Output: Workspace visibility and typed mouse status. No keyboard Model edits.
- Native monitoring opens/reads disconnected devices automatically and stops full
  reads once connected. Changing the dropdown does not start a connection/write.

## 5. Typical AI Task Patterns
- Verify both device choices and retained keyboard drafts.
- Verify automatic recovery without preset application, including after a write fails.
