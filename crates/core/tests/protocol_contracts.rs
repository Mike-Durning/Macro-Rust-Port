use macro_core::{
    lighting::{LightingSettings, hsv_rgb, rgb_hsv},
    protocol::*,
};

#[test]
fn base_table_reply_requires_full_length_offset_and_zero_selector() {
    let request = read_table(56);
    let mut reply = [0; 64];
    reply[..7].copy_from_slice(&[0xAA, 7, 58, 56, 0, 0, 0]);
    assert!(matches(&request, &reply));
    for index in [0, 1, 2, 3, 4, 5, 6] {
        let mut bad = reply;
        bad[index] ^= 1;
        assert!(!matches(&request, &bad));
    }
    assert_eq!(request[6], 0);
    assert!(write_entry(25, [0; 4]).is_err());
}
#[test]
fn metadata_layer_one_does_not_select_the_alternate_key_table() {
    // Captured firmware-101 metadata and vendor base-table packets. On hardware,
    // selector 1 read back F5 while normal Key 4 still emitted Numpad minus.
    let mut metadata = [0; 64];
    metadata[..19].copy_from_slice(&[
        0xAA, 5, 14, 0, 0, 1, 0, 0xFC, 0xDC, 101, 0, 0, 1, 100, 0, 6, 0, 1, 1,
    ]);
    assert_eq!(
        parse_info(&metadata, "test".into()).unwrap().current_layer,
        1
    );
    assert_eq!(&read_table(0)[..8], &[6, 8, 58, 0, 0, 0, 0, 0]);
    assert_eq!(
        &write_entry(3, [0x20, 0, 0x3E, 0]).unwrap()[..12],
        &[6, 16, 7, 12, 0, 0, 0, 0, 0x20, 0, 0x3E, 0]
    );
}
#[test]
fn acknowledgements_must_echo_exact_control_and_lighting() {
    for slot in 0..25 {
        let request = write_entry(slot, [0x20, 3, 115, 0]).unwrap();
        let mut reply = request;
        reply[0] = 0xAA;
        reply[2] = 1;
        assert!(matches(&request, &reply));
        for index in [3, 4, 5, 6, 8, 9, 10, 11] {
            let mut bad = reply;
            bad[index] ^= 1;
            assert!(!matches(&request, &bad));
        }
    }
    let request = write_lighting([1, 0, 1, 4, 2, 0, 1, 255, 85, 255, 128]);
    let mut reply = request;
    reply[0] = 0xAA;
    reply[2] = 1;
    assert!(matches(&request, &reply));
    for i in 5..16 {
        let mut bad = reply;
        bad[i] ^= 1;
        assert!(!matches(&request, &bad));
    }
}
#[test]
fn firmware_and_layers_are_checked_before_any_write() {
    let mut reply = [0; 64];
    reply[..19].copy_from_slice(&[
        0xAA, 5, 14, 0, 0, 1, 0, 0xFC, 0xDC, 101, 0, 0, 1, 100, 0, 6, 0, 1, 1,
    ]);
    assert!(parse_info(&reply, "test".into()).is_ok());
    for i in [7, 8, 9, 10, 17, 18] {
        let mut bad = reply;
        bad[i] ^= 1;
        assert!(parse_info(&bad, "test".into()).is_err());
    }
}
#[test]
fn all_custom_modes_preserve_hue_at_all_256_brightness_values() {
    let current = [1, 0, 1, 4, 2, 0, 1, 255, 173, 201, 100];
    for mode in 1..=3 {
        for value in 0..=255 {
            let settings = LightingSettings {
                mode,
                speed: 2,
                hue: 173,
                saturation: 201,
                value,
            };
            let next = settings.block(current).unwrap();
            assert_eq!(&next[8..11], &[173, 201, value]);
            assert_eq!(&next[6..8], &[1, 255]);
            assert_eq!(LightingSettings::from_block(&next), settings);
        }
    }
}
#[test]
fn off_tide_and_turning_back_on_follow_observed_normalization() {
    let current = [1, 0, 1, 4, 2, 0, 1, 255, 85, 255, 128];
    let mut settings = LightingSettings::from_block(&current);
    settings.mode = 0;
    let off = settings.block(current).unwrap();
    assert_eq!(&off[3..], &[0; 8]);
    settings.mode = 1;
    assert_eq!(settings.block(off).unwrap()[3], 4);
    settings.mode = 4;
    assert_eq!(
        &settings.block(current).unwrap()[6..11],
        &[0, 7, 255, 255, 255]
    );
    settings.speed = 3;
    assert!(settings.validate().is_err());
}
#[test]
fn color_choice_is_independent_of_brightness_and_zero_does_not_lose_hue() {
    let mut settings = LightingSettings {
        mode: 1,
        speed: 0,
        hue: 85,
        saturation: 255,
        value: 0,
    };
    settings.set_color("#ff0000");
    assert_eq!(
        (settings.hue, settings.saturation, settings.value),
        (0, 255, 0)
    );
    assert_eq!(rgb_hsv(0, 255, 0), (85, 255, 255));
    assert_eq!(hsv_rgb(85, 255, 255), (0, 255, 0));
}
