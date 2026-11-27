# Naga X architecture

This domain supports Razer Naga X 1532:0096, firmware 1.0, physical HID MI_03,
consumer usage 0C/1 through the existing Windows HID driver. No driver replacement,
raw input capture, firmware writes, hardware macro tables or profile switching.

## Ownership

| Domain | Responsibility |
| --- | --- |
| `crates/core/src/naga/controls.rs` | Stable physical IDs and captured factory functions |
| `crates/core/src/naga/bindings.rs` | Typed shortcuts, eight modifiers, native mouse/media and unknown preservation |
| `crates/core/src/naga/model.rs` | Snapshot, one typed change, limits and brightness conversion |
| `crates/core/src/naga/protocol.rs` | Typed framing and strict response matching |
| `crates/core/src/naga/commands.rs` | Only supported setting/remap constructors |
| `crates/core/src/naga/lighting.rs` | Typed wheel/side selectors, static RGB and strict brightness echoes |
| `discovery.rs`, `naga_x.rs` | Exact physical interface and owned handle |
| `transport.rs` | One feature request, bounded response polling, no retransmission |
| `snapshot.rs` | Identity/layout validation and normalized full snapshot |
| `transaction.rs` | Expected-state check, changed writes and full readback |
| `settings.rs`, `mod.rs` | Independent registry lock, cached status and automatic read recovery |
| `profiles.rs`, `profile_transaction.rs` | Preset name preflight, complete target application and full readback |
| `crates/core/src/naga/profiles.rs` | Independent typed full presets and unknown preservation |
| `crates/server/src/storage/mouse.rs` | Atomic Naga X preset files under their own directory |
| `api/peripherals.rs` | Blocking tasks and same-origin typed JSON boundary |
| `crates/ui/src/devices/naga/` | Independent draft/queue, reference photos and completed form edits |

## Flow

1. The dropdown changes localStorage display state only. Native connections.rs
   monitors both devices every three seconds even with the browser closed. Disconnected
   or invalidated sessions open/read automatically; healthy sessions only check presence.
   Cached GET status never reconnects, reads configuration or applies anything.
2. Snapshot validates firmware 1.0, actual serial, the exact set of 18 button IDs,
   polling/DPI/both lighting brightness values and all native function bytes. DPI is checked again to
   reject a mixed read if the physical cycle button changes it mid-read.
3. UI initializes from the verified snapshot. Photo hotspots/list controls select
   a physical ID without changing settings. Completed assignments/numbers queue
   mouse-only changes; incomplete keyboard assignments remain editable without USB.
4. The native registry validates the change before I/O, serializes it under its
   own mutex on Tokio's blocking pool and compares a fresh snapshot with expected.
   Only the requested setting/control changes. Unknown functions stay in place.
5. Each mutation is sent once, with matching status/checksum acknowledgement.
   Full readback must match the target, including every unrelated control.
6. UI retains newer edits while a request runs and hands them off serially using
   the latest verified baseline. Presence polls cannot replace that baseline.
   Any transaction failure blocks writes until automatic full-read recovery. A new
   read_generation clears pending UI writes; none is retried or restored.
7. Mouse state never enters keyboard Profile, installed state or macro registrations.
   Separate mouse presets live in app/data/naga-x/profiles. Create/rename/delete are
   disk only; field autosave follows acknowledgement. Explicit preset selection
   validates the whole target, preflights once, writes differences without retry and
   fully verifies readback. Preserve both DPI axes and both zone levels.
8. Preset color is saved intent, not hardware effect readback. Remembered selection
   restores matching button/numeric settings only. No reload/reconnect applies presets.

## Physical controls

| UI control | Wire ID |
| --- | --- |
| Side buttons 1-12 | 40-4B in printed-number order |
| Left / right / wheel press | 01 / 02 / 03 |
| Wheel up / down | 09 / 0A |
| Cycle below the wheel | 60 |

IDs are hexadecimal. Firmware enumerates side keys in column order; UI order
uses their printed numbers, never enumeration order. Native cycle is 06 01 06.
Keyboard is 02 02 modifiers usage 00 00 00. Mouse is 01 01 action 00 00 00 00.
Consumer/media is 0A 02 usageHi usageLo 00 00 00. Unknown seven-byte functions
are retained exactly and may only be preserved in their existing slot.

## Wire contract

Windows adds a zero report ID to the 90-byte feature packet. Header fields are
status, transaction 1F, zero remaining packets/protocol, payload size, class and
command; arguments occupy bytes 8-87; byte 88 XORs bytes 2-87; byte 89 is zero.
Only success status 02 is acknowledged. Pending/busy responses are polled without
resending. Invalid checksums/classes/transactions cannot confirm a mutation.

| Purpose | Class / command | Arguments |
| --- | --- | --- |
| Firmware / serial / polling read | 00 / 81, 82, 85 | Sizes 2, 22, 1 |
| Polling write | 00 / 05 | 08=125, 02=500, 01=1000 Hz |
| Current linked DPI read/write | 04 / 85, 05 | 00, X big endian, Y big endian, 00 00 |
| Button IDs | 02 / 84 | Count plus physical IDs |
| Binding read/write | 02 / 8C, 0C | Profile 00, ID, layer 00, seven function bytes |
| Brightness read/write | 0F / 84, 04 | Store 01, LED zone 01, level |
| Second-zone brightness read/write | 0F / 84, 04 | Store 01, LED zone 11, level |
| Static RGB effect, wheel | 0F / 02 | 01 01 01 00 00 01 R G B |
| Static RGB effect, side buttons | 0F / 02 | 01 11 01 00 00 01 R G B |

Binding replies contain 01 in byte 2; it is not copied into writes. The supported
normal request uses layer 00 and profile 00. Do not import another mouse's bank
sequence or invent a persistent profile switch. LED zero rejected brightness on
this mouse. OpenRazer exposes separate scroll (01) and left-side (11) effect and
brightness selectors for Naga X. Both brightness reads returned independent,
matching storage/selector echoes on this firmware. MouseSnapshot retains raw
levels in brightness (01) and side_brightness (11); compare both in stale-state
checks and readback. Lighting changes optionally send the chosen exact RGB bytes
to both effect selectors, then the final level to both brightness selectors.
Without a chosen color, only brightness changes and existing effects are preserved.
There are no animation/Off
intermediary frames. Any partial failure blocks the queue without retransmission.

## Limits and defaults

Wired polling accepts only 125/500/1000 Hz. DPI accepts 100-18000 and updates both
axes only on an explicit DPI change. Other edits preserve asymmetric current DPI.
The UI shares the keyboard's decimal percentage field and 0-255 conversion. It
shows the actual raw level with two decimals; positive values use at least level 1.
Legacy Brightness percent requests retain floor(percent*255/100), while new typed
Lighting requests carry an exact level and optional RGB. The default 10% remains
level 25 (displayed 9.80%). Defaults only change settings, never bindings; they
are 1000 Hz, 1000 DPI and green at that level on both zones. Color edits retain
the raw level; brightness retains the chosen RGB, including across zero.
Completed color/brightness field edits apply automatically. The redundant Apply
lighting/default action footer is removed. Loading and recovery reads never write.

PeripheralStatus.last_lighting_color records RGB only after a complete successful
transaction. It is separate from MouseSnapshot because color/effect cannot be read
reliably. It survives UI reload and explicit reads in the same native session, but
is cleared on new sessions, disconnect and failures. Saved profiles may retain RGB
intent separately; that does not turn stored intent into actual effect readback.
An unknown color remains blank in the UI; brightness alone does not replace it.

## Evidence and verification

Primary protocol references: [OpenRazer](https://github.com/openrazer/openrazer/blob/master/driver/razermouse_driver.c),
[OpenRazer framing/settings](https://github.com/openrazer/openrazer/blob/master/driver/razerchromacommon.c),
[Windows remapping reference](https://github.com/GavinViney/openrazer-win/blob/master/src/openrazer_win/mouse.py),
[native function reference](https://github.com/Zer0codestuff/OpenNaga/blob/main/Sources/NagaController/Hardware/OnboardProfilePlan.swift).
Model-specific facts were verified against this actual Naga X rather than inferred
from declared compatibility. Real hardware verification remapped/read/restored all
18 controls, every polling choice, DPI 100/18000/1000, brightness 0/100/10, all-modifier
F24, modifier-only and media. Every original binding and numeric setting was then
compared with the retained in-memory snapshot. Static green is the requested LED mode.

The earlier single-zone verification established brightness readback, not the
visible effect. The user observed a green wheel while the side buttons continued
cycling, and the brightness control appeared to affect only the side buttons.
This exposed the missing side effect and the limit of inferring physical LED
behavior from a successful report. The two-zone fix requires both effect writes
and both brightness readbacks; visible static color still needs a physical check.
There is no validated effect-read command, so snapshots do not claim an effect.
Hardware tests change brightness directly to preserve unreadable original effects.

On 2026-10-17 the corrected UI transaction was acknowledged with both brightness
selectors at 25 (10%). The user confirmed both wheel and side buttons were steady
green. A linked 0% UI edit read back 0 from both selectors; the user confirmed both
physical zones were off. The UI then restored 10% on both zones. This physical
check establishes the linked control's behavior without assuming selector names
alone describe which brightness circuit is affected.

The shared color editor subsequently sent shorthand #00f as exact RGB 0,0,255,
then changed brightness to raw level 26 without losing blue. Both levels read back
26 and the user confirmed both physical zones were steady blue. RGB text restored
white and decimal 1.18% restored the original raw level 3 on both zones. Browser
checks covered invalid input, cancel, both copy/Ctrl+V paths, native picker opening
and switching between editors with unique IDs and matching four-column controls.

Run native contract tests normally. The ignored hardware test requires explicit
hardware verification and a stopped app/configuration activity; it retains the
original snapshot in memory, restores temporary changes and asserts exact readback.
The UI uses unchanged copies of both user photos under public/images; builds and
watching include those assets. Verify source edits through real automatic reload.
