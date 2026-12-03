use std::{collections::BTreeMap, env, fs, path::Path};

use glob::glob;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let workspace_root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .ok_or("Workspace root not found")?;

    let modules_dir = workspace_root.join("public/js/modules");

    println!("cargo:rerun-if-changed={}", modules_dir.display());

    let mut imports = BTreeMap::<String, String>::new();

    let pattern = format!("{}/**/*.js", modules_dir.display());

    for entry in glob(&pattern)? {
        let path = entry?;

        println!("cargo:rerun-if-changed={}", path.display());

        let relative = path.strip_prefix(&modules_dir)?;

        let import_path = relative
            .with_extension("")
            .to_string_lossy()
            .replace('\\', "/");

        let target = format!("/js/modules/{import_path}.js");

        // math.js -> math
        // utils/index.js -> utils
        let module_name = if relative.file_name().is_some_and(|name| name == "index.js") {
            relative
                .parent()
                .unwrap_or(Path::new(""))
                .to_string_lossy()
                .replace('\\', "/")
        } else {
            import_path.clone()
        };

        if module_name.is_empty() {
            continue;
        }

        imports.insert(format!("@modules/{}", module_name.clone()), target);

        // utils/index.js -> utils/
        // utils/helper.js -> utils/helper/
        if relative.file_name().is_some_and(|name| name == "index.js") {
            imports.insert(
                format!("@modules/{module_name}/"),
                format!("/js/modules/{module_name}/"),
            );
        }
    }

    let import_map = serde_json::json!({
        "imports": imports
    });

    let output = serde_json::to_string_pretty(&import_map)?;

    let target_dir = workspace_root.join("target");
    fs::create_dir_all(&target_dir)?;

    fs::write(target_dir.join("importmap.json"), output)?;

    Ok(())
}
