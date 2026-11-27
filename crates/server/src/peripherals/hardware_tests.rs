use super::{naga_x::Session, transaction};
use macro_core::naga::{
    bindings::MouseBinding,
    commands,
    lighting::{self, LightingZone},
    model::{MouseApplyRequest, MouseChange, MouseSnapshot},
};

fn apply(mouse: &mut Session, change: MouseChange) -> anyhow::Result<MouseSnapshot> {
    let expected = mouse.snapshot()?;
    transaction::apply(mouse, MouseApplyRequest { expected, change })
}

fn restore(mouse: &Session, before: &MouseSnapshot) -> anyhow::Result<()> {
    let now = mouse.snapshot()?;
    anyhow::ensure!(
        before.serial == now.serial,
        "Mouse identity changed; refusing restoration"
    );
    for control in 0..18 {
        if now.functions[control] != before.functions[control] {
            mouse.query(
                commands::set_binding(
                    control,
                    &MouseBinding::from_function(before.functions[control]),
                )
                .map_err(anyhow::Error::msg)?,
            )?;
        }
    }
    if now.polling_rate != before.polling_rate {
        mouse.query(commands::set_polling(before.polling_rate).map_err(anyhow::Error::msg)?)?;
    }
    if now.dpi_x != before.dpi_x || now.dpi_y != before.dpi_y {
        anyhow::ensure!(
            before.dpi_x == before.dpi_y,
            "Original asymmetric DPI needs explicit restoration"
        );
        mouse.query(commands::set_dpi(before.dpi_x).map_err(anyhow::Error::msg)?)?;
    }
    if now.brightness != before.brightness {
        mouse.query(lighting::set_brightness(
            LightingZone::ScrollWheel,
            before.brightness,
        ))?;
    }
    if now.side_brightness != before.side_brightness {
        mouse.query(lighting::set_brightness(
            LightingZone::SideButtons,
            before.side_brightness,
        ))?;
    }
    anyhow::ensure!(
        &mouse.snapshot()? == before,
        "Original Naga X settings did not restore exactly"
    );
    Ok(())
}

#[test]
#[ignore = "Requires the user's Naga X, stopped app/Synapse configuration activity and explicit hardware verification"]
fn real_naga_all_controls_settings_and_restoration() {
    let mut mouse = Session::open(&hidapi::HidApi::new().unwrap()).unwrap();
    let before = mouse.snapshot().unwrap();
    assert!(
        before.functions.iter().all(|f| !matches!(
            MouseBinding::from_function(*f),
            MouseBinding::Preserved { .. }
        )),
        "Do not overwrite unknown bindings during verification"
    );
    assert_eq!(
        before.dpi_x, before.dpi_y,
        "Preserve asymmetric DPI without testing linked writes"
    );
    let checked =
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| -> anyhow::Result<()> {
            for control in 0..18 {
                // Keep a usable left click while testing the primary button.
                if control == 12 {
                    apply(
                        &mut mouse,
                        MouseChange::Binding {
                            control: 11,
                            binding: MouseBinding::Mouse { action: 1 },
                        },
                    )?;
                }
                let target = MouseBinding::Keyboard {
                    modifiers: 0,
                    key: 115,
                };
                let actual = apply(
                    &mut mouse,
                    MouseChange::Binding {
                        control,
                        binding: target.clone(),
                    },
                )?;
                anyhow::ensure!(
                    actual.functions[control] == target.function(),
                    "Control {control} failed readback"
                );
                apply(
                    &mut mouse,
                    MouseChange::Binding {
                        control,
                        binding: MouseBinding::from_function(before.functions[control]),
                    },
                )?;
                if control == 12 {
                    apply(
                        &mut mouse,
                        MouseChange::Binding {
                            control: 11,
                            binding: MouseBinding::from_function(before.functions[11]),
                        },
                    )?;
                }
            }
            for hz in [125, 500, 1000] {
                anyhow::ensure!(
                    apply(&mut mouse, MouseChange::PollingRate { hz })?.polling_rate == hz,
                    "Polling mismatch"
                );
            }
            for dpi in [100, 18000, 1000] {
                anyhow::ensure!(
                    apply(&mut mouse, MouseChange::Dpi { dpi })?.dpi_x == dpi,
                    "DPI mismatch"
                );
            }
            // Check brightness without replacing effects that cannot be read/restored.
            for zone in LightingZone::ALL {
                for level in [0, 255, 25] {
                    mouse.query(lighting::set_brightness(zone, level))?;
                    let snapshot = mouse.snapshot()?;
                    let actual = match zone {
                        LightingZone::ScrollWheel => snapshot.brightness,
                        LightingZone::SideButtons => snapshot.side_brightness,
                    };
                    anyhow::ensure!(actual == level, "Brightness readback failed for {zone:?}");
                }
            }
            // Verify modifiers, a modifier on its own, and consumer usage byte order.
            for binding in [
                MouseBinding::Keyboard {
                    modifiers: 255,
                    key: 115,
                },
                MouseBinding::Keyboard {
                    modifiers: 128,
                    key: 0,
                },
                MouseBinding::Media { usage: 0xe2 },
            ] {
                apply(
                    &mut mouse,
                    MouseChange::Binding {
                        control: 0,
                        binding,
                    },
                )?;
            }
            Ok(())
        }));
    let restored = restore(&mouse, &before);
    assert!(
        restored.is_ok(),
        "Hardware restoration failed: {restored:?}"
    );
    match checked {
        Ok(result) => result.unwrap(),
        Err(panic) => std::panic::resume_unwind(panic),
    }
}
