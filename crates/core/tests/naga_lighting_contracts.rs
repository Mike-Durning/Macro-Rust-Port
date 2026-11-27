use macro_core::naga::lighting::{self, LightingZone};

#[test]
fn both_naga_x_zones_receive_static_green_and_the_requested_brightness() {
    for (zone, selector) in [
        (LightingZone::ScrollWheel, 1),
        (LightingZone::SideButtons, 0x11),
    ] {
        let effect = lighting::static_color(zone, [0, 255, 0]);
        assert_eq!(&effect.bytes()[5..8], &[9, 15, 2]);
        assert_eq!(
            &effect.bytes()[8..17],
            &[1, selector, 1, 0, 0, 1, 0, 255, 0]
        );
        assert_eq!(
            &lighting::brightness(zone).bytes()[8..11],
            &[1, selector, 0]
        );
        for level in [0, 25, 128, 255] {
            assert_eq!(
                &lighting::set_brightness(zone, level).bytes()[8..11],
                &[1, selector, level]
            );
        }
    }
}

#[test]
fn arbitrary_rgb_bytes_and_black_are_independent_of_brightness() {
    for zone in LightingZone::ALL {
        for rgb in [
            [255, 0, 0],
            [0, 255, 0],
            [0, 0, 255],
            [111, 168, 255],
            [0, 0, 0],
        ] {
            let request = lighting::static_color(zone, rgb);
            assert_eq!(&request.bytes()[14..17], &rgb);
            assert_eq!(request.bytes()[9], zone.selector());
        }
    }
    for json in [
        r#"{"kind":"lighting","color":[256,0,0],"level":25}"#,
        r#"{"kind":"lighting","color":[0,0,0],"level":256}"#,
        r#"{"kind":"lighting","color":[0,0],"level":25}"#,
    ] {
        assert!(serde_json::from_str::<macro_core::naga::model::MouseChange>(json).is_err());
    }
}

#[test]
fn brightness_readback_must_echo_the_requested_storage_and_zone() {
    for zone in LightingZone::ALL {
        let mut args = [0; 80];
        args[..3].copy_from_slice(&[1, zone.selector(), 25]);
        assert_eq!(lighting::decode_brightness(zone, &args).unwrap(), 25);
        args[1] ^= 0x10;
        assert!(lighting::decode_brightness(zone, &args).is_err());
        args[1] = zone.selector();
        args[0] = 0;
        assert!(lighting::decode_brightness(zone, &args).is_err());
    }
}
