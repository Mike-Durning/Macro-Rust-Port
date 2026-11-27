pub const CONTROL_IDS: [u8; 18] = [
    0x40, 0x41, 0x42, 0x43, 0x44, 0x45, 0x46, 0x47, 0x48, 0x49, 0x4a, 0x4b, 1, 2, 3, 9, 10, 0x60,
];

pub fn control_name(index: usize) -> String {
    if index < 12 {
        return format!("Side button {}", index + 1);
    }
    [
        "Left click",
        "Right click",
        "Wheel press",
        "Wheel up",
        "Wheel down",
        "Cycle button",
    ]
    .get(index - 12)
    .unwrap_or(&"Unknown control")
    .to_string()
}

pub fn default_function(index: usize) -> [u8; 7] {
    if index < 12 {
        let key = if index < 10 {
            30 + index as u8
        } else {
            45 + (index - 10) as u8
        };
        return [2, 2, 0, key, 0, 0, 0];
    }
    let action = [1, 2, 3, 9, 10, 6][index - 12];
    if index == 17 {
        [6, 1, action, 0, 0, 0, 0]
    } else {
        [1, 1, action, 0, 0, 0, 0]
    }
}
