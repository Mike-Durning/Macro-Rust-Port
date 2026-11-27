use super::{test_device::Fake, *};

#[test]
fn all_eighteen_controls_write_the_base_layer_without_touching_other_functions() {
    for control in 0..18 {
        let mut mouse = Fake::new();
        let before = mouse.state.clone();
        let binding = MouseBinding::Keyboard {
            modifiers: 255,
            key: 115,
        };
        let request = mouse.request(MouseChange::Binding {
            control,
            binding: binding.clone(),
        });
        let actual = apply(&mut mouse, request).unwrap();
        assert_eq!(mouse.writes.len(), 1);
        for index in 0..18 {
            assert_eq!(
                actual.functions[index],
                if index == control {
                    binding.function()
                } else {
                    before.functions[index]
                }
            );
        }
    }
}

#[test]
fn stale_or_invalid_changes_never_write() {
    let mut mouse = Fake::new();
    let mut request = mouse.request(MouseChange::Dpi { dpi: 1200 });
    request.expected.dpi_x = 999;
    assert!(apply(&mut mouse, request).is_err());
    for change in [
        MouseChange::Dpi { dpi: 99 },
        MouseChange::Dpi { dpi: 18001 },
        MouseChange::PollingRate { hz: 250 },
        MouseChange::Brightness { percent: 101 },
    ] {
        let request = mouse.request(change);
        assert!(apply(&mut mouse, request).is_err());
    }
    assert!(mouse.writes.is_empty());
}

#[test]
fn all_poll_rates_dpi_endpoints_and_brightness_endpoints_verify() {
    let mut mouse = Fake::new();
    for hz in [125, 500, 1000] {
        let req = mouse.request(MouseChange::PollingRate { hz });
        assert_eq!(apply(&mut mouse, req).unwrap().polling_rate, hz);
    }
    for dpi in [100, 18000, 1000] {
        let req = mouse.request(MouseChange::Dpi { dpi });
        assert_eq!(apply(&mut mouse, req).unwrap().dpi_x, dpi);
    }
    for percent in [0, 100, 10] {
        let req = mouse.request(MouseChange::Brightness { percent });
        assert_eq!(
            apply(&mut mouse, req).unwrap().brightness,
            brightness_value(percent)
        );
    }
}

#[test]
fn failure_stops_without_retransmission_or_restoration() {
    let mut mouse = Fake::new();
    mouse.state.polling_rate = 500;
    mouse.state.dpi_x = 2000;
    mouse.fail_at = Some(2);
    let request = mouse.request(MouseChange::Defaults);
    assert!(apply(&mut mouse, request).is_err());
    assert_eq!(mouse.writes.len(), 2);
}

#[test]
fn unknown_functions_stay_in_place_and_unrelated_mutations_fail_readback() {
    let mut mouse = Fake::new();
    mouse.state.functions[0] = [0x99, 1, 3, 4, 5, 6, 7];
    let request = mouse.request(MouseChange::Binding {
        control: 1,
        binding: MouseBinding::Preserved {
            function: mouse.state.functions[0],
        },
    });
    assert!(apply(&mut mouse, request).is_err());
    assert!(mouse.writes.is_empty());
    let request = mouse.request(MouseChange::Dpi { dpi: 1200 });
    let original = mouse.state.functions[0];
    assert_eq!(apply(&mut mouse, request).unwrap().functions[0], original);
    mouse.corrupt = true;
    let request = mouse.request(MouseChange::Dpi { dpi: 1300 });
    assert!(apply(&mut mouse, request).is_err());
}
