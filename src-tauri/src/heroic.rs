use crate::models::Game;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Deserialize)]
struct HeroicInstalledFile {
    installed: Vec<HeroicInstalledItem>,
}

#[derive(Debug, Deserialize)]
struct HeroicInstalledItem {
    #[serde(default, alias = "appName")]
    app_name: String,
    #[serde(default)]
    executable: String,
    #[serde(default, alias = "installPath")]
    install_path: String,
    #[serde(default, alias = "isDlc")]
    is_dlc: bool,
    #[serde(default)]
    title: Option<String>,
}

#[derive(Debug, Deserialize, Default)]
struct GogLibraryFile {
    #[serde(default)]
    games: Vec<GogLibraryGame>,
}

#[derive(Debug, Deserialize, Default)]
struct GogLibraryGame {
    #[serde(default, alias = "appName")]
    app_name: String,
    #[serde(default)]
    title: Option<String>,
    #[serde(default, alias = "artSquare")]
    art_square: Option<String>,
    #[serde(default, alias = "artCover")]
    art_cover: Option<String>,
    #[serde(default, alias = "artBackground")]
    art_background: Option<String>,
}

fn heroic_config_roots() -> Vec<PathBuf> {
    let Some(home_path) = dirs::home_dir() else {
        return Vec::new();
    };

    let candidates = [
        home_path.join(".var/app/com.heroicgameslauncher.hgl/config/heroic"),
        home_path.join(".config/heroic"),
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

fn title_from_install_path(install_path: &str) -> String {
    Path::new(install_path)
        .file_name()
        .and_then(|n| n.to_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("Unknown Heroic Game")
        .to_string()
}

fn sha256_hex(input: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(input.as_bytes());
    format!("{:x}", hasher.finalize())
}

fn load_gog_meta(store_cache_dir: &Path) -> HashMap<String, GogLibraryGame> {
    let mut map = HashMap::new();
    let path = store_cache_dir.join("gog_library.json");
    let Ok(content) = fs::read_to_string(&path) else {
        return map;
    };

    if let Ok(parsed) = serde_json::from_str::<GogLibraryFile>(&content) {
        for game in parsed.games {
            if !game.app_name.trim().is_empty() {
                map.insert(game.app_name.trim().to_string(), game);
            }
        }
    } else if let Ok(list) = serde_json::from_str::<Vec<GogLibraryGame>>(&content) {
        for game in list {
            if !game.app_name.trim().is_empty() {
                map.insert(game.app_name.trim().to_string(), game);
            }
        }
    }

    map
}

fn resolve_heroic_cover(heroic_root: &Path, meta: Option<&GogLibraryGame>) -> Option<String> {
    let meta = meta?;
    let cache_dir = heroic_root.join("images-cache");

    let candidates = [
        meta.art_square.as_deref(),
        meta.art_cover.as_deref(),
        meta.art_background.as_deref(),
    ];

    // 1. Сначала ищем локально закэшированный файл по SHA-256 от URL
    for raw_url in candidates.into_iter().flatten() {
        let url = raw_url.trim();
        if url.is_empty() {
            continue;
        }
        let hash = sha256_hex(url);
        let cached_file = cache_dir.join(&hash);
        if cached_file.is_file() {
            return Some(cached_file.to_string_lossy().into_owned());
        }
    }

    // 2. Если в images-cache нужного хэша нет — отдаём сам URL обложки
    candidates
        .into_iter()
        .flatten()
        .map(str::trim)
        .find(|u| !u.is_empty())
        .map(ToOwned::to_owned)
}

fn parse_installed_items(content: &str) -> Result<Vec<HeroicInstalledItem>, serde_json::Error> {
    if let Ok(data) = serde_json::from_str::<HeroicInstalledFile>(content) {
        return Ok(data.installed);
    }

    if let Ok(map) = serde_json::from_str::<HashMap<String, HeroicInstalledItem>>(content) {
        let items = map
            .into_iter()
            .map(|(key, mut item)| {
                if item.app_name.trim().is_empty() {
                    item.app_name = key;
                }
                item
            })
            .collect();
        return Ok(items);
    }

    serde_json::from_str::<Vec<HeroicInstalledItem>>(content)
}

fn parse_installed_json(
    json_path: &Path,
    heroic_root: &Path,
    store_label: &str,
    gog_meta: &HashMap<String, GogLibraryGame>,
    seen_ids: &mut HashSet<String>,
    out: &mut Vec<Game>,
) {
    if !json_path.exists() {
        return;
    }

    let Ok(content) = fs::read_to_string(json_path) else {
        eprintln!("[heroic] failed to read {:?}", json_path);
        return;
    };

    let items = match parse_installed_items(&content) {
        Ok(data) => data,
        Err(err) => {
            eprintln!("[heroic] failed to parse {:?}: {}", json_path, err);
            return;
        }
    };

    for item in items {
        let install_path = item.install_path.trim();
        if item.is_dlc || install_path.is_empty() {
            continue;
        }

        let app_name = item.app_name.trim();
        let meta = if store_label == "gog" && !app_name.is_empty() {
            gog_meta.get(app_name)
        } else {
            None
        };

        let title = item
            .title
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .or_else(|| {
                meta.and_then(|m| m.title.as_deref())
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
            })
            .map(ToOwned::to_owned)
            .unwrap_or_else(|| title_from_install_path(install_path));

        let cover = resolve_heroic_cover(heroic_root, meta);

        let executable = item.executable.trim();
        let executable_path = if executable.is_empty() {
            install_path.to_string()
        } else {
            Path::new(install_path)
                .join(executable)
                .to_string_lossy()
                .into_owned()
        };

        let id = format!("heroic_{}_{}", store_label, app_name);
        if !app_name.is_empty() && !seen_ids.insert(id.clone()) {
            continue;
        }

        out.push(Game {
            id,
            title,
            executable_path,
            installed: true,
            external_id: if app_name.is_empty() {
                None
            } else {
                Some(app_name.to_string())
            },
            size: None,
            last_played: None,
            play_time_seconds: None,
            source: Some(format!("Heroic ({store_label})")),
            cover,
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

#[tauri::command]
pub async fn get_heroic_games() -> Result<Vec<Game>, String> {
    let mut games = Vec::new();
    let mut seen_ids = HashSet::new();

    for root in heroic_config_roots() {
        let gog_meta = load_gog_meta(&root.join("store_cache"));

        parse_installed_json(
            &root.join("gog_store/installed.json"),
            &root,
            "gog",
            &gog_meta,
            &mut seen_ids,
            &mut games,
        );
        parse_installed_json(
            &root.join("legendaryConfig/legendary/installed.json"),
            &root,
            "epic",
            &gog_meta,
            &mut seen_ids,
            &mut games,
        );
    }

    Ok(games)
}