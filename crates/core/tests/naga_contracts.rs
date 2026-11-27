use macro_core::{
    catalog,
    naga::{
        bindings::MouseBinding,
        commands,
        controls::{CONTROL_IDS, default_function},
        model::{MouseChange, brightness_percent, brightness_value},
        protocol,
    },
};

#[test]
fn captured_naga_x_layout_and_factory_functions_cover_all_eighteen_controls() {
    let mut ids = CONTROL_IDS.to_vec();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), 18);
    assert_eq!(&CONTROL_IDS[12..], &[1, 2, 3, 9, 10, 0x60]);
    assert_eq!(default_function(0), [2, 2, 0, 30, 0, 0, 0]);
    assert_eq!(default_function(11), [2, 2, 0, 46, 0, 0, 0]);
    assert_eq!(default_function(17), [6, 1, 6, 0, 0, 0, 0]);
    for index in 0..18 {
        let f = default_function(index);
        assert_eq!(MouseBinding::from_function(f).function(), f);
    }
}

#[test]
fn every_keyboard_key_and_modifier_is_encodable_for_every_control() {
    for control in 0..18 {
        for (key, _) in catalog::keys() {
            for modifiers in [0, 1, 2, 4, 8, 16, 32, 64, 128, 255] {
                let binding = MouseBinding::Keyboard { key, modifiers };
                binding.validate().unwrap();
                assert_eq!(MouseBinding::from_function(binding.function()), binding);
                let req = commands::set_binding(control, &binding).unwrap();
                assert_eq!(req.bytes()[9], CONTROL_IDS[control]);
                assert_eq!(req.bytes()[10], 0);
            }
        }
    }
    for modifiers in 1..=255 {
        let binding = MouseBinding::Keyboard { key: 0, modifiers };
        binding.validate().unwrap();
        assert_eq!(MouseBinding::from_function(binding.function()), binding);
    }
}

#[test]
fn polling_dpi_and_brightness_ranges_and_defaults_are_exact() {
    for hz in [125, 500, 1000] {
        commands::set_polling(hz).unwrap();
    }
    for hz in [0, 250, 2000] {
        assert!(commands::set_polling(hz).is_err());
    }
    for dpi in [100, 1000, 18000] {
        assert_eq!(commands::set_dpi(dpi).unwrap().bytes()[8], 0);
    }
    for dpi in [0, 99, 18001, u16::MAX] {
        assert!(commands::set_dpi(dpi).is_err());
    }
    assert_eq!(brightness_value(0), 0);
    assert_eq!(brightness_value(100), 255);
    assert_eq!(brightness_value(10), 25);
    for percent in 0..=100 {
        assert_eq!(brightness_percent(brightness_value(percent)), percent);
    }
    assert!(MouseChange::Brightness { percent: 101 }.validate().is_err());
}

#[test]
fn cycle_binding_uses_confirmed_id_and_base_layer_not_reply_byte_one() {
    let req = commands::set_binding(
        17,
        &MouseBinding::Keyboard {
            modifiers: 128,
            key: 115,
        },
    )
    .unwrap();
    assert_eq!(
        &req.bytes()[..18],
        &[0, 31, 0, 0, 0, 10, 2, 12, 0, 96, 0, 2, 2, 128, 115, 0, 0, 0]
    );
    assert_eq!(req.bytes()[88], 0x97);
}

#[test]
fn media_endianness_and_unknown_function_preservation_are_strict() {
    for (usage, _) in catalog::MEDIA {
        let binding = MouseBinding::Media { usage };
        assert_eq!(MouseBinding::from_function(binding.function()), binding);
        assert_eq!(binding.function()[2], (usage >> 8) as u8);
    }
    let raw = [0x99, 2, 3, 4, 5, 6, 7];
    assert_eq!(
        MouseBinding::from_function(raw),
        MouseBinding::Preserved { function: raw }
    );
}

#[test]
fn damaged_incomplete_busy_or_unrelated_acknowledgements_are_not_success() {
    let request = protocol::dpi();
    let mut reply = *request.bytes();
    reply[0] = 2;
    assert!(request.response(&reply).unwrap().is_some());
    reply[0] = 1;
    assert!(request.response(&reply).unwrap().is_none());
    reply[0] = 2;
    reply[1] ^= 1;
    assert!(request.response(&reply).unwrap().is_none());
    reply[1] ^= 1;
    reply[88] ^= 1;
    assert!(request.response(&reply).unwrap().is_none());
    assert!(request.response(&reply[..89]).is_err());
}
