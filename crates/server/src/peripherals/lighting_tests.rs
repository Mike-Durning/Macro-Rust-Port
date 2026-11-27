use super::{test_device::Fake, *};

#[test]
fn lighting_reaches_both_zones_even_when_the_displayed_brightness_is_unchanged() {
    let mut mouse = Fake::new();
    mouse.state.brightness = 25;
    let before = mouse.state.clone();
    let request = mouse.request(MouseChange::Lighting {
        color: Some([111, 168, 255]),
        level: 25,
    });
    let actual = apply(&mut mouse, request).unwrap();
    assert_eq!(mouse.writes.len(), 4);
    assert_eq!(actual.brightness, 25);
    assert_eq!(actual.side_brightness, 25);
    assert_eq!(actual.functions, before.functions);
    assert_eq!(
        (actual.dpi_x, actual.dpi_y, actual.polling_rate),
        (1000, 1000, 1000)
    );
    assert_eq!(
        mouse
            .writes
            .iter()
            .map(|w| (w[7], w[9]))
            .collect::<Vec<_>>(),
        vec![(2, 1), (2, 0x11), (4, 1), (4, 0x11)]
    );
}

#[test]
fn defaults_include_both_zones_without_changing_bindings() {
    let mut mouse = Fake::new();
    let before = mouse.state.functions;
    let request = mouse.request(MouseChange::Defaults);
    let actual = apply(&mut mouse, request).unwrap();
    assert_eq!((actual.brightness, actual.side_brightness), (25, 25));
    assert_eq!(actual.functions, before);
    assert_eq!(mouse.writes.len(), 4);
}

#[test]
fn each_partial_lighting_failure_stops_without_retry_or_rollback() {
    for failure in 1..=4 {
        let mut mouse = Fake::new();
        mouse.fail_at = Some(failure);
        let request = mouse.request(MouseChange::Lighting {
            color: Some([111, 168, 255]),
            level: 25,
        });
        assert!(apply(&mut mouse, request).is_err());
        assert_eq!(mouse.writes.len(), failure);
    }
}

#[test]
fn a_zone_ack_without_matching_brightness_readback_is_a_failure() {
    for zone in LightingZone::ALL {
        let mut mouse = Fake::new();
        mouse.ignored_brightness = Some(zone.selector());
        let request = mouse.request(MouseChange::Lighting {
            color: Some([111, 168, 255]),
            level: 25,
        });
        assert!(apply(&mut mouse, request).is_err());
        assert_eq!(mouse.writes.len(), 4);
    }
}

#[test]
fn stale_side_brightness_is_rejected_before_any_mutation() {
    let mut mouse = Fake::new();
    let mut request = mouse.request(MouseChange::Lighting {
        color: Some([111, 168, 255]),
        level: 25,
    });
    request.expected.side_brightness ^= 1;
    assert!(apply(&mut mouse, request).is_err());
    assert!(mouse.writes.is_empty());
}

#[test]
fn color_edits_keep_the_exact_level_and_send_identical_rgb_to_both_zones() {
    for rgb in [[255, 0, 0], [0, 0, 255], [111, 168, 255], [0, 0, 0]] {
        let mut mouse = Fake::new();
        let request = mouse.request(MouseChange::Lighting {
            color: Some(rgb),
            level: 26,
        });
        let actual = apply(&mut mouse, request).unwrap();
        assert_eq!((actual.brightness, actual.side_brightness), (26, 26));
        for write in &mouse.writes[..2] {
            assert_eq!(&write[14..17], &rgb);
        }
    }
}

#[test]
fn brightness_without_a_known_color_preserves_existing_effects() {
    let mut mouse = Fake::new();
    let request = mouse.request(MouseChange::Lighting {
        color: None,
        level: 128,
    });
    let actual = apply(&mut mouse, request).unwrap();
    assert_eq!((actual.brightness, actual.side_brightness), (128, 128));
    assert_eq!(mouse.writes.len(), 2);
    assert!(mouse.writes.iter().all(|write| write[6..8] == [15, 4]));
}
