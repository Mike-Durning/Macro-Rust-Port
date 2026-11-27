use super::naga_x::Session;
use macro_core::naga::{
    lighting::{self, LightingZone},
    protocol,
};

pub fn inspect() -> anyhow::Result<serde_json::Value> {
    let api = hidapi::HidApi::new()?;
    let session = Session::open(&api)?;
    let mut results = serde_json::Map::new();
    for (name, request) in [
        ("firmware", protocol::firmware()),
        ("polling_rate", protocol::polling_rate()),
        ("dpi", protocol::dpi()),
        (
            "brightness",
            lighting::brightness(LightingZone::ScrollWheel),
        ),
        (
            "side_brightness",
            lighting::brightness(LightingZone::SideButtons),
        ),
        ("button_ids", protocol::button_ids()),
    ] {
        let value = match session.query(request) {
            Ok(args) => serde_json::json!(&args[..30]),
            Err(error) => serde_json::json!({"error":format!("{error:#}")}),
        };
        results.insert(name.into(), value);
    }
    let ids = session.query(protocol::button_ids())?;
    anyhow::ensure!(ids[0] <= 21, "Invalid Naga X button count");
    let mut bindings = serde_json::Map::new();
    for id in &ids[1..=ids[0] as usize] {
        let value = match session.query(protocol::binding(*id)) {
            Ok(args) => serde_json::json!(&args[..10]),
            Err(error) => serde_json::json!({"error":format!("{error:#}")}),
        };
        bindings.insert(format!("{id:02X}"), value);
    }
    results.insert("bindings".into(), bindings.into());
    Ok(results.into())
}
