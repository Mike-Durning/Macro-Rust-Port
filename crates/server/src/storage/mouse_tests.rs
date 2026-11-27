use super::*;
use macro_core::naga::{controls::default_function, model::MouseSnapshot};

fn profile(name: &str) -> MouseProfile {
    let snapshot = MouseSnapshot {
        firmware: [1, 0],
        serial: "TEST".into(),
        polling_rate: 1000,
        dpi_x: 900,
        dpi_y: 1200,
        brightness: 3,
        side_brightness: 7,
        functions: std::array::from_fn(default_function),
    };
    let mut profile = MouseProfile::from_snapshot(&snapshot, Some([12, 34, 56]));
    profile.name = name.into();
    profile
}

#[test]
fn mouse_presets_persist_independently_and_preserve_exact_settings() {
    let root = std::env::temp_dir().join(format!("mouse-presets-{}", Uuid::new_v4()));
    let keyboard = crate::storage::Store::new(root.clone()).unwrap();
    let store = MouseStore::new(root.clone()).unwrap();
    let first = store.save(profile(" Work ")).unwrap();
    assert_eq!(first.name, "Work");
    let second = store.save(profile("Game")).unwrap();
    for name in ["work", " WORK ", "Work"] {
        assert!(store.save(profile(name)).is_err());
        assert!(store.rename(&second.id, name.into()).is_err());
    }
    assert!(store.delete("../../active").is_err());
    let renamed = store.rename(&first.id, "Office".into()).unwrap();
    assert_eq!(renamed.bindings, first.bindings);
    assert_eq!((renamed.dpi_x, renamed.dpi_y), (900, 1200));
    assert_eq!((renamed.brightness, renamed.side_brightness), (3, 7));
    assert_eq!(renamed.color, Some([12, 34, 56]));
    let reopened = MouseStore::new(root.clone()).unwrap();
    assert_eq!(reopened.list().unwrap().len(), 2);
    assert!(reopened.list().unwrap().contains(&renamed));
    reopened.delete(&renamed.id).unwrap();
    reopened.delete(&second.id).unwrap();
    assert!(reopened.list().unwrap().is_empty());
    assert!(keyboard.list().unwrap().is_empty());
    assert!(!root.join("active.json").exists());
    assert!(!root.join("backups").exists());
    assert!(
        root.canonicalize()
            .unwrap()
            .starts_with(std::env::temp_dir().canonicalize().unwrap())
    );
    fs::remove_dir_all(root).unwrap();
}
