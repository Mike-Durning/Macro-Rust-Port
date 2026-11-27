# AGENTS.md: Naga X workspace

## 1. Identity & Context
- Role: Edit 18 Naga X controls, settings and named local mouse presets.
- Scope: Inherits `../AGENTS.md` and root `ARCHITECTURE.md`. No keyboard Model/Profile use.

## 2. Invariants & Constraints
- Preserve unknown native functions in their exact slots. Retain all keys/modifiers.
- Polling is 125/500/1000 Hz; each DPI axis is 100-18000.
- Linked Solid RGB/brightness reuse keyboard Color/Brightness components and styles.
  Color retains raw brightness; brightness retains chosen RGB. Unknown colors stay blank.
- No redundant mouse heading, status banner or lighting/default action footer.
- Immediate writes are serialized; retain newer edits during writes. Failure/reconnect
  clears pending changes before fresh read hydration. Never retry a failed mutation.
- Profiles use separate native disk storage. New/rename/delete are local only;
  select explicitly applies a complete preset once. Autosave uses acknowledged settings.
- Keep files below 200 lines and preserve watch reload.

## 3. Component Architecture
| File | Responsibility | Pattern |
| --- | --- | --- |
| `mod.rs` | Workspace/model/Profiles exports | Facade |
| `draft.rs` | Editable settings and typed changes | Local draft |
| `state.rs` | Read-generation hydration, control selection and edit entry | Reactive model |
| `sync.rs` | Serialized field writes, readback and profile autosave | Queue handoff |
| `profile_actions.rs` | Names, load/save/copy/rename/delete and remembered preset ID | Local metadata |
| `profile_application.rs` | Serialized explicit preset application and newer-edit retention | Transaction adapter |
| `profiles.rs` | Sidebar Profiles/New/status/name controls | Composition |
| `profile_item.rs` | Profile selection and inline rename/delete | Row component |
| `workspace.rs` | Header-free controls/settings/editor layout | Composition |
| `controls.rs` | Local photos, hotspots and stable physical controls | Hardware IDs |
| `settings.rs` | Polling and completed DPI entry | Completed edits |
| `lighting.rs` | Shared color/brightness adapters | Device adapter |
| `binding_editor.rs` | Typed keyboard/mouse/media/default assignment | Assignment editor |

## 4. Data Flow
- Input: Cached native status plus read_generation, or completed user edits.
- Processing: A successful full read hydrates draft/baseline and clears old pending
  writes. Routine same-generation status cannot replace them. Edits send one change
  against the verified baseline, then autosave exact acknowledged settings to its preset.
- Output: Mouse-only apply/profile endpoints. Successful responses feed the next edit.
- RGB is last-acknowledged session metadata; saved preset color is intent. Neither is
  claimed as hardware effect readback. Autosave retains saved RGB intent across a
  native restart even when actual color is unreadable. Loading/selecting the device never writes.
- Exact preset storage retains both DPI axes and raw zone levels even though field
  edits use linked values. LocalStorage only remembers the selected preset ID.
- Profile feedback appears in the sidebar's single accessible live region.

## 5. Typical AI Task Patterns
- Verify auto-save, copying, duplicate names, rename/delete and explicit selection.
- Check device isolation, newer edits during writes and no replay after recovery.
- Use watch reload plus real readback; restore temporary hardware test changes.
