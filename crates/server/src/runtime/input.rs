use windows_sys::Win32::UI::Input::KeyboardAndMouse::*;

fn event(vk: u16, scan: u16, flags: u32) -> INPUT {
    let flags = if [
        VK_RCONTROL,
        VK_RMENU,
        VK_LWIN,
        VK_RWIN,
        VK_INSERT,
        VK_DELETE,
        VK_HOME,
        VK_END,
        VK_PRIOR,
        VK_NEXT,
        VK_LEFT,
        VK_RIGHT,
        VK_UP,
        VK_DOWN,
        VK_DIVIDE,
        VK_APPS,
        VK_SNAPSHOT,
        VK_NUMLOCK,
    ]
    .contains(&vk)
    {
        flags | KEYEVENTF_EXTENDEDKEY
    } else {
        flags
    };
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: vk,
                wScan: scan,
                dwFlags: flags,
                time: 0,
                dwExtraInfo: 0,
            },
        },
    }
}
fn send(events: &[INPUT]) -> anyhow::Result<()> {
    let sent = unsafe {
        SendInput(
            events.len() as u32,
            events.as_ptr(),
            std::mem::size_of::<INPUT>() as i32,
        )
    };
    if sent != events.len() as u32 {
        // If Windows accepted only part of a batch, release every key this batch owns.
        let releases: Vec<_> = events
            .iter()
            .filter_map(|e| unsafe {
                let key = e.Anonymous.ki;
                (key.dwFlags & KEYEVENTF_KEYUP == 0)
                    .then(|| event(key.wVk, key.wScan, key.dwFlags | KEYEVENTF_KEYUP))
            })
            .collect();
        unsafe {
            SendInput(
                releases.len() as u32,
                releases.as_ptr(),
                std::mem::size_of::<INPUT>() as i32,
            );
        }
        anyhow::bail!(
            "Windows accepted {sent}/{} input events. Macros cannot type into an elevated app from a normal app.",
            events.len()
        );
    }
    Ok(())
}
pub fn chord(modifiers: u8, usage: u8) -> anyhow::Result<()> {
    let vk = virtual_key(usage).ok_or_else(|| anyhow::anyhow!("Unsupported macro key {usage}"))?;
    let modifiers: Vec<u16> = [
        VK_LCONTROL,
        VK_LSHIFT,
        VK_LMENU,
        VK_LWIN,
        VK_RCONTROL,
        VK_RSHIFT,
        VK_RMENU,
        VK_RWIN,
    ]
    .into_iter()
    .enumerate()
    .filter(|(i, _)| modifiers & (1 << i) != 0)
    .map(|(_, v)| v)
    .collect();
    let mut events: Vec<_> = modifiers.iter().map(|v| event(*v, 0, 0)).collect();
    let flags = if usage == 88 {
        KEYEVENTF_EXTENDEDKEY
    } else {
        0
    };
    events.push(event(vk, 0, flags));
    events.push(event(vk, 0, flags | KEYEVENTF_KEYUP));
    events.extend(
        modifiers
            .iter()
            .rev()
            .map(|v| event(*v, 0, KEYEVENTF_KEYUP)),
    );
    send(&events)
}
pub fn text(text: &str) -> anyhow::Result<()> {
    let events: Vec<_> = text
        .encode_utf16()
        .flat_map(|unit| {
            [
                event(0, unit, KEYEVENTF_UNICODE),
                event(0, unit, KEYEVENTF_UNICODE | KEYEVENTF_KEYUP),
            ]
        })
        .collect();
    send(&events)
}
pub fn media(usage: u16) -> anyhow::Result<()> {
    let vk = match usage {
        0xE9 => VK_VOLUME_UP,
        0xEA => VK_VOLUME_DOWN,
        0xE2 => VK_VOLUME_MUTE,
        0xCD => VK_MEDIA_PLAY_PAUSE,
        0xB5 => VK_MEDIA_NEXT_TRACK,
        0xB6 => VK_MEDIA_PREV_TRACK,
        0xB7 => VK_MEDIA_STOP,
        _ => anyhow::bail!("Unsupported media key"),
    };
    send(&[event(vk, 0, 0), event(vk, 0, KEYEVENTF_KEYUP)])
}
pub fn virtual_key(key: u8) -> Option<u16> {
    Some(match key {
        4..=29 => 0x41 + (key - 4) as u16,
        30..=38 => 0x31 + (key - 30) as u16,
        39 => 0x30,
        58..=69 => VK_F1 + (key - 58) as u16,
        104..=115 => VK_F13 + (key - 104) as u16,
        40 | 88 => VK_RETURN,
        41 => VK_ESCAPE,
        42 => VK_BACK,
        43 => VK_TAB,
        44 => VK_SPACE,
        45 => VK_OEM_MINUS,
        46 | 103 => VK_OEM_PLUS,
        47 => VK_OEM_4,
        48 => VK_OEM_6,
        49 | 50 => VK_OEM_5,
        51 => VK_OEM_1,
        52 => VK_OEM_7,
        53 => VK_OEM_3,
        54 => VK_OEM_COMMA,
        55 => VK_OEM_PERIOD,
        56 => VK_OEM_2,
        57 => VK_CAPITAL,
        70 => VK_SNAPSHOT,
        71 => VK_SCROLL,
        72 => VK_PAUSE,
        73 => VK_INSERT,
        74 => VK_HOME,
        75 => VK_PRIOR,
        76 => VK_DELETE,
        77 => VK_END,
        78 => VK_NEXT,
        79 => VK_RIGHT,
        80 => VK_LEFT,
        81 => VK_DOWN,
        82 => VK_UP,
        83 => VK_NUMLOCK,
        84 => VK_DIVIDE,
        85 => VK_MULTIPLY,
        86 => VK_SUBTRACT,
        87 => VK_ADD,
        89..=97 => VK_NUMPAD1 + (key - 89) as u16,
        98 => VK_NUMPAD0,
        99 => VK_DECIMAL,
        100 => VK_OEM_102,
        101 => VK_APPS,
        _ => return None,
    })
}
