use std::fs;
use std::path::Path;
use tauri::{
    menu::{Menu, MenuItem},
    Manager,
};
use serde::Serialize;

#[derive(Serialize, Clone, Debug)]
pub struct Game {
    pub id: String,
    pub title: String,
    pub executable_path: String,
    pub cover: Option<String>,
    pub installed: bool,
}


#[derive(Serialize, Clone, Debug)]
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
                    for entry in entries {
                        if let Ok(entry) = entry {
                            let path = entry.path();
                            if path.is_dir() {
                                if let Some(dir_name) = path.file_name().and_then(|n| n.to_str()) {
                                    let id = dir_name.to_string();
                                    let title = dir_name.to_string();
                                    let executable_path = path.to_string_lossy().into_owned();

                                    // --- Ищем обложку внутри папки игры ---
                                    let mut cover = None;
                                    let possible_covers = ["cover.jpg", "cover.png", "poster.jpg", "poster.png", "icon.png"];

                                    for cover_name in &possible_covers {
                                        let cover_path = path.join(cover_name);
                                        if cover_path.exists() && cover_path.is_file() {
                                            // Конвертируем локальный путь в URL, который поймет WebView (Tauri asset protocol)
                                            // Или можно передать абсолютную строку пути, если Tauri настроен
                                            let path_str = cover_path.to_string_lossy().into_owned();
                                            // Для Tauri v2 конвертируем путь в asset URL:
                                            cover = Some(format!("asset://localhost{}", path_str));
                                            break;
                                        }
                                    }

                                    games.push(Game {
                                        id,
                                        title,
                                        executable_path,
                                        cover,
                                        installed: true,
                                    });
                                }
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

#[tauri::command]
async fn get_compatibility_layers() -> Result<Vec<CompatibilityLayer>, String> {
    let mut layers = Vec::new();

    if let Some(home_dir) = dirs::home_dir() {
        // 1. Пути для кастомных слоев (compatibilitytools.d)
        let custom_tools_paths = vec![
            home_dir.join(".local/share/Steam/compatibilitytools.d"),
            home_dir.join(".var/app/com.valvesoftware.Steam/.local/share/Steam/compatibilitytools.d"),
            // Путь, куда ProtonUp-Qt часто ставит слои для Flatpak-приложений
            home_dir.join(".var/app/net.nkutchka.ProtonUpQt/config/ProtonUp-Qt/compatibilitytools.d"),
        ];

        // 2. Пути к стандартным библиотекам Steam (где лежат официальные Proton от Valve)
        let steam_common_paths = vec![
            home_dir.join(".local/share/Steam/steamapps/common"),
            home_dir.join(".var/app/com.valvesoftware.Steam/.local/share/Steam/steamapps/common"),
        ];

        // Сканируем кастомные инструменты
        for path in custom_tools_paths {
            scan_directory_for_proton(&path, &mut layers, "Кастомный (Сетевой/GE)");
        }

        // Сканируем официальные папки steamapps/common на предмет папок, начинающихся с "Proton"
        for path in steam_common_paths {
            scan_steam_common_for_proton(&path, &mut layers);
        }
    }

    // Если всё ещё пусто, оставляем заглушку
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

// Вспомогательная функция для папок compatibilitytools.d
fn scan_directory_for_proton(dir: &Path, layers: &mut Vec<CompatibilityLayer>, info_tag: &str) {
    if dir.exists() && dir.is_dir() {
        if let Ok(entries) = fs::read_dir(dir) {
            for entry in entries {
                if let Ok(entry) = entry {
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
}

// Вспомогательная функция для официальных Proton в steamapps/common
fn scan_steam_common_for_proton(dir: &Path, layers: &mut Vec<CompatibilityLayer>) {
    if dir.exists() && dir.is_dir() {
        if let Ok(entries) = fs::read_dir(dir) {
            for entry in entries {
                if let Ok(entry) = entry {
                    let path = entry.path();
                    if path.is_dir() {
                        if let Some(dir_name) = path.file_name().and_then(|n| n.to_str()) {
                            // Официальные папки обычно называются вроде "Proton 9.0", "Proton Experimental" и т.д.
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
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            get_compatibility_layers,
            get_library_games
        ])
        .setup(|app| {
            let quit_item = MenuItem::with_id(app, "quit", "Выход из лаунчера", true, None::<&str>)?;
            let show_item = MenuItem::with_id(app, "show", "Открыть лаунчер", true, None::<&str>)?;
            let tray_menu = Menu::with_items(app, &[&show_item, &quit_item])?;

            let _tray = tauri::tray::TrayIconBuilder::new()
                .icon(app.default_window_icon().unwrap().clone())
                .menu(&tray_menu)
                .show_menu_on_left_click(false)
                .on_menu_event(move |app, event| {
                    match event.id.as_ref() {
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
                    }
                })
                .on_tray_icon_event(|tray, event| {
                    if let tauri::tray::TrayIconEvent::Click { button: tauri::tray::MouseButton::Left, .. } = event {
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