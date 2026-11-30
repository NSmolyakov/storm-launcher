use crate::models::CompatibilityLayer;
use std::fs;
use std::path::Path;

#[tauri::command]
pub async fn get_compatibility_layers() -> Result<Vec<CompatibilityLayer>, String> {
    let mut layers = Vec::new();

    if let Some(home_dir) = dirs::home_dir() {
        let custom_tools_paths = vec![
            home_dir.join(".local/share/Steam/compatibilitytools.d"),
            home_dir.join(".var/app/com.valvesoftware.Steam/.local/share/Steam/compatibilitytools.d"),
            home_dir.join(".var/app/net.nkutchka.ProtonUpQt/config/ProtonUp-Qt/compatibilitytools.d"),
        ];

        let steam_common_paths = vec![
            home_dir.join(".local/share/Steam/steamapps/common"),
            home_dir.join(".var/app/com.valvesoftware.Steam/.local/share/Steam/steamapps/common"),
        ];

        for path in custom_tools_paths {
            scan_directory_for_proton(&path, &mut layers, "Кастомный (Сетевой/GE)");
        }

        for path in steam_common_paths {
            scan_steam_common_for_proton(&path, &mut layers);
        }
    }

    if layers.is_empty() {
        layers.push(CompatibilityLayer {
            id: "system-default-proton".into(),
            name: "Proton (Системный по умолчанию)".into(),
            info: "Встроенный рантайм".into(),
            is_default: true,
            installed: true,
        });
    }

    Ok(layers)
}

fn scan_directory_for_proton(dir: &Path, layers: &mut Vec<CompatibilityLayer>, info_tag: &str) {
    if dir.exists() && dir.is_dir() {
        if let Ok(entries) = fs::read_dir(dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir() {
                    if let Some(dir_name) = path.file_name().and_then(|n| n.to_str()) {
                        if path.join("proton").exists() || path.join("version.json").exists() {
                            let id = dir_name.to_string();
                            let name = format!("Proton ({})", dir_name);

                            if !layers.iter().any(|l| l.id == id) {
                                layers.push(CompatibilityLayer {
                                    id,
                                    name,
                                    info: info_tag.into(),
                                    is_default: false,
                                    installed: true,
                                });
                            }
                        }
                    }
                }
            }
        }
    }
}

fn scan_steam_common_for_proton(dir: &Path, layers: &mut Vec<CompatibilityLayer>) {
    if dir.exists() && dir.is_dir() {
        if let Ok(entries) = fs::read_dir(dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir() {
                    if let Some(dir_name) = path.file_name().and_then(|n| n.to_str()) {
                        if dir_name.starts_with("Proton") || dir_name.starts_with("proton") {
                            if path.join("proton").exists() {
                                let id = dir_name.to_string();
                                let name = dir_name.to_string();

                                if !layers.iter().any(|l| l.id == id) {
                                    layers.push(CompatibilityLayer {
                                        id,
                                        name,
                                        info: "Steam Proton".into(),
                                        is_default: false,
                                        installed: true,
                                    });
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}