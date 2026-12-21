use crate::models::Game;
use std::fs;
use std::io::ErrorKind;
use std::path::Path;
use std::process::Command;
use tauri::{AppHandle, Manager};

const POSSIBLE_COVER_NAMES: [&str; 7] = [
    "cover.jpg",
    "cover.png",
    "cover.webp",
    "poster.jpg",
    "poster.png",
    "poster.webp",
    "icon.png",
];

fn find_cover_in_dir(dir: &Path) -> Option<String> {
    for cover_name in POSSIBLE_COVER_NAMES {
        let cover_path = dir.join(cover_name);
        if cover_path.exists() && cover_path.is_file() {
            return Some(cover_path.to_string_lossy().into_owned());
        }
    }
    None
}

fn run_zenity_file_picker(
    title: &str,
    filters: &[&str],
    initial_dir: Option<&Path>,
) -> Result<Option<String>, String> {
    let mut cmd = Command::new("zenity");
    cmd.arg("--file-selection").arg(format!("--title={title}"));
    if let Some(dir) = initial_dir {
        let mut dir_str = dir.to_string_lossy().into_owned();
        if !dir_str.ends_with('/') {
            dir_str.push('/');
        }
        cmd.arg(format!("--filename={dir_str}"));
    }
    for filter in filters {
        cmd.arg(format!("--file-filter={filter}"));
    }

    match cmd.output() {
        Ok(output) => {
            if output.status.success() {
                let selected = String::from_utf8_lossy(&output.stdout).trim().to_string();
                if selected.is_empty() {
                    Ok(None)
                } else {
                    Ok(Some(selected))
                }
            } else {
                Ok(None)
            }
        }
        Err(err) if err.kind() == ErrorKind::NotFound => Err("zenity_not_found".to_string()),
        Err(err) => Err(format!("Не удалось открыть системный диалог: {err}")),
    }
}

fn run_kdialog_file_picker(
    title: &str,
    filter: &str,
    initial_dir: Option<&Path>,
) -> Result<Option<String>, String> {
    let start_arg = initial_dir
        .map(|d| d.to_string_lossy().into_owned())
        .unwrap_or_default();
    let mut cmd = Command::new("kdialog");
    cmd.arg("--title")
        .arg(title)
        .arg("--getopenfilename")
        .arg(start_arg);
    if !filter.is_empty() {
        cmd.arg(filter);
    }

    match cmd.output() {
        Ok(output) => {
            if output.status.success() {
                let selected = String::from_utf8_lossy(&output.stdout).trim().to_string();
                if selected.is_empty() {
                    Ok(None)
                } else {
                    Ok(Some(selected))
                }
            } else {
                Ok(None)
            }
        }
        Err(err) => Err(format!("Системный диалог выбора файла недоступен: {err}")),
    }
}

#[tauri::command]
pub async fn get_library_games() -> Result<Vec<Game>, String> {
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
                                let cover = find_cover_in_dir(&path);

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
                                    play_time_seconds: None,
                                    platform: None,
                                    compatibility_layer: None,
                                    launch_args: None,
                                    description: None,
                                    install_status: Some("installed".to_string()),
                                    installer_path: None,
                                    discovered_exes: None,
                                });
                            }
                        }
                    }
                }
                Err(e) => {
                    return Err(format!("Не удалось прочитать папку библиотеки: {}", e));
                }
            }
        }
    }

    Ok(games)
}

#[tauri::command]
pub async fn pick_game_file(prefix_game_id: Option<String>) -> Result<Option<String>, String> {
    let initial_dir = prefix_game_id
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .and_then(|game_id| {
            let root = crate::launcher::storm_prefixes_root().ok()?;
            let sanitized = crate::launcher::sanitize_game_id(game_id);
            let pfx_dir = root.join(&sanitized).join("pfx");
            let drive_c = pfx_dir.join("drive_c");
            if drive_c.is_dir() {
                Some(drive_c)
            } else if pfx_dir.is_dir() {
                Some(pfx_dir)
            } else {
                None
            }
        });

    tauri::async_runtime::spawn_blocking(move || {
        let zenity_filters = [
            "Все файлы | *",
            "Исполняемые файлы | *.exe *.msi *.bat *.sh *.AppImage *.bin *.x86_64",
        ];
        match run_zenity_file_picker(
            "Выберите файл игры",
            &zenity_filters,
            initial_dir.as_deref(),
        ) {
            Ok(result) => Ok(result),
            Err(err) if err == "zenity_not_found" => {
                run_kdialog_file_picker("Выберите файл игры", "", initial_dir.as_deref())
            }
            Err(err) => Err(err),
        }
    })
    .await
    .map_err(|e| format!("Ошибка фонового диалога: {e}"))?
}

#[tauri::command]
pub async fn pick_cover_image(app: AppHandle) -> Result<Option<String>, String> {
    let selected = tauri::async_runtime::spawn_blocking(|| {
        let zenity_filters = [
            "Изображения | *.png *.jpg *.jpeg *.webp *.PNG *.JPG *.JPEG *.WEBP",
        ];
        match run_zenity_file_picker("Выберите обложку игры", &zenity_filters, None) {
            Ok(result) => Ok(result),
            Err(err) if err == "zenity_not_found" => run_kdialog_file_picker(
                "Выберите обложку игры",
                "*.png *.jpg *.jpeg *.webp|Images",
                None,
            ),
            Err(err) => Err(err),
        }
    })
    .await
    .map_err(|e| format!("Ошибка фонового диалога: {e}"))??;

    if let Some(ref path) = selected {
        let _ = app.asset_protocol_scope().allow_file(path);
    }

    Ok(selected)
}

#[tauri::command]
pub async fn find_local_cover(app: AppHandle, game_path: String) -> Result<Option<String>, String> {
    let trimmed = game_path.trim();
    if trimmed.is_empty() {
        return Ok(None);
    }

    let path = Path::new(trimmed);
    let target_dir = if path.is_dir() {
        Some(path)
    } else {
        path.parent()
    };

    let Some(dir) = target_dir else {
        return Ok(None);
    };

    let cover = find_cover_in_dir(dir);
    if let Some(ref cover_path) = cover {
        let _ = app.asset_protocol_scope().allow_file(cover_path);
    }

    Ok(cover)
}

#[tauri::command]
pub async fn allow_asset_files(app: AppHandle, paths: Vec<String>) -> Result<(), String> {
    let scope = app.asset_protocol_scope();
    for raw in paths {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            continue;
        }
        let path = Path::new(trimmed);
        if path.is_file() {
            let _ = scope.allow_file(path);
        }
    }
    Ok(())
}

#[derive(Clone, Default, serde::Serialize, serde::Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct GameStatistics {
    #[serde(rename = "play_time_seconds")]
    pub play_time_seconds: u64,
    pub last_played: Option<u64>,
}

static STATISTICS_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn statistics_path(app: &AppHandle) -> Result<std::path::PathBuf, String> {
    Ok(app.path().app_data_dir().map_err(|e| e.to_string())?.join("game-statistics.json"))
}

fn read_statistics(path: &Path) -> Result<std::collections::HashMap<String, GameStatistics>, String> {
    match fs::read(path) {
        Ok(bytes) => serde_json::from_slice(&bytes).map_err(|e| e.to_string()),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(Default::default()),
        Err(e) => Err(e.to_string()),
    }
}

#[tauri::command]
pub fn get_game_statistics(app: AppHandle) -> Result<std::collections::HashMap<String, GameStatistics>, String> {
    let _guard = STATISTICS_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    read_statistics(&statistics_path(&app)?)
}

pub fn update_statistics(app: &AppHandle, id: &str, update: impl FnOnce(&mut GameStatistics)) -> Result<(), String> {
    let _guard = STATISTICS_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let path = statistics_path(app)?;
    let mut stats = read_statistics(&path)?;
    update(stats.entry(id.to_string()).or_default());
    fs::create_dir_all(path.parent().ok_or("Missing statistics directory")?).map_err(|e| e.to_string())?;
    let temp = path.with_extension("tmp");
    fs::write(&temp, serde_json::to_vec(&stats).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
    fs::rename(temp, path).map_err(|e| e.to_string())
}

impl GameStatistics {
    pub fn add_session(&mut self, seconds: u64) {
        self.play_time_seconds = self.play_time_seconds.saturating_add(seconds);
    }
}

#[cfg(test)]
mod statistics_tests {
    use super::*;
    #[test]
    fn accumulates_sessions() {
        let mut stats = GameStatistics::default();
        stats.add_session(65);
        stats.add_session(35);
        assert_eq!(stats.play_time_seconds, 100);
    }
}
