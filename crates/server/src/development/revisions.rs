use axum::{Extension, Json, http::StatusCode};
use serde::Serialize;
use std::{
    collections::hash_map::DefaultHasher,
    fs,
    hash::{Hash, Hasher},
    path::Path,
    sync::Arc,
};

#[derive(Serialize)]
pub struct Revisions {
    mode: &'static str,
    server_pid: u32,
    wasm: String,
    assets: String,
    styles: String,
}

pub async fn status(
    Extension(site): Extension<Arc<std::path::PathBuf>>,
) -> Result<Json<Revisions>, (StatusCode, String)> {
    tokio::task::spawn_blocking(move || inspect(&site))
        .await
        .map_err(|e| (StatusCode::SERVICE_UNAVAILABLE, e.to_string()))?
        .map(Json)
        .map_err(|e| (StatusCode::SERVICE_UNAVAILABLE, e.to_string()))
}

fn inspect(site: &Path) -> std::io::Result<Revisions> {
    let mut wasm = DefaultHasher::new();
    for name in ["macro_ui.wasm", "macro_ui.js"] {
        let meta = fs::metadata(site.join("pkg").join(name))?;
        meta.len().hash(&mut wasm);
        meta.modified()?.hash(&mut wasm);
    }
    let mut assets = DefaultHasher::new();
    let mut styles = DefaultHasher::new();
    hash_assets(site, site, &mut assets, &mut styles)?;
    Ok(Revisions {
        mode: "development",
        server_pid: std::process::id(),
        wasm: format!("{:x}", wasm.finish()),
        assets: format!("{:x}", assets.finish()),
        styles: format!("{:x}", styles.finish()),
    })
}

fn hash_assets(
    root: &Path,
    directory: &Path,
    assets: &mut DefaultHasher,
    styles: &mut DefaultHasher,
) -> std::io::Result<()> {
    let mut paths = fs::read_dir(directory)?
        .map(|e| e.map(|e| e.path()))
        .collect::<std::io::Result<Vec<_>>>()?;
    paths.sort();
    for path in paths {
        if path
            .file_name()
            .is_some_and(|n| n == "pkg" || n == "AGENTS.md")
        {
            continue;
        }
        if path.is_dir() {
            hash_assets(root, &path, assets, styles)?;
            continue;
        }
        let hasher = if path.extension().is_some_and(|e| e == "css") {
            &mut *styles
        } else {
            &mut *assets
        };
        path.strip_prefix(root).unwrap().hash(hasher);
        fs::read(&path)?.hash(hasher);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stylesheet_changes_are_distinct_from_code_and_other_assets() {
        let root = std::env::temp_dir().join(format!("macro-dev-{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(root.join("pkg")).unwrap();
        fs::write(root.join("pkg/macro_ui.wasm"), b"wasm").unwrap();
        fs::write(root.join("pkg/macro_ui.js"), b"bindings").unwrap();
        fs::write(root.join("index.html"), b"index").unwrap();
        fs::write(root.join("main.css"), b"body {color:red}").unwrap();
        let before = inspect(&root).unwrap();
        fs::write(root.join("main.css"), b"body {color:tan}").unwrap();
        let css = inspect(&root).unwrap();
        assert_eq!(before.assets, css.assets);
        assert_eq!(before.wasm, css.wasm);
        assert_ne!(before.styles, css.styles);
        fs::write(root.join("index.html"), b"new index").unwrap();
        assert_ne!(css.assets, inspect(&root).unwrap().assets);
        assert!(
            root.canonicalize()
                .unwrap()
                .starts_with(std::env::temp_dir().canonicalize().unwrap())
        );
        fs::remove_dir_all(root).unwrap();
    }
}
