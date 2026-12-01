use std::{collections::BTreeMap, env, fs, path::Path};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .ok_or_else(|| "Workspace root not found".to_string())?;
    let modules_dir = root.join("ts/modules");

    println!("cargo:rerun-if-changed={}", modules_dir.display());

    let mut imports = BTreeMap::<String, String>::new();

    if modules_dir.exists() {
        for entry in fs::read_dir(modules_dir)? {
            let entry = entry?;
            let path = entry.path();

            if !path.is_dir() {
                continue;
            }

            let name = entry.file_name().to_string_lossy().to_string();

            let index_ts = path.join("index.ts");
            let index_tsx = path.join("index.tsx");

            println!("cargo:rerun-if-changed={}", index_ts.display());
            println!("cargo:rerun-if-changed={}", index_tsx.display());

            // Only expose directories with an index entry point.
            if !index_ts.exists() && !index_tsx.exists() {
                continue;
            }

            // utils -> /js/modules/utils/index.js
            imports.insert(name.clone(), format!("/js/modules/{name}/index.js"));

            // utils/ -> /js/modules/utils/
            imports.insert(format!("{name}/"), format!("/js/modules/{name}/"));
        }
    }

    let import_map = serde_json::json!({
        "imports": imports
    });

    let output = serde_json::to_string_pretty(&import_map)?;

    let target_dir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .ok_or_else(|| "Workspace root not found".to_string())?
        .join("target");

    fs::write(target_dir.join("importmap.json"), output)?;

    Ok(())
}
