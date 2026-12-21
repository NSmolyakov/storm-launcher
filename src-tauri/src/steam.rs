use crate::models::Game;
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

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
                    if lib_path.exists() {
                        let canonical_lib = fs::canonicalize(&lib_path).unwrap_or(lib_path);
                        if !paths.contains(&canonical_lib) {
                            paths.push(canonical_lib);
                        }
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

    for dir in &dirs {
        for name in preferred_names {
            let candidate = dir.join(name);
            if candidate.is_file() {
                return Some(candidate.to_string_lossy().into_owned());
            }
        }
    }

    let flat_candidates = [
        cache_dir.join(format!("{app_id}_library_600x900.jpg")),
        cache_dir.join(format!("{app_id}_header.jpg")),
    ];
    if let Some(found) = flat_candidates.into_iter().find(|p| p.is_file()) {
        return Some(found.to_string_lossy().into_owned());
    }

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
pub async fn get_steam_games() -> Result<Vec<Game>, String> {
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

    Ok(games)
}