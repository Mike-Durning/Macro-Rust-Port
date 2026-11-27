use super::*;
use macro_core::{
    bindings::{Binding, MacroStep},
    catalog,
};

#[test]
fn windows_registers_and_releases_all_25_macro_triggers() {
    let runtime = Runtime::new();
    let bindings = vec![
        Binding::Macro {
            steps: vec![MacroStep::Delay { ms: 1 }]
        };
        25
    ];
    runtime.configure(&bindings).unwrap();
    assert_eq!(runtime.status().enabled_macros, 25);
    use windows_sys::Win32::UI::WindowsAndMessaging::{PostThreadMessageW, WM_HOTKEY};
    assert_ne!(
        unsafe { PostThreadMessageW(runtime.thread_id, WM_HOTKEY, 24, 0) },
        0
    );
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(3);
    while runtime.status().completed == 0 && std::time::Instant::now() < deadline {
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    assert_eq!(runtime.status().completed, 1, "{:?}", runtime.status());
    let before = runtime.generation.load(Ordering::SeqCst);
    runtime.cancel();
    assert!(runtime.generation.load(Ordering::SeqCst) > before);
    runtime.configure(&[]).unwrap();
    assert_eq!(runtime.status().enabled_macros, 0);
}
#[test]
fn every_catalog_key_can_be_sent_by_the_macro_runtime() {
    for (usage, name) in catalog::keys() {
        assert!(super::input::virtual_key(usage).is_some(), "{name}");
    }
}
