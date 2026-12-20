use crate::models::{
    CompatibilityLayer, CompatibilityLayerSource, RemoteCompatibilityLayer,
};
use flate2::read::GzDecoder;
use futures_util::StreamExt;
use lzma_rust2::XzReader;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::fs::{self, File};
use std::io::BufReader;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tar::Archive;
use tauri::{AppHandle, Emitter, State};
use tokio::io::AsyncWriteExt;
use tokio::sync::Notify;

const USER_AGENT: &str = "Storm-Launcher/0.0.1";
const GE_RELEASES_URL: &str =
    "https://api.github.com/repos/GloriousEggroll/proton-ge-custom/releases?per_page=15";
const CACHYOS_RELEASES_URL: &str =
    "https://api.github.com/repos/CachyOS/proton-cachyos/releases?per_page=15";
const WINELAND_RELEASES_URL: &str =
    "https://api.github.com/repos/nanomatters/proton-salkim/releases?per_page=15";
const LAYER_META_FILE: &str = ".storm-layer.json";

#[derive(Default)]
pub struct DownloadManagerState {
    tasks: Mutex<HashMap<String, Arc<DownloadControl>>>,
}

struct DownloadControl {
    paused: AtomicBool,
    cancelled: AtomicBool,
    notify: Notify,
}

impl DownloadControl {
    fn new() -> Self {
        Self {
            paused: AtomicBool::new(false),
            cancelled: AtomicBool::new(false),
            notify: Notify::new(),
        }
    }
}

#[derive(Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct DownloadLayerRequest {
    pub id: String,
    pub title: String,
    pub url: String,
    pub file_name: String,
    pub size_bytes: Option<u64>,
    pub version: Option<String>,
    pub family: Option<String>,
    pub date_label: Option<String>,
    pub size_label: Option<String>,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
struct DownloadProgressEvent {
    id: String,
    progress: u8,
    status: String,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
struct DownloadCompletedEvent {
    id: String,
    progress: u8,
    status: String,
    target_path: String,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
struct DownloadErrorEvent {
    id: String,
    progress: u8,
    status: String,
    error: String,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
struct StormLayerMetadata {
    name: String,
    version: Option<String>,
    family: Option<String>,
    date_label: Option<String>,
    size_label: Option<String>,
}

#[derive(Deserialize, Debug)]
struct GitHubRelease {
    #[serde(default)]
    tag_name: String,
    #[serde(default)]
    name: Option<String>,
    #[serde(default)]
    published_at: Option<String>,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    assets: Vec<GitHubAsset>,
}

#[derive(Deserialize, Debug)]
struct GitHubAsset {
    #[serde(default)]
    name: String,
    #[serde(default)]
    browser_download_url: String,
    #[serde(default)]
    size: u64,
}

fn storm_compatibility_tools_dir() -> Result<PathBuf, String> {
    let home_dir = dirs::home_dir()
        .ok_or_else(|| "Не удалось определить домашнюю директорию пользователя".to_string())?;
    Ok(home_dir.join("Storm Launcher").join("CompatibilityTools"))
}

fn host_arch() -> &'static str {
    std::env::consts::ARCH
}

fn contains_arm64_marker(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    lower.contains("aarch64") || lower.contains("arm64")
}

fn contains_x86_64_marker(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    lower.contains("x86_64") || lower.contains("amd64")
}

fn is_name_compatible_with_arch(name: &str, arch: &str) -> bool {
    match arch {
        "x86_64" => !contains_arm64_marker(name),
        "aarch64" => !contains_x86_64_marker(name),
        _ => true,
    }
}

fn is_proton_directory(path: &Path) -> bool {
    path.join("proton").exists()
        || path.join("version.json").exists()
        || path.join("compatibilitytool.vdf").exists()
        || path.join("version").exists()
}

fn format_layer_name(dir_name: &str) -> String {
    if dir_name.to_ascii_lowercase().contains("proton") {
        dir_name.to_string()
    } else {
        format!("Proton ({dir_name})")
    }
}

fn read_storm_layer_metadata(dir: &Path) -> Option<StormLayerMetadata> {
    let meta_path = dir.join(LAYER_META_FILE);
    let content = fs::read_to_string(meta_path).ok()?;
    serde_json::from_str::<StormLayerMetadata>(&content).ok()
}

fn clean_optional_label(value: Option<&str>) -> Option<String> {
    value
        .map(str::trim)
        .filter(|s| !s.is_empty() && *s != "—")
        .map(ToString::to_string)
}

fn infer_layer_family(name: &str, dir_name: &str, meta_family: Option<&str>) -> Option<String> {
    if let Some(family) = meta_family.map(str::trim).filter(|s| !s.is_empty()) {
        return Some(family.to_ascii_lowercase());
    }
    let haystack = format!("{name} {dir_name}").to_ascii_lowercase();
    if haystack.contains("wineland") || haystack.contains("salkim") {
        Some("wineland".to_string())
    } else if haystack.contains("cachy") {
        Some("cachyos".to_string())
    } else if haystack.contains("ge-proton") || haystack.contains("proton-ge") {
        Some("ge".to_string())
    } else {
        None
    }
}

fn is_experimental_layer(family: Option<&str>, name: &str, dir_name: &str) -> bool {
    if matches!(family, Some("wineland")) {
        return true;
    }
    let haystack = format!("{name} {dir_name}").to_ascii_lowercase();
    haystack.contains("wineland") || haystack.contains("salkim")
}

fn source_prefix(source: &CompatibilityLayerSource) -> &'static str {
    match source {
        CompatibilityLayerSource::Storm => "storm",
        CompatibilityLayerSource::Steam => "steam",
        CompatibilityLayerSource::Heroic => "heroic",
        CompatibilityLayerSource::System => "system",
    }
}

fn scan_directory_for_proton(
    dir: &Path,
    layers: &mut Vec<CompatibilityLayer>,
    seen_paths: &mut HashSet<PathBuf>,
    seen_ids: &mut HashSet<String>,
    source: CompatibilityLayerSource,
    default_info: &str,
    canonical_storm_root: Option<&Path>,
) {
    if !dir.exists() || !dir.is_dir() {
        return;
    }

    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };

    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }

        let Some(dir_name) = path.file_name().and_then(|n| n.to_str()) else {
            continue;
        };

        if dir_name.starts_with('.')
            || !is_name_compatible_with_arch(dir_name, host_arch())
            || !is_proton_directory(&path)
        {
            continue;
        }

        let storm_meta = if matches!(source, CompatibilityLayerSource::Storm) {
            read_storm_layer_metadata(&path)
        } else {
            None
        };

        if storm_meta
            .as_ref()
            .is_some_and(|m| !is_name_compatible_with_arch(&m.name, host_arch()))
        {
            continue;
        }

        let canonical = fs::canonicalize(&path).unwrap_or_else(|_| path.clone());
        if !seen_paths.insert(canonical.clone()) {
            continue;
        }

        let removable = matches!(source, CompatibilityLayerSource::Storm)
            && canonical_storm_root.is_some_and(|root| canonical.starts_with(root));

        let mut id = format!("{}:{dir_name}", source_prefix(&source));
        if !seen_ids.insert(id.clone()) {
            let mut suffix = 2usize;
            while !seen_ids.insert(format!("{id}-{suffix}")) {
                suffix += 1;
            }
            id = format!("{id}-{suffix}");
        }

        let name = storm_meta
            .as_ref()
            .map(|m| m.name.trim())
            .filter(|n| !n.is_empty())
            .map(ToString::to_string)
            .unwrap_or_else(|| format_layer_name(dir_name));

        let date_label = storm_meta
            .as_ref()
            .and_then(|m| clean_optional_label(m.date_label.as_deref()));
        let size_label = storm_meta
            .as_ref()
            .and_then(|m| clean_optional_label(m.size_label.as_deref()));

        let info = {
            let parts: Vec<&str> = [date_label.as_deref(), size_label.as_deref()]
                .into_iter()
                .flatten()
                .collect();
            if parts.is_empty() {
                default_info.to_string()
            } else {
                parts.join(" | ")
            }
        };

        let version = storm_meta
            .as_ref()
            .and_then(|m| m.version.clone());
        let family = infer_layer_family(
            &name,
            dir_name,
            storm_meta.as_ref().and_then(|m| m.family.as_deref()),
        );
        let experimental = is_experimental_layer(family.as_deref(), &name, dir_name);

        layers.push(CompatibilityLayer {
            id,
            name,
            info,
            path: canonical.to_string_lossy().into_owned(),
            source: source.clone(),
            is_default: false,
            installed: true,
            removable,
            version,
            family,
            date_label,
            size_label,
            experimental,
        });
    }
}

fn scan_steam_common_for_proton(
    dir: &Path,
    layers: &mut Vec<CompatibilityLayer>,
    seen_paths: &mut HashSet<PathBuf>,
    seen_ids: &mut HashSet<String>,
) {
    if !dir.exists() || !dir.is_dir() {
        return;
    }

    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };

    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }

        let Some(dir_name) = path.file_name().and_then(|n| n.to_str()) else {
            continue;
        };

        if !(dir_name.starts_with("Proton") || dir_name.starts_with("proton")) {
            continue;
        }

        if !is_name_compatible_with_arch(dir_name, host_arch()) {
            continue;
        }

        if !path.join("proton").exists() {
            continue;
        }

        let canonical = fs::canonicalize(&path).unwrap_or_else(|_| path.clone());
        if !seen_paths.insert(canonical.clone()) {
            continue;
        }

        let mut id = format!("steam:{dir_name}");
        if !seen_ids.insert(id.clone()) {
            let mut suffix = 2usize;
            while !seen_ids.insert(format!("{id}-{suffix}")) {
                suffix += 1;
            }
            id = format!("{id}-{suffix}");
        }

        layers.push(CompatibilityLayer {
            id,
            name: dir_name.to_string(),
            info: "Steam".to_string(),
            path: canonical.to_string_lossy().into_owned(),
            source: CompatibilityLayerSource::Steam,
            is_default: false,
            installed: true,
            removable: false,
            version: None,
            family: None,
            date_label: None,
            size_label: None,
            experimental: false,
        });
    }
}

fn collect_installed_layers() -> Vec<CompatibilityLayer> {
    let mut layers = Vec::new();
    let mut seen_paths = HashSet::new();
    let mut seen_ids = HashSet::new();

    if let Ok(storm_dir) = storm_compatibility_tools_dir() {
        let canonical_storm = fs::canonicalize(&storm_dir).ok();
        if let Some(ref storm_root) = canonical_storm {
            scan_directory_for_proton(
                storm_root,
                &mut layers,
                &mut seen_paths,
                &mut seen_ids,
                CompatibilityLayerSource::Storm,
                "Storm Launcher",
                Some(storm_root),
            );
        }
    }

    if let Some(home_dir) = dirs::home_dir() {
        let steam_tools_paths = [
            home_dir.join(".local/share/Steam/compatibilitytools.d"),
            home_dir.join(".var/app/com.valvesoftware.Steam/.local/share/Steam/compatibilitytools.d"),
        ];

        let system_tools_paths = [
            home_dir.join(".var/app/net.nkutchka.ProtonUpQt/config/ProtonUp-Qt/compatibilitytools.d"),
        ];

        let heroic_tools_paths = [
            home_dir.join(".config/heroic/tools/proton"),
            home_dir.join(".var/app/com.heroicgameslauncher.hgl/config/heroic/tools/proton"),
        ];

        let steam_common_paths = [
            home_dir.join(".local/share/Steam/steamapps/common"),
            home_dir.join(".var/app/com.valvesoftware.Steam/.local/share/Steam/steamapps/common"),
        ];

        for path in steam_tools_paths {
            scan_directory_for_proton(
                &path,
                &mut layers,
                &mut seen_paths,
                &mut seen_ids,
                CompatibilityLayerSource::Steam,
                "Steam",
                None,
            );
        }

        for path in heroic_tools_paths {
            scan_directory_for_proton(
                &path,
                &mut layers,
                &mut seen_paths,
                &mut seen_ids,
                CompatibilityLayerSource::Heroic,
                "Heroic",
                None,
            );
        }

        for path in system_tools_paths {
            scan_directory_for_proton(
                &path,
                &mut layers,
                &mut seen_paths,
                &mut seen_ids,
                CompatibilityLayerSource::System,
                "Система",
                None,
            );
        }

        for path in steam_common_paths {
            scan_steam_common_for_proton(&path, &mut layers, &mut seen_paths, &mut seen_ids);
        }
    }

    if layers.is_empty() {
        layers.push(CompatibilityLayer {
            id: "system-default-proton".into(),
            name: "Proton (Системный по умолчанию)".into(),
            info: "Встроенный рантайм".into(),
            path: String::new(),
            source: CompatibilityLayerSource::System,
            is_default: true,
            installed: true,
            removable: false,
            version: None,
            family: None,
            date_label: None,
            size_label: None,
            experimental: false,
        });
    }

    layers
}

#[tauri::command]
pub async fn get_compatibility_layers() -> Result<Vec<CompatibilityLayer>, String> {
    Ok(collect_installed_layers())
}

#[tauri::command]
pub async fn remove_compatibility_layer(layer_id: String) -> Result<(), String> {
    let trimmed = layer_id.trim();
    if trimmed.is_empty() {
        return Err("Не указан идентификатор слоя совместимости".into());
    }

    if trimmed.starts_with("steam:")
        || trimmed.starts_with("heroic:")
        || trimmed.starts_with("system:")
        || trimmed == "system-default-proton"
    {
        return Err("Удаление внешних и системных слоёв совместимости запрещено".into());
    }

    let folder_name = trimmed.strip_prefix("storm:").unwrap_or(trimmed);
    if folder_name.is_empty()
        || folder_name.starts_with('.')
        || folder_name.contains('/')
        || folder_name.contains('\\')
        || folder_name.contains("..")
    {
        return Err("Некорректный идентификатор слоя совместимости".into());
    }

    let storm_dir = storm_compatibility_tools_dir()?;
    if !storm_dir.exists() {
        return Err("Директория слоёв совместимости Storm не найдена".into());
    }

    let canonical_root = fs::canonicalize(&storm_dir)
        .map_err(|e| format!("Не удалось проверить путь директории Storm: {e}"))?;

    let candidate = canonical_root.join(folder_name);
    let symlink_meta = fs::symlink_metadata(&candidate)
        .map_err(|_| format!("Слой совместимости '{folder_name}' не найден в Storm"))?;

    if symlink_meta.file_type().is_symlink() {
        return Err("Отказ: удаление символических ссылок запрещено".into());
    }

    let canonical_target = fs::canonicalize(&candidate)
        .map_err(|e| format!("Не удалось определить канонический путь слоя: {e}"))?;

    if !canonical_target.starts_with(&canonical_root)
        || canonical_target == canonical_root
        || canonical_target.parent() != Some(canonical_root.as_path())
    {
        return Err("Отказ: путь находится вне директории Storm CompatibilityTools".into());
    }

    fs::remove_dir_all(&canonical_target)
        .map_err(|e| format!("Не удалось удалить слой совместимости: {e}"))?;

    Ok(())
}

fn select_release_asset_for_arch<'a>(
    assets: &'a [GitHubAsset],
    family: &str,
    arch: &str,
) -> Option<&'a GitHubAsset> {
    let archives: Vec<&GitHubAsset> = assets
        .iter()
        .filter(|asset| {
            let lower = asset.name.to_ascii_lowercase();
            (lower.ends_with(".tar.gz") || lower.ends_with(".tar.xz"))
                && !asset.browser_download_url.trim().is_empty()
                && is_name_compatible_with_arch(&asset.name, arch)
        })
        .collect();

    if archives.is_empty() {
        return None;
    }

    match arch {
        "x86_64" => {
            if let Some(asset) = archives.iter().copied().find(|asset| {
                let lower = asset.name.to_ascii_lowercase();
                lower.contains("x86_64") && !lower.contains("x86_64_v")
            }) {
                return Some(asset);
            }

            if let Some(asset) = archives
                .iter()
                .copied()
                .find(|asset| contains_x86_64_marker(&asset.name))
            {
                return Some(asset);
            }

            let _ = family;
            archives.into_iter().next()
        }
        "aarch64" => {
            if let Some(asset) = archives
                .iter()
                .copied()
                .find(|asset| contains_arm64_marker(&asset.name))
            {
                return Some(asset);
            }

            archives.into_iter().next()
        }
        _ => archives.into_iter().next(),
    }
}

fn select_release_asset<'a>(assets: &'a [GitHubAsset], family: &str) -> Option<&'a GitHubAsset> {
    select_release_asset_for_arch(assets, family, host_arch())
}

fn format_github_date(iso: Option<&str>) -> String {
    let Some(raw) = iso.map(str::trim).filter(|s| s.len() >= 10) else {
        return String::new();
    };
    let date_part = &raw[..10];
    let parts: Vec<&str> = date_part.split('-').collect();
    if parts.len() == 3 {
        format!("{}.{}.{}", parts[2], parts[1], parts[0])
    } else {
        date_part.to_string()
    }
}

fn format_size_bytes(bytes: u64) -> String {
    if bytes == 0 {
        return String::new();
    }
    const GB: f64 = 1024.0 * 1024.0 * 1024.0;
    const MB: f64 = 1024.0 * 1024.0;
    if (bytes as f64) >= GB {
        format!("{:.1} GB", (bytes as f64) / GB)
    } else {
        format!("{} MB", ((bytes as f64) / MB).round().max(1.0) as u64)
    }
}

fn strip_archive_extension(file_name: &str) -> &str {
    let lower = file_name.to_ascii_lowercase();
    if lower.ends_with(".tar.gz") {
        &file_name[..file_name.len() - 7]
    } else if lower.ends_with(".tar.xz") {
        &file_name[..file_name.len() - 7]
    } else if lower.ends_with(".tgz") || lower.ends_with(".txz") {
        &file_name[..file_name.len() - 4]
    } else {
        file_name
    }
}

fn is_version_installed(
    installed_layers: &[CompatibilityLayer],
    version: &str,
    file_name: &str,
    release_name: &str,
) -> bool {
    let asset_stem = strip_archive_extension(file_name).to_ascii_lowercase();
    let norm_version = version.trim().to_ascii_lowercase();
    let norm_release = release_name.trim().to_ascii_lowercase();

    installed_layers.iter().any(|layer| {
        let dir_name = Path::new(&layer.path)
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        let layer_name = layer.name.to_ascii_lowercase();
        let storm_meta_version = if matches!(layer.source, CompatibilityLayerSource::Storm) {
            read_storm_layer_metadata(Path::new(&layer.path))
                .and_then(|m| m.version)
                .map(|v| v.to_ascii_lowercase())
        } else {
            None
        };

        if let Some(meta_ver) = storm_meta_version {
            if !norm_version.is_empty() && meta_ver == norm_version {
                return true;
            }
        }

        (!norm_version.is_empty() && (dir_name == norm_version || layer_name == norm_version))
            || (!asset_stem.is_empty() && (dir_name == asset_stem || layer_name == asset_stem))
            || (!norm_release.is_empty() && layer_name == norm_release)
    })
}

async fn fetch_repo_releases(
    client: &reqwest::Client,
    url: &str,
    family: &str,
    installed_layers: &[CompatibilityLayer],
) -> Result<Vec<RemoteCompatibilityLayer>, String> {
    let response = client
        .get(url)
        .header(reqwest::header::USER_AGENT, USER_AGENT)
        .header(reqwest::header::ACCEPT, "application/vnd.github+json")
        .send()
        .await
        .map_err(|e| format!("Ошибка сети при запросе релизов ({family}): {e}"))?;

    if !response.status().is_success() {
        return Err(format!(
            "GitHub API вернул статус {} для {family}",
            response.status()
        ));
    }

    let releases: Vec<GitHubRelease> = response
        .json()
        .await
        .map_err(|e| format!("Ошибка разбора JSON релизов ({family}): {e}"))?;

    let mut result = Vec::new();
    for release in releases {
        if release.draft || release.tag_name.trim().is_empty() {
            continue;
        }

        let Some(asset) = select_release_asset(&release.assets, family) else {
            continue;
        };

        let version = release.tag_name.trim().to_string();
        let raw_name = release
            .name
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .unwrap_or(&version);

        let display_name = if family == "cachyos" && !raw_name.to_ascii_lowercase().contains("proton")
        {
            format!("Proton CachyOS {raw_name}")
        } else if family == "wineland" && !raw_name.to_ascii_lowercase().contains("proton") {
            format!("Proton Wineland {raw_name}")
        } else {
            raw_name.to_string()
        };

        let published_at = release.published_at.clone().unwrap_or_default();
        let date_label = format_github_date(release.published_at.as_deref());
        let size_label = format_size_bytes(asset.size);
        let installed =
            is_version_installed(installed_layers, &version, &asset.name, &display_name);
        let experimental = family == "wineland";

        result.push(RemoteCompatibilityLayer {
            id: format!("remote:{family}:{version}"),
            name: display_name,
            version,
            family: family.to_string(),
            published_at,
            date_label,
            download_url: asset.browser_download_url.clone(),
            file_name: asset.name.clone(),
            size_bytes: asset.size,
            size_label,
            installed,
            experimental,
        });
    }

    Ok(result)
}

#[tauri::command]
pub async fn fetch_remote_compatibility_layers() -> Result<Vec<RemoteCompatibilityLayer>, String> {
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(20))
        .build()
        .map_err(|e| format!("Не удалось создать HTTP-клиент: {e}"))?;

    let installed_layers = collect_installed_layers();

    let (ge_res, cachyos_res, wineland_res) = futures_util::future::join3(
        fetch_repo_releases(&client, GE_RELEASES_URL, "ge", &installed_layers),
        fetch_repo_releases(&client, CACHYOS_RELEASES_URL, "cachyos", &installed_layers),
        fetch_repo_releases(&client, WINELAND_RELEASES_URL, "wineland", &installed_layers),
    )
    .await;

    let mut combined = Vec::new();
    let mut errors = Vec::new();

    match ge_res {
        Ok(items) => combined.extend(items),
        Err(err) => errors.push(err),
    }

    match cachyos_res {
        Ok(items) => combined.extend(items),
        Err(err) => errors.push(err),
    }

    match wineland_res {
        Ok(items) => combined.extend(items),
        Err(err) => errors.push(err),
    }

    if combined.is_empty() && !errors.is_empty() {
        return Err(errors.join("; "));
    }

    combined.sort_by(|a, b| b.published_at.cmp(&a.published_at));
    Ok(combined)
}

fn sanitize_path_component(input: &str, fallback: &str) -> String {
    let cleaned: String = input
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '.' || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect();
    let trimmed = cleaned.trim_matches('.');
    if trimmed.is_empty() {
        fallback.to_string()
    } else {
        trimmed.to_string()
    }
}

fn extract_archive_blocking(
    archive_path: &Path,
    file_name: &str,
    tools_dir: &Path,
    extract_dir: &Path,
    meta: &StormLayerMetadata,
) -> Result<PathBuf, String> {
    if extract_dir.exists() {
        let _ = fs::remove_dir_all(extract_dir);
    }
    fs::create_dir_all(extract_dir)
        .map_err(|e| format!("Не удалось создать временную папку распаковки: {e}"))?;

    let file =
        File::open(archive_path).map_err(|e| format!("Не удалось открыть скачанный архив: {e}"))?;
    let reader = BufReader::new(file);
    let lower = file_name.to_ascii_lowercase();

    let unpack_res = if lower.ends_with(".tar.gz") || lower.ends_with(".tgz") {
        let decoder = GzDecoder::new(reader);
        let mut archive = Archive::new(decoder);
        archive.unpack(extract_dir)
    } else if lower.ends_with(".tar.xz") || lower.ends_with(".txz") {
        let decoder = XzReader::new(reader, true);
        let mut archive = Archive::new(decoder);
        archive.unpack(extract_dir)
    } else {
        let _ = fs::remove_dir_all(extract_dir);
        return Err(format!("Неподдерживаемый формат архива: {file_name}"));
    };

    if let Err(err) = unpack_res {
        let _ = fs::remove_dir_all(extract_dir);
        return Err(format!("Ошибка распаковки архива: {err}"));
    }

    let entries: Vec<PathBuf> = fs::read_dir(extract_dir)
        .map_err(|e| format!("Не удалось прочитать распакованную директорию: {e}"))?
        .filter_map(|e| e.ok().map(|entry| entry.path()))
        .collect();

    let (source_root, folder_name) = if entries.len() == 1 && entries[0].is_dir() {
        let root = entries[0].clone();
        let name = root
            .file_name()
            .and_then(|n| n.to_str())
            .map(|s| sanitize_path_component(s, "proton-layer"))
            .unwrap_or_else(|| "proton-layer".to_string());
        (root, name)
    } else {
        let stem = strip_archive_extension(file_name);
        let name = sanitize_path_component(stem, "proton-layer");
        (extract_dir.to_path_buf(), name)
    };

    if folder_name.starts_with('.') {
        let _ = fs::remove_dir_all(extract_dir);
        return Err("Некорректное имя директории внутри архива".into());
    }

    let target_dir = tools_dir.join(&folder_name);
    if target_dir.exists() {
        fs::remove_dir_all(&target_dir)
            .map_err(|e| format!("Не удалось заменить существующую версию слоя: {e}"))?;
    }

    fs::rename(&source_root, &target_dir)
        .map_err(|e| format!("Не удалось переместить распакованный слой: {e}"))?;

    if extract_dir.exists() {
        let _ = fs::remove_dir_all(extract_dir);
    }

    if let Ok(json) = serde_json::to_string_pretty(meta) {
        let _ = fs::write(target_dir.join(LAYER_META_FILE), json);
    }

    Ok(target_dir)
}

async fn run_download_task(
    app: AppHandle,
    control: Arc<DownloadControl>,
    request: DownloadLayerRequest,
) -> Result<PathBuf, String> {
    if !request.url.trim().starts_with("https://") {
        return Err("Разрешены только HTTPS-ссылки для загрузки".into());
    }

    let tools_dir = storm_compatibility_tools_dir()?;
    let tmp_dir = tools_dir.join(".tmp");
    tokio::fs::create_dir_all(&tmp_dir)
        .await
        .map_err(|e| format!("Не удалось создать папку загрузок: {e}"))?;

    let safe_id = sanitize_path_component(&request.id, "download");
    let raw_file_name = Path::new(&request.file_name)
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("archive.tar.gz");
    let safe_file_name = sanitize_path_component(raw_file_name, "archive.tar.gz");

    let temp_file_path = tmp_dir.join(format!("{safe_id}_{safe_file_name}"));
    let extract_dir = tmp_dir.join(format!("extract_{safe_id}"));

    let _ = app.emit(
        "download-progress",
        DownloadProgressEvent {
            id: request.id.clone(),
            progress: 0,
            status: "downloading".into(),
        },
    );

    let client = reqwest::Client::builder()
        .connect_timeout(Duration::from_secs(20))
        .build()
        .map_err(|e| format!("Не удалось инициализировать HTTP-клиент: {e}"))?;

    let response = client
        .get(request.url.trim())
        .header(reqwest::header::USER_AGENT, USER_AGENT)
        .send()
        .await
        .map_err(|e| format!("Не удалось начать загрузку: {e}"))?;

    if !response.status().is_success() {
        return Err(format!("Сервер вернул ошибку: {}", response.status()));
    }

    if control.cancelled.load(Ordering::SeqCst) {
        return Err("CANCELLED".into());
    }

    let total_bytes = response
        .content_length()
        .or(request.size_bytes)
        .unwrap_or(0);

    let mut file = tokio::fs::File::create(&temp_file_path)
        .await
        .map_err(|e| format!("Не удалось создать временный файл: {e}"))?;

    let mut stream = response.bytes_stream();
    let mut downloaded_bytes: u64 = 0;
    let mut last_percent: u8 = 0;
    let mut last_emit = Instant::now();

    while let Some(chunk_res) = stream.next().await {
        if control.cancelled.load(Ordering::SeqCst) {
            drop(file);
            let _ = tokio::fs::remove_file(&temp_file_path).await;
            return Err("CANCELLED".into());
        }

        while control.paused.load(Ordering::SeqCst) {
            let _ = app.emit(
                "download-progress",
                DownloadProgressEvent {
                    id: request.id.clone(),
                    progress: last_percent,
                    status: "paused".into(),
                },
            );
            control.notify.notified().await;
            if control.cancelled.load(Ordering::SeqCst) {
                drop(file);
                let _ = tokio::fs::remove_file(&temp_file_path).await;
                return Err("CANCELLED".into());
            }
            if !control.paused.load(Ordering::SeqCst) {
                let _ = app.emit(
                    "download-progress",
                    DownloadProgressEvent {
                        id: request.id.clone(),
                        progress: last_percent,
                        status: "downloading".into(),
                    },
                );
            }
        }

        let chunk = match chunk_res {
            Ok(bytes) => bytes,
            Err(err) => {
                drop(file);
                let _ = tokio::fs::remove_file(&temp_file_path).await;
                return Err(format!("Ошибка при скачивании данных: {err}"));
            }
        };

        if let Err(err) = file.write_all(&chunk).await {
            drop(file);
            let _ = tokio::fs::remove_file(&temp_file_path).await;
            return Err(format!("Ошибка записи во временный файл: {err}"));
        }

        downloaded_bytes += chunk.len() as u64;

        if total_bytes > 0 {
            let percent = ((downloaded_bytes as f64 / total_bytes as f64) * 95.0)
                .round()
                .clamp(0.0, 95.0) as u8;

            if percent != last_percent || last_emit.elapsed() >= Duration::from_millis(200) {
                last_percent = percent;
                last_emit = Instant::now();
                let _ = app.emit(
                    "download-progress",
                    DownloadProgressEvent {
                        id: request.id.clone(),
                        progress: percent,
                        status: "downloading".into(),
                    },
                );
            }
        }
    }

    if let Err(err) = file.flush().await {
        drop(file);
        let _ = tokio::fs::remove_file(&temp_file_path).await;
        return Err(format!("Ошибка сброса буфера файла: {err}"));
    }
    drop(file);

    if control.cancelled.load(Ordering::SeqCst) {
        let _ = tokio::fs::remove_file(&temp_file_path).await;
        return Err("CANCELLED".into());
    }

    let _ = app.emit(
        "download-progress",
        DownloadProgressEvent {
            id: request.id.clone(),
            progress: 96,
            status: "downloading".into(),
        },
    );

    let meta = StormLayerMetadata {
        name: request.title.clone(),
        version: request.version.clone(),
        family: request.family.clone(),
        date_label: request.date_label.clone(),
        size_label: request.size_label.clone(),
    };

    let archive_path_clone = temp_file_path.clone();
    let tools_dir_clone = tools_dir.clone();
    let extract_dir_clone = extract_dir.clone();
    let file_name_clone = safe_file_name.clone();

    let extract_result = tokio::task::spawn_blocking(move || {
        extract_archive_blocking(
            &archive_path_clone,
            &file_name_clone,
            &tools_dir_clone,
            &extract_dir_clone,
            &meta,
        )
    })
    .await
    .map_err(|e| format!("Внутренняя ошибка задачи распаковки: {e}"));

    let _ = tokio::fs::remove_file(&temp_file_path).await;
    if extract_dir.exists() {
        let _ = tokio::fs::remove_dir_all(&extract_dir).await;
    }

    extract_result?
}

#[tauri::command]
pub async fn download_compatibility_layer(
    app: AppHandle,
    state: State<'_, DownloadManagerState>,
    request: DownloadLayerRequest,
) -> Result<(), String> {
    let id = request.id.trim().to_string();
    if id.is_empty() {
        return Err("Не указан идентификатор загрузки".into());
    }

    let control = Arc::new(DownloadControl::new());

    {
        let mut tasks = state
            .tasks
            .lock()
            .map_err(|_| "Не удалось получить блокировку менеджера загрузок".to_string())?;

        if tasks.contains_key(&id) {
            return Err("Эта загрузка уже выполняется".into());
        }

        tasks.insert(id.clone(), control.clone());
    }

    let app_handle = app.clone();
    tauri::async_runtime::spawn(async move {
        use tauri::Manager;

        let result = run_download_task(app_handle.clone(), control.clone(), request).await;

        if let Some(manager) = app_handle.try_state::<DownloadManagerState>() {
            if let Ok(mut tasks) = manager.tasks.lock() {
                tasks.remove(&id);
            }
        }

        match result {
            Ok(target_path) => {
                let _ = app_handle.emit(
                    "download-completed",
                    DownloadCompletedEvent {
                        id,
                        progress: 100,
                        status: "completed".into(),
                        target_path: target_path.to_string_lossy().into_owned(),
                    },
                );
            }
            Err(err) => {
                if err != "CANCELLED" {
                    let _ = app_handle.emit(
                        "download-error",
                        DownloadErrorEvent {
                            id,
                            progress: 0,
                            status: "error".into(),
                            error: err,
                        },
                    );
                }
            }
        }
    });

    Ok(())
}

#[tauri::command]
pub async fn pause_download(
    state: State<'_, DownloadManagerState>,
    id: String,
) -> Result<(), String> {
    let tasks = state
        .tasks
        .lock()
        .map_err(|_| "Не удалось получить блокировку менеджера загрузок".to_string())?;

    if let Some(control) = tasks.get(id.trim()) {
        control.paused.store(true, Ordering::SeqCst);
        control.notify.notify_waiters();
    }

    Ok(())
}

#[tauri::command]
pub async fn resume_download(
    state: State<'_, DownloadManagerState>,
    id: String,
) -> Result<(), String> {
    let tasks = state
        .tasks
        .lock()
        .map_err(|_| "Не удалось получить блокировку менеджера загрузок".to_string())?;

    if let Some(control) = tasks.get(id.trim()) {
        control.paused.store(false, Ordering::SeqCst);
        control.notify.notify_waiters();
    }

    Ok(())
}

#[tauri::command]
pub async fn cancel_download(
    state: State<'_, DownloadManagerState>,
    id: String,
) -> Result<(), String> {
    let tasks = state
        .tasks
        .lock()
        .map_err(|_| "Не удалось получить блокировку менеджера загрузок".to_string())?;

    if let Some(control) = tasks.get(id.trim()) {
        control.cancelled.store(true, Ordering::SeqCst);
        control.paused.store(false, Ordering::SeqCst);
        control.notify.notify_waiters();
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn asset(name: &str) -> GitHubAsset {
        GitHubAsset {
            name: name.to_string(),
            browser_download_url: format!("https://example.com/{name}"),
            size: 1024,
        }
    }

    #[test]
    fn filters_ge_proton_assets_by_arch() {
        let assets = vec![
            asset("GE-Proton11-1-arm64.tar.gz"),
            asset("GE-Proton11-1.tar.gz"),
            asset("GE-Proton11-1.sha512sum"),
        ];

        let x86 = select_release_asset_for_arch(&assets, "ge", "x86_64").unwrap();
        assert_eq!(x86.name, "GE-Proton11-1.tar.gz");

        let arm = select_release_asset_for_arch(&assets, "ge", "aarch64").unwrap();
        assert_eq!(arm.name, "GE-Proton11-1-arm64.tar.gz");
    }

    #[test]
    fn filters_cachyos_assets_by_arch_and_prefers_baseline_x86_64() {
        let assets = vec![
            asset("proton-cachyos-11.0-20260401-slr-aarch64.tar.xz"),
            asset("proton-cachyos-11.0-20260401-slr-x86_64_v3.tar.xz"),
            asset("proton-cachyos-11.0-20260401-slr-x86_64.tar.xz"),
        ];

        let x86 = select_release_asset_for_arch(&assets, "cachyos", "x86_64").unwrap();
        assert_eq!(x86.name, "proton-cachyos-11.0-20260401-slr-x86_64.tar.xz");

        let arm = select_release_asset_for_arch(&assets, "cachyos", "aarch64").unwrap();
        assert_eq!(arm.name, "proton-cachyos-11.0-20260401-slr-aarch64.tar.xz");
    }

    #[test]
    fn returns_none_when_only_mismatched_arch_asset_exists() {
        let arm_only = vec![asset("GE-Proton11-1-aarch64.tar.gz")];
        assert!(select_release_asset_for_arch(&arm_only, "ge", "x86_64").is_none());

        let x86_only = vec![asset("proton-cachyos-11.0-x86_64.tar.xz")];
        assert!(select_release_asset_for_arch(&x86_only, "cachyos", "aarch64").is_none());
    }

    #[test]
    fn checks_local_directory_arch_compatibility() {
        assert!(is_name_compatible_with_arch("GE-Proton11-1", "x86_64"));
        assert!(!is_name_compatible_with_arch("GE-Proton11-1-arm64", "x86_64"));
        assert!(!is_name_compatible_with_arch("proton-cachyos-aarch64", "x86_64"));

        assert!(is_name_compatible_with_arch("GE-Proton11-1-arm64", "aarch64"));
        assert!(!is_name_compatible_with_arch("proton-cachyos-x86_64", "aarch64"));
    }

    #[test]
    fn infers_wineland_family_and_experimental_flag() {
        let family = infer_layer_family("Proton Wineland 10.0", "proton-wineland-10.0", None);
        assert_eq!(family.as_deref(), Some("wineland"));
        assert!(is_experimental_layer(family.as_deref(), "Proton Wineland 10.0", "proton-wineland-10.0"));

        let salkim = infer_layer_family("proton-salkim-10.0", "proton-salkim-10.0", None);
        assert_eq!(salkim.as_deref(), Some("wineland"));
        assert!(is_experimental_layer(salkim.as_deref(), "proton-salkim-10.0", "proton-salkim-10.0"));

        let cachy = infer_layer_family("Proton CachyOS", "proton-cachyos-11.0", None);
        assert_eq!(cachy.as_deref(), Some("cachyos"));
        assert!(!is_experimental_layer(cachy.as_deref(), "Proton CachyOS", "proton-cachyos-11.0"));
    }

    #[test]
    fn cleans_empty_and_dash_metadata_labels() {
        assert_eq!(clean_optional_label(None), None);
        assert_eq!(clean_optional_label(Some("")), None);
        assert_eq!(clean_optional_label(Some("  —  ")), None);
        assert_eq!(clean_optional_label(Some(" 07.09.2026 ")), Some("07.09.2026".to_string()));
    }
}
