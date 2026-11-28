use serde::Serialize;
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use tauri::{
    menu::{Menu, MenuItem},
    Manager,
};
mod heroic;

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Game {
    pub id: String,
    pub title: String,
    pub executable_path: String,
    pub cover: Option<String>,
    pub installed: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub external_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_played: Option<u64>,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct CompatibilityLayer {
    pub id: String,
    pub name: String,
    pub info: String,
    pub is_default: bool,
    pub installed: bool,
}

#[tauri::command]
async fn get_library_games() -> Result<Vec<Game>, String> {
    let mut games = Vec::new();

    if let Some(home_dir) = dirs::home_dir() {
        let library_path = home_dir.join("Storm Launcher/Library");

        if library_path.exists() && library_path.is_dir() {
            match fs::read_dir(&library_path) {
                Ok(entries) => {
                    for entry in entries.flatten() {
                        let path = entry.path();
                        if path.is_dir() {
                            if let Some(dir_name) = path.file_name().and_then(|n| n.to_str()) {
                                let id = dir_name.to_string();
                                let title = dir_name.to_string();
                                let executable_path = path.to_string_lossy().into_owned();

                                let mut cover = None;
                                let possible_covers = [
                                    "cover.jpg",
                                    "cover.png",
                                    "poster.jpg",
                                    "poster.png",
                                    "icon.png",
                                ];

                                for cover_name in &possible_covers {
                                    let cover_path = path.join(cover_name);
                                    if cover_path.exists() && cover_path.is_file() {
                                        cover = Some(cover_path.to_string_lossy().into_owned());
                                        break;
                                    }
                                }

                                games.push(Game {
                                    id,
                                    title,
                                    executable_path,
                                    cover,
                                    installed: true,
                                    source: Some("local".to_string()),
                                    external_id: None,
                                    size: None,
                                    last_played: None,
                                });
                            }
                        }
                    }
                }
                Err(e) => eprintln!("❌ Не удалось прочитать папку библиотеки: {}", e),
            }
        }
    }

    Ok(games)
}

fn find_steam_roots() -> Vec<PathBuf> {
    let Some(home_dir) = dirs::home_dir() else {
        return Vec::new();
    };

    let candidates = [
        home_dir.join(".local/share/Steam"),
        home_dir.join(".steam/steam"),
        home_dir.join(".var/app/com.valvesoftware.Steam/.local/share/Steam"),
        home_dir.join("snap/steam/common/.local/share/Steam"),
    ];

    let mut roots = Vec::new();
    let mut seen = HashSet::new();

    for path in candidates {
        if path.exists() {
            let canonical = fs::canonicalize(&path).unwrap_or(path);
            if seen.insert(canonical.clone()) {
                roots.push(canonical);
            }
        }
    }

    roots
}

fn parse_kv_line(line: &str) -> Option<(String, String)> {
    let mut parts = Vec::new();
    let mut current = String::new();
    let mut in_quotes = false;
    let mut escape = false;

    for ch in line.chars() {
        if escape {
            current.push(ch);
            escape = false;
            continue;
        }
        if ch == '\\' && in_quotes {
            escape = true;
            continue;
        }
        if ch == '"' {
            if in_quotes {
                parts.push(current.clone());
                current.clear();
                in_quotes = false;
            } else {
                in_quotes = true;
            }
        } else if in_quotes {
            current.push(ch);
        }
    }

    if parts.len() >= 2 {
        Some((parts[0].clone(), parts[1].clone()))
    } else {
        None
    }
}

fn get_steam_library_paths(steam_root: &Path) -> Vec<PathBuf> {
    let mut paths = vec![steam_root.to_path_buf()];
    let vdf_path = steam_root.join("steamapps/libraryfolders.vdf");

    if let Ok(content) = fs::read_to_string(&vdf_path) {
        for line in content.lines() {
            if let Some((key, val)) = parse_kv_line(line) {
                if key == "path" {
                    let lib_path = PathBuf::from(val);
                    if lib_path.exists() && !paths.contains(&lib_path) {
                        paths.push(lib_path);
                    }
                }
            }
        }
    }

    paths
}

fn find_steam_cover(steam_root: &Path, app_id: &str) -> Option<String> {
    let cache_dir = steam_root.join("appcache/librarycache");
    let app_dir = cache_dir.join(app_id);

    let preferred_names = [
        "library_capsule.jpg",
        "library_capsule_2x.jpg",
        "library_600x900.jpg",
        "library_600x900_2x.jpg",
    ];
    let fallback_names = [
        "library_header.jpg",
        "library_header_2x.jpg",
        "header.jpg",
    ];

    let mut dirs: Vec<PathBuf> = Vec::new();
    if app_dir.is_dir() {
        dirs.push(app_dir.clone());
        if let Ok(entries) = fs::read_dir(&app_dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir() {
                    dirs.push(path);
                }
            }
        }
    }

    // 1. Сначала вертикальные капсулы/постеры (в корне app_id и во всех хеш-подпапках)
    for dir in &dirs {
        for name in preferred_names {
            let candidate = dir.join(name);
            if candidate.is_file() {
                return Some(candidate.to_string_lossy().into_owned());
            }
        }
    }

    // 2. Старые плоские имена в librarycache
    let flat_candidates = [
        cache_dir.join(format!("{app_id}_library_600x900.jpg")),
        cache_dir.join(format!("{app_id}_header.jpg")),
    ];
    if let Some(found) = flat_candidates.into_iter().find(|p| p.is_file()) {
        return Some(found.to_string_lossy().into_owned());
    }

    // 3. Запасной вариант — header-баннеры (игнорируя logo.png и hero)
    for dir in &dirs {
        for name in fallback_names {
            let candidate = dir.join(name);
            if candidate.is_file() {
                return Some(candidate.to_string_lossy().into_owned());
            }
        }
    }

    None
}

fn is_steam_tool(app_id: &str, name: &str) -> bool {
    let lower = name.to_lowercase();
    app_id == "228980"
        || lower.starts_with("proton ")
        || lower.starts_with("steam linux runtime")
        || lower.contains("redistributable")
}

#[tauri::command]
async fn get_steam_games() -> Result<Vec<Game>, String> {
    let mut games = Vec::new();
    let mut seen_app_ids = HashSet::new();

    for root in find_steam_roots() {
        for lib in get_steam_library_paths(&root) {
            let steamapps = lib.join("steamapps");
            let Ok(entries) = fs::read_dir(&steamapps) else {
                continue;
            };

            for entry in entries.flatten() {
                let path = entry.path();
                let Some(file_name) = path.file_name().and_then(|n| n.to_str()) else {
                    continue;
                };

                if !file_name.starts_with("appmanifest_") || !file_name.ends_with(".acf") {
                    continue;
                }

                let Ok(content) = fs::read_to_string(&path) else {
                    continue;
                };

                let mut app_id = String::new();
                let mut title = String::new();
                let mut install_dir = String::new();
                let mut size: Option<u64> = None;
                let mut last_played: Option<u64> = None;

                for line in content.lines() {
                    if let Some((key, val)) = parse_kv_line(line) {
                        match key.as_str() {
                            "appid" => app_id = val,
                            "name" => title = val,
                            "installdir" => install_dir = val,
                            "SizeOnDisk" => size = val.parse::<u64>().ok(),
                            "LastPlayed" => {
                                let ts = val.parse::<u64>().unwrap_or(0);
                                if ts > 0 {
                                    last_played = Some(ts);
                                }
                            }
                            _ => {}
                        }
                    }
                }

                if app_id.is_empty() || title.is_empty() || is_steam_tool(&app_id, &title) {
                    continue;
                }

                if !seen_app_ids.insert(app_id.clone()) {
                    continue;
                }

                let full_install_path = steamapps
                    .join("common")
                    .join(&install_dir)
                    .to_string_lossy()
                    .into_owned();

                let cover = find_steam_cover(&root, &app_id);

                games.push(Game {
                    id: format!("steam_{}", app_id),
                    title,
                    executable_path: full_install_path,
                    cover,
                    installed: true,
                    source: Some("steam".to_string()),
                    external_id: Some(app_id),
                    size,
                    last_played,
                });
            }
        }
    }

    Ok(games)
}

#[tauri::command]
async fn get_compatibility_layers() -> Result<Vec<CompatibilityLayer>, String> {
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

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            get_compatibility_layers,
            get_library_games,
            get_steam_games,
            heroic::get_heroic_games,
        ])
        .setup(|app| {
            let quit_item = MenuItem::with_id(app, "quit", "Выход из лаунчера", true, None::<&str>)?;
            let show_item = MenuItem::with_id(app, "show", "Открыть лаунчер", true, None::<&str>)?;
            let tray_menu = Menu::with_items(app, &[&show_item, &quit_item])?;

            let _tray = tauri::tray::TrayIconBuilder::new()
                .icon(app.default_window_icon().unwrap().clone())
                .menu(&tray_menu)
                .show_menu_on_left_click(false)
                .on_menu_event(move |app, event| match event.id.as_ref() {
                    "quit" => {
                        app.exit(0);
                    }
                    "show" => {
                        if let Some(window) = app.get_webview_window("main") {
                            let _ = window.unminimize();
                            let _ = window.show();
                            let _ = window.set_focus();
                        }
                    }
                    _ => {}
                })
                .on_tray_icon_event(|tray, event| {
                    if let tauri::tray::TrayIconEvent::Click {
                        button: tauri::tray::MouseButton::Left,
                        ..
                    } = event
                    {
                        let app = tray.app_handle();
                        if let Some(window) = app.get_webview_window("main") {
                            let is_visible = window.is_visible().unwrap_or(true);
                            if is_visible {
                                let _ = window.hide();
                            } else {
                                let _ = window.show();
                                let _ = window.set_focus();
                            }
                        }
                    }
                })
                .build(app)?;

            if let Some(window) = app.get_webview_window("main") {
                let window_clone = window.clone();
                window.on_window_event(move |event| {
                    if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                        api.prevent_close();
                        let _ = window_clone.hide();
                    }
                });
            }

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}