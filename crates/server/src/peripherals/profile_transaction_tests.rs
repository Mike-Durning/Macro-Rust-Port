use super::test_device::Fake;
use crate::peripherals::profile_transaction::apply;
use macro_core::naga::{
    bindings::MouseBinding,
    profiles::{MouseProfile, MouseProfileApplyRequest},
};

fn request(mouse: &Fake) -> MouseProfileApplyRequest {
    MouseProfileApplyRequest {
        expected: mouse.state.clone(),
        profile: MouseProfile::from_snapshot(&mouse.state, None),
    }
}

#[test]
fn preset_checks_the_complete_target_before_writing_and_preserves_unknowns() {
    let mut mouse = Fake::new();
    let mut preset = request(&mouse);
    preset.profile.bindings[0] = MouseBinding::Keyboard {
        modifiers: 255,
        key: 115,
    };
    preset.profile.bindings[1] = MouseBinding::Preserved { function: [99; 7] };
    assert!(apply(&mut mouse, preset, None).is_err());
    assert!(mouse.writes.is_empty());
    let mut preset = request(&mouse);
    preset.profile.dpi_y = 99;
    assert!(apply(&mut mouse, preset, None).is_err());
    assert!(mouse.writes.is_empty());
    let mut preset = request(&mouse);
    preset.expected.side_brightness ^= 1;
    assert!(apply(&mut mouse, preset, None).is_err());
    assert!(mouse.writes.is_empty());
}

#[test]
fn unchanged_presets_do_not_write_and_full_presets_verify_every_field() {
    let mut mouse = Fake::new();
    let preset = request(&mouse);
    apply(&mut mouse, preset, None).unwrap();
    assert!(mouse.writes.is_empty());
    let mut preset = request(&mouse);
    preset.profile.bindings[0] = MouseBinding::Keyboard {
        modifiers: 255,
        key: 115,
    };
    preset.profile.polling_rate = 125;
    preset.profile.dpi_x = 100;
    preset.profile.dpi_y = 18000;
    preset.profile.brightness = 0;
    preset.profile.side_brightness = 255;
    preset.profile.color = Some([23, 45, 67]);
    let target = preset.profile.target(&mouse.state).unwrap();
    let result = apply(&mut mouse, preset, None).unwrap();
    assert_eq!(result, target);
    assert_eq!(result.serial, "TEST-NAGA");
    let effects: Vec<_> = mouse.writes.iter().filter(|b| b[6..8] == [15, 2]).collect();
    assert_eq!(effects.len(), 2);
    assert_eq!(&effects[0][14..17], &[23, 45, 67]);
}

#[test]
fn profile_partial_failure_never_retries_or_restores() {
    let mut mouse = Fake::new();
    let mut preset = request(&mouse);
    preset.profile.polling_rate = 500;
    preset.profile.dpi_x = 2000;
    mouse.fail_at = Some(2);
    assert!(apply(&mut mouse, preset, None).is_err());
    assert_eq!(mouse.writes.len(), 2);
    assert_eq!(mouse.state.polling_rate, 500);
    assert_eq!(mouse.state.dpi_x, 1000);
}
