// USB HID keyboard usages. Function keys come first for keyboards without F13-F24.
pub fn keys() -> Vec<(u8, String)> {
    let mut keys = Vec::new();
    for n in 1..=24 {
        keys.push((if n <= 12 { 57 + n } else { 91 + n }, format!("F{n}")));
    }
    for (n, letter) in ('A'..='Z').enumerate() {
        keys.push((4 + n as u8, letter.to_string()));
    }
    for (n, digit) in "1234567890".chars().enumerate() {
        keys.push((30 + n as u8, digit.to_string()));
    }
    for (usage, name) in [
        (40, "Enter"),
        (41, "Escape"),
        (42, "Backspace"),
        (43, "Tab"),
        (44, "Space"),
        (45, "-"),
        (46, "="),
        (47, "["),
        (48, "]"),
        (49, "\\"),
        (50, "Non-US #"),
        (51, ";"),
        (52, "'"),
        (53, "`"),
        (54, ","),
        (55, "."),
        (56, "/"),
        (57, "Caps Lock"),
        (70, "Print Screen"),
        (71, "Scroll Lock"),
        (72, "Pause"),
        (73, "Insert"),
        (74, "Home"),
        (75, "Page Up"),
        (76, "Delete"),
        (77, "End"),
        (78, "Page Down"),
        (79, "Right"),
        (80, "Left"),
        (81, "Down"),
        (82, "Up"),
        (83, "Num Lock"),
        (84, "Numpad /"),
        (85, "Numpad *"),
        (86, "Numpad -"),
        (87, "Numpad +"),
        (88, "Numpad Enter"),
        (89, "Numpad 1"),
        (90, "Numpad 2"),
        (91, "Numpad 3"),
        (92, "Numpad 4"),
        (93, "Numpad 5"),
        (94, "Numpad 6"),
        (95, "Numpad 7"),
        (96, "Numpad 8"),
        (97, "Numpad 9"),
        (98, "Numpad 0"),
        (99, "Numpad ."),
        (100, "Non-US \\"),
        (101, "Menu"),
        (103, "Numpad ="),
    ] {
        keys.push((usage, name.into()));
    }
    keys
}

pub fn key_name(usage: u8) -> String {
    keys()
        .into_iter()
        .find(|(id, _)| *id == usage)
        .map(|(_, name)| name)
        .unwrap_or_else(|| format!("HID {usage:02X}"))
}

pub const MODIFIERS: [(u8, &str); 8] = [
    (1, "Ctrl"),
    (2, "Shift"),
    (4, "Alt"),
    (8, "Win"),
    (16, "Right Ctrl"),
    (32, "Right Shift"),
    (64, "Right Alt"),
    (128, "Right Win"),
];

pub const MEDIA: [(u16, &str); 7] = [
    (0xE9, "Volume up"),
    (0xEA, "Volume down"),
    (0xE2, "Mute"),
    (0xCD, "Play / pause"),
    (0xB5, "Next track"),
    (0xB6, "Previous track"),
    (0xB7, "Stop"),
];

pub fn chord_name(modifiers: u8, key: u8) -> String {
    let mut parts: Vec<String> = MODIFIERS
        .iter()
        .filter(|(bit, _)| modifiers & bit != 0)
        .map(|(_, name)| name.to_string())
        .collect();
    parts.push(key_name(key));
    parts.join(" + ")
}
