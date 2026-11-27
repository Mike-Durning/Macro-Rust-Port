# AGENTS.md: Local mouse reference images

## 1. Identity & Context
- Role: User-supplied Naga X placeholder photos for the device editor.
- Scope: Inherits `../AGENTS.md` and root ARCHITECTURE.md. Static images only.

## 2. Invariants & Constraints
- Preserve supplied pixels; no remote requests, scripts or USB behavior.
- Keep asset paths covered by the development watcher and portable build.

## 3. Component Architecture
| File | Responsibility | Pattern |
| --- | --- | --- |
| `naga-x-top.png` | User photo of the six main controls | Static reference |
| `naga-x-side.png` | User photo of side buttons 1-12 | Static reference |

## 4. Data Flow
- Input: Original user attachments copied unchanged.
- Processing: CSS scales the image; UI overlays independently accessible controls.
- Output: Local image pixels in the mouse editor.

## 5. Typical AI Task Patterns
- Verify both photos render and their controls select the correct hardware IDs.
