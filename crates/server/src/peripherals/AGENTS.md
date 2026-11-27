# AGENTS.md: Peripheral connections

## 1. Identity & Context
- Role: Own the exact Naga X session, transactions and independent local presets.
- Scope: Inherits `../AGENTS.md` and root `ARCHITECTURE.md`. No keyboard/runtime changes.

## 2. Invariants & Constraints
- Match only 1532:0096, physical MI_03, consumer usage 0C/1. Own the Windows HID handle.
- Never read input events or install drivers. Only typed, validated feature reports.
- Check expected state before writing; send each mutation once and fully verify readback.
- A native three-second monitor retries opens/reads only while disconnected or invalidated.
  Healthy handles get presence checks; cached GET status never starts another attempt.
- Connection/recovery never applies presets, defaults or failed edits.
- Blocking I/O runs on the blocking pool under the separate registry lock.
- Keep files below 200 lines and preserve watch coverage.

## 3. Component Architecture
| File | Responsibility | Pattern |
| --- | --- | --- |
| `mod.rs` | Session lifetime, health checks, automatic reconnect and cached status | Registry |
| `discovery.rs` | Exact interface filtering | Allowlist |
| `naga_x.rs` | Validated handle and typed request delegation | Owned session |
| `transport.rs` | Single-send request and bounded response reads | No retransmission |
| `snapshot.rs` | Firmware/serial/layout/settings and normalized 18 controls | Full read |
| `settings.rs` | Field application, read recovery and generation increments | Failure boundary |
| `transaction.rs` | Field preflight, write plan and complete readback | Transaction |
| `profiles.rs` | Name preflight and registry-level preset application | Orchestration |
| `profile_transaction.rs` | Whole-preset preflight, changed writes and readback | Transaction |
| `transaction_tests.rs` | Field changes, limits, stale state and failures | Fake hardware |
| `profile_transaction_tests.rs` | Complete presets, unknown preservation and partial failures | Fake hardware |
| `lighting_tests.rs`, `test_device.rs` | Shared simulated device and two-zone failures | Test adapter |
| `inspect.rs`, `hardware_tests.rs` | Explicit diagnostics and exact test restoration | Hardware evidence |
| `ARCHITECTURE.md` | Protocol, ownership and physical evidence | Domain contract |

## 4. Data Flow
- Input: Three-second native tick, typed field change or explicit preset selection.
- Processing: Exact discovery -> open -> full read -> increment read_generation.
  Successful full reads clear write blocking. A healthy monitor never rereads settings.
- Output: Cached PeripheralStatus or acknowledged snapshot. UI generation hydration
  clears pending writes; failed USB mutations are never replayed.
- Mouse presets live under app/data/naga-x/profiles, outside keyboard installed state.
  Creation/rename/deletion touch disk only. Name checks precede preset USB application.
- Both lighting zones must acknowledge and read back their levels. Last RGB is session
  metadata, cleared on session loss/failure, never fabricated effect readback.

## 5. Typical AI Task Patterns
- Verify exact discovery, independent profiles and no changes to keyboard data.
- Test stale/unknown presets, DPI axes, zone levels and no retry/rollback after failure.
- Verify recovery reads and restore temporary hardware test changes.
