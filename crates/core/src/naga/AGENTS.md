# AGENTS.md: Naga X contracts

## 1. Identity & Context
- Role: Pure exact-model settings, local preset and protocol contracts.
- Scope: Inherits `../AGENTS.md` and root `ARCHITECTURE.md`. No OS/browser I/O.

## 2. Invariants & Constraints
- Exact Naga X 1532:0096 only. Do not reuse keyboard packets or Profile.
- Typed allowlisted requests; validate checksum/status/size/transaction/button identity.
- Normal mappings use profile/layer 00/00 even though replies report 01.
- Preserve unknown bindings only in their existing slots. Never apply on load.
- Exact RGB and both zone levels are separate from unreadable effect state.
- Keep files below 200 lines and update ownership when modules change.

## 3. Component Architecture
| File | Responsibility | Pattern |
| --- | --- | --- |
| `mod.rs` | Exports | Facade |
| `protocol.rs` | Typed 90-byte requests and strict replies | Framing |
| `controls.rs` | Confirmed 18 IDs and factory functions | Stable identity |
| `bindings.rs` | Typed keyboard/mouse/media/unknown functions | Lossless encoding |
| `model.rs` | Snapshot, one field change and limits | Shared contracts |
| `profiles.rs` | Independent full presets, validation and exact targets | Local preset contract |
| `commands.rs` | Allowlisted remaps/polling/DPI, including separate axes | Typed requests |
| `lighting.rs` | Wheel/side selectors, static RGB and brightness echoes | Two-zone lighting |

## 4. Data Flow
- Input: Typed settings/presets or exact hardware replies.
- Processing: Validate -> encode/decode; profile target retains actual firmware/serial.
- Output: Native requests and shared UI values, never keyboard profiles/snapshots.
- Presets retain both DPI axes, both raw brightness levels and optional saved RGB.
  Saved RGB describes intent; last_lighting_color is acknowledged session metadata.

## 5. Typical AI Task Patterns
- Test every key/modifier and control, endpoints, exact selectors and stale state.
- Reject changed unknown bytes before writing any part of a full preset.
