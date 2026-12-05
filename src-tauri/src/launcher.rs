use crate::models::Game;
use std::path::Path;
use std::process::Command;

#[cfg(unix)]
fn is_executable_file(path: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    path.is_file()
        && path
        .metadata()
        .map(|m| m.permissions().mode() & 0o111 != 0)
        .unwrap_or(false)
}

#[cfg(not(unix))]
fn is_executable_file(path: &Path) -> bool {
    path.is_file()
}

fn open_with_xdg(target: &str) -> Result<(), String> {
    Command::new("xdg-open")
        .arg(target)
        .spawn()
        .map(|_| ())
        .map_err(|e| format!("Не удалось вызвать xdg-open для '{target}': {e}"))
}

#[tauri::command]
pub async fn launch_game(game: Game) -> Result<(), String> {
    let source = game
        .source
        .as_deref()
        .unwrap_or("")
        .trim()
        .to_ascii_lowercase();

    if source == "steam" {
        let app_id = game
            .external_id
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .ok_or_else(|| format!("У игры '{}' отсутствует Steam App ID", game.title))?;

        let uri = format!("steam://rungameid/{app_id}");
        return open_with_xdg(&uri);
    }

    if source.starts_with("heroic") {
        let app_name = game
            .external_id
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .ok_or_else(|| format!("У игры '{}' отсутствует appName для Heroic", game.title))?;

        let uri = format!("heroic://launch/{app_name}");
        return open_with_xdg(&uri);
    }

    // Локальные игры или запасной путь по executable_path
    let target_path = Path::new(&game.executable_path);
    if !target_path.exists() {
        return Err(format!("Путь не найден: {}", game.executable_path));
    }

    if is_executable_file(target_path) {
        let mut cmd = Command::new(target_path);
        if let Some(parent) = target_path.parent() {
            cmd.current_dir(parent);
        }
        cmd.spawn()
            .map(|_| ())
            .map_err(|e| format!("Не удалось запустить '{}': {e}", game.title))
    } else {
        open_with_xdg(&game.executable_path)
    }
}