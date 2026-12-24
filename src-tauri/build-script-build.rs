// build-script-build.rs — скрипт для пост-обработки сборки Tauri
// Создаёт иконки, копирует ассеты в dist

use std::fs;
use std::path::{Path, PathBuf};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("cargo:rerun-if-changed=icons/icon.svg");

    let crate_dir = env!("CARGO_MANIFEST_DIR");
    let icons_path = Path::new(crate_dir).join("icons").join("icon.svg");

    if !icons_path.exists() {
        eprintln!("[WARN] Icon not found at: {:?}", icons_path);
        std::process::exit(0);
    }

    // Создаём папку для иконок
    let icon_dir = Path::new(crate_dir).join("dist").join("icons");
    fs::create_dir_all(&icon_dir)?;

    // Копируем SVG в dist/icons
    let target_path = icon_dir.join("icon.svg");
    fs::copy(&icons_path, &target_path)?;

    println!("cargo:rerun-if-changed=src-tauri/tauri.conf.json");
    println!("cargo:rerun-if-changed=src-tauri/Cargo.toml");

    Ok(())
}
