use crate::models::Game;
use std::fs;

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
                Err(e) => {
                    return Err(format!("Не удалось прочитать папку библиотеки: {}", e));
                }
            }
        }
    }

    Ok(games)
}