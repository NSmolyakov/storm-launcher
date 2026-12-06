use crate::models::{CompatibilityLayer, Game};
use serde::Serialize;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;
use tauri::{AppHandle, Emitter};

const WINDOWS_EXTENSIONS: [&str; 3] = [".exe", ".msi", ".bat"];
const PREFIX_LAYER_MARKER: &str = ".storm-proton-layer";

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
struct LaunchStepInfo {
    title: String,
    subtitle: String,
    progress: u8,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
struct LaunchProgressEvent {
    game_id: String,
    stage: String,
    progress: u8,
    title: String,
    subtitle: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    next_step: Option<LaunchStepInfo>,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
struct LaunchStartedEvent {
    game_id: String,
    title: String,
    subtitle: String,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
struct LaunchErrorEvent {
    game_id: String,
    stage: String,
    step_title: String,
    error: String,
}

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

fn emit_progress(
    app: &AppHandle,
    game_id: &str,
    stage: &str,
    progress: u8,
    title: impl Into<String>,
    subtitle: impl Into<String>,
    next_step: Option<LaunchStepInfo>,
) {
    let _ = app.emit(
        "launch-progress",
        LaunchProgressEvent {
            game_id: game_id.to_string(),
            stage: stage.to_string(),
            progress,
            title: title.into(),
            subtitle: subtitle.into(),
            next_step,
        },
    );
}

fn emit_started(
    app: &AppHandle,
    game_id: &str,
    title: impl Into<String>,
    subtitle: impl Into<String>,
) {
    let _ = app.emit(
        "launch-started",
        LaunchStartedEvent {
            game_id: game_id.to_string(),
            title: title.into(),
            subtitle: subtitle.into(),
        },
    );
}

fn emit_error_and_err(
    app: &AppHandle,
    game_id: &str,
    stage: &str,
    step_title: &str,
    error: String,
) -> Result<(), String> {
    let _ = app.emit(
        "launch-error",
        LaunchErrorEvent {
            game_id: game_id.to_string(),
            stage: stage.to_string(),
            step_title: step_title.to_string(),
            error: error.clone(),
        },
    );
    Err(error)
}

fn open_with_xdg(target: &str) -> Result<(), String> {
    Command::new("xdg-open")
        .arg(target)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map(|_| ())
        .map_err(|e| format!("Не удалось вызвать xdg-open для '{target}': {e}"))
}

fn is_windows_game(game: &Game) -> bool {
    if game
        .platform
        .as_deref()
        .is_some_and(|p| p.trim().eq_ignore_ascii_case("windows"))
    {
        return true;
    }

    let lower_path = game.executable_path.trim().to_ascii_lowercase();
    WINDOWS_EXTENSIONS.iter().any(|ext| lower_path.ends_with(ext))
}

fn sanitize_game_id(game_id: &str) -> String {
    let cleaned: String = game_id
        .trim()
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == '.' {
                c
            } else {
                '_'
            }
        })
        .collect();
    let trimmed = cleaned.trim_matches('.');
    if trimmed.is_empty() {
        "default".to_string()
    } else {
        trimmed.to_string()
    }
}

fn executable_display_name(executable_path: &str) -> String {
    Path::new(executable_path)
        .file_name()
        .and_then(|n| n.to_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(executable_path)
        .to_string()
}

fn storm_prefixes_root() -> Result<PathBuf, String> {
    let home_dir = dirs::home_dir()
        .ok_or_else(|| "Не удалось определить домашнюю директорию пользователя".to_string())?;
    Ok(home_dir.join("Storm Launcher").join("Prefixes"))
}

fn resolve_steam_compat_client_path() -> Result<PathBuf, String> {
    let home_dir = dirs::home_dir()
        .ok_or_else(|| "Не удалось определить домашнюю директорию пользователя".to_string())?;

    let candidates = [
        home_dir.join(".local/share/Steam"),
        home_dir.join(".steam/steam"),
        home_dir.join(".var/app/com.valvesoftware.Steam/.local/share/Steam"),
    ];

    for path in candidates {
        if path.exists() {
            return Ok(path);
        }
    }

    let fallback = home_dir.join("Storm Launcher");
    fs::create_dir_all(&fallback)
        .map_err(|e| format!("Не удалось подготовить директорию Storm Launcher: {e}"))?;
    Ok(fallback)
}

fn parse_launch_args(raw: Option<&str>) -> Result<Vec<String>, String> {
    let Some(input) = raw.map(str::trim).filter(|s| !s.is_empty()) else {
        return Ok(Vec::new());
    };

    let mut args = Vec::new();
    let mut current = String::new();
    let mut in_single_quote = false;
    let mut in_double_quote = false;
    let mut escaped = false;
    let mut token_started = false;

    for ch in input.chars() {
        if escaped {
            current.push(ch);
            escaped = false;
            token_started = true;
            continue;
        }

        if ch == '\\' && !in_single_quote {
            escaped = true;
            token_started = true;
            continue;
        }

        if ch == '\'' && !in_double_quote {
            in_single_quote = !in_single_quote;
            token_started = true;
            continue;
        }

        if ch == '"' && !in_single_quote {
            in_double_quote = !in_double_quote;
            token_started = true;
            continue;
        }

        if ch.is_whitespace() && !in_single_quote && !in_double_quote {
            if token_started {
                args.push(std::mem::take(&mut current));
                token_started = false;
            }
            continue;
        }

        current.push(ch);
        token_started = true;
    }

    if escaped {
        return Err("Некорректные параметры запуска: незавершённое экранирование".into());
    }

    if in_single_quote || in_double_quote {
        return Err("Некорректные параметры запуска: незакрытая кавычка".into());
    }

    if token_started {
        args.push(current);
    }

    Ok(args)
}

fn estimate_prefix_progress(pfx_dir: &Path, prefix_dir: &Path) -> u8 {
    let mut progress: u8 = 10;
    if pfx_dir.exists() {
        progress = 25;
    }
    if pfx_dir.join("drive_c").exists() {
        progress = 45;
    }
    if pfx_dir.join("system.reg").exists() {
        progress = 70;
    }
    if pfx_dir.join("dosdevices/c:").exists() {
        progress = 85;
    }
    if prefix_dir.join("version").exists() {
        progress = 95;
    }
    progress
}

async fn ensure_proton_prefix(
    app: &AppHandle,
    game_id: &str,
    proton_bin: &Path,
    layer_id: &str,
    prefix_dir: &Path,
    prefix_subtitle: &str,
    client_install_path: &Path,
    exe_name: &str,
) -> Result<(), String> {
    let pfx_dir = prefix_dir.join("pfx");
    let marker_path = prefix_dir.join(PREFIX_LAYER_MARKER);
    let previous_layer = fs::read_to_string(&marker_path).ok();
    let pfx_exists = pfx_dir.exists();
    let layer_changed = previous_layer
        .as_deref()
        .map(str::trim)
        .is_some_and(|prev| prev != layer_id);

    if pfx_exists && !layer_changed {
        if previous_layer.is_none() {
            let _ = fs::write(&marker_path, layer_id);
        }
        return Ok(());
    }

    let step_title = if !pfx_exists {
        "Создание изолированной среды"
    } else {
        "Обновление изолированной среды"
    };

    let next_step = Some(LaunchStepInfo {
        title: "Запуск исполняемого файла".to_string(),
        subtitle: exe_name.to_string(),
        progress: 0,
    });

    emit_progress(
        app,
        game_id,
        "prefix",
        5,
        step_title,
        prefix_subtitle,
        next_step.clone(),
    );

    fs::create_dir_all(prefix_dir)
        .map_err(|e| format!("Не удалось создать директорию префикса '{}': {e}", prefix_dir.display()))?;

    let mut child = Command::new(proton_bin)
        .arg("run")
        .arg("cmd.exe")
        .arg("/c")
        .arg("exit")
        .env("STEAM_COMPAT_DATA_PATH", prefix_dir)
        .env("STEAM_COMPAT_CLIENT_INSTALL_PATH", client_install_path)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("Не удалось запустить инициализацию Proton: {e}"))?;

    let mut last_progress = 5u8;
    loop {
        match child.try_wait() {
            Ok(Some(status)) => {
                if !status.success() {
                    let mut stderr_msg = String::new();
                    if let Some(mut stderr) = child.stderr.take() {
                        use std::io::Read;
                        let _ = stderr.read_to_string(&mut stderr_msg);
                    }
                    let detail = stderr_msg.trim();
                    return Err(if detail.is_empty() {
                        format!("Proton завершился с кодом {status} при подготовке среды")
                    } else {
                        format!("Proton завершился с кодом {status}: {detail}")
                    });
                }
                break;
            }
            Ok(None) => {
                let estimated = estimate_prefix_progress(&pfx_dir, prefix_dir);
                if estimated != last_progress {
                    last_progress = estimated;
                    emit_progress(
                        app,
                        game_id,
                        "prefix",
                        estimated,
                        step_title,
                        prefix_subtitle,
                        next_step.clone(),
                    );
                }
                tokio::time::sleep(Duration::from_millis(200)).await;
            }
            Err(e) => {
                return Err(format!("Ошибка ожидания инициализации среды Proton: {e}"));
            }
        }
    }

    if !pfx_dir.exists() {
        return Err("Префикс Proton не был создан (отсутствует директория pfx)".into());
    }

    let _ = fs::write(&marker_path, layer_id);

    emit_progress(
        app,
        game_id,
        "prefix",
        100,
        step_title,
        prefix_subtitle,
        next_step,
    );

    Ok(())
}

async fn launch_windows_proton(
    app: &AppHandle,
    game: &Game,
    compatibility_layer: Option<CompatibilityLayer>,
    launch_args: Option<String>,
) -> Result<(), String> {
    let exe_path = Path::new(game.executable_path.trim());
    let exe_name = executable_display_name(&game.executable_path);

    if game.executable_path.trim().is_empty() || !exe_path.exists() {
        return emit_error_and_err(
            app,
            &game.id,
            "launch",
            "Запуск исполняемого файла",
            format!("Исполняемый файл не найден: {}", game.executable_path),
        );
    }

    let Some(layer) = compatibility_layer else {
        return emit_error_and_err(
            app,
            &game.id,
            "prefix",
            "Проверка слоя совместимости",
            "Не выбран слой совместимости Proton. Выберите или установите слой в настройках."
                .into(),
        );
    };

    let layer_path = layer.path.trim();
    if layer_path.is_empty() {
        return emit_error_and_err(
            app,
            &game.id,
            "prefix",
            "Проверка слоя совместимости",
            format!(
                "Выбранный слой «{}» не содержит пути к Proton. Установите Proton-GE или Proton-CachyOS в Настройки → Слои совместимости.",
                layer.name
            ),
        );
    }

    let proton_bin = Path::new(layer_path).join("proton");
    if !proton_bin.exists() {
        return emit_error_and_err(
            app,
            &game.id,
            "prefix",
            "Проверка слоя совместимости",
            format!("Не найден исполняемый файл Proton: {}", proton_bin.display()),
        );
    }

    let parsed_args = match parse_launch_args(launch_args.as_deref()) {
        Ok(args) => args,
        Err(err) => {
            return emit_error_and_err(app, &game.id, "launch", "Разбор параметров запуска", err);
        }
    };

    let prefixes_root = match storm_prefixes_root() {
        Ok(root) => root,
        Err(err) => {
            return emit_error_and_err(
                app,
                &game.id,
                "prefix",
                "Создание изолированной среды",
                err,
            );
        }
    };

    let sanitized_id = sanitize_game_id(&game.id);
    let prefix_dir = prefixes_root.join(&sanitized_id);
    let prefix_subtitle = format!("StormLauncher/Prefixes/{sanitized_id}");

    let client_install_path = match resolve_steam_compat_client_path() {
        Ok(path) => path,
        Err(err) => {
            return emit_error_and_err(
                app,
                &game.id,
                "prefix",
                "Создание изолированной среды",
                err,
            );
        }
    };

    let step_title_for_error = if prefix_dir.join("pfx").exists() {
        "Обновление изолированной среды"
    } else {
        "Создание изолированной среды"
    };

    if let Err(err) = ensure_proton_prefix(
        app,
        &game.id,
        &proton_bin,
        &layer.id,
        &prefix_dir,
        &prefix_subtitle,
        &client_install_path,
        &exe_name,
    )
    .await
    {
        return emit_error_and_err(app, &game.id, "prefix", step_title_for_error, err);
    }

    emit_progress(
        app,
        &game.id,
        "launch",
        20,
        "Запуск исполняемого файла",
        &exe_name,
        None,
    );

    let mut cmd = Command::new(&proton_bin);
    cmd.arg("run")
        .arg(exe_path)
        .args(&parsed_args)
        .env("STEAM_COMPAT_DATA_PATH", &prefix_dir)
        .env("STEAM_COMPAT_CLIENT_INSTALL_PATH", &client_install_path)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());

    if let Some(parent) = exe_path.parent() {
        cmd.current_dir(parent);
    }

    let mut child = match cmd.spawn() {
        Ok(child) => child,
        Err(err) => {
            return emit_error_and_err(
                app,
                &game.id,
                "launch",
                "Запуск исполняемого файла",
                format!("Не удалось запустить '{}' через Proton: {err}", game.title),
            );
        }
    };

    tokio::time::sleep(Duration::from_millis(150)).await;
    if let Ok(Some(status)) = child.try_wait() {
        if !status.success() {
            return emit_error_and_err(
                app,
                &game.id,
                "launch",
                "Запуск исполняемого файла",
                format!("Процесс Proton завершился сразу после запуска (код {status})"),
            );
        }
    }

    emit_progress(
        app,
        &game.id,
        "launch",
        100,
        "Запуск исполняемого файла",
        &exe_name,
        None,
    );
    emit_started(app, &game.id, "Запуск исполняемого файла", &exe_name);

    Ok(())
}

#[tauri::command]
pub async fn launch_game(
    app: AppHandle,
    game: Game,
    compatibility_layer: Option<CompatibilityLayer>,
    launch_args: Option<String>,
) -> Result<(), String> {
    let source = game
        .source
        .as_deref()
        .unwrap_or("")
        .trim()
        .to_ascii_lowercase();

    if source == "steam" {
        let Some(app_id) = game
            .external_id
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
        else {
            return emit_error_and_err(
                &app,
                &game.id,
                "launch",
                "Запуск исполняемого файла",
                format!("У игры '{}' отсутствует Steam App ID", game.title),
            );
        };

        let uri = format!("steam://rungameid/{app_id}");
        emit_progress(
            &app,
            &game.id,
            "launch",
            25,
            "Запуск исполняемого файла",
            &uri,
            None,
        );

        if let Err(err) = open_with_xdg(&uri) {
            return emit_error_and_err(&app, &game.id, "launch", "Запуск исполняемого файла", err);
        }

        emit_progress(
            &app,
            &game.id,
            "launch",
            100,
            "Запуск исполняемого файла",
            &uri,
            None,
        );
        emit_started(&app, &game.id, "Запуск исполняемого файла", &uri);
        return Ok(());
    }

    if source.starts_with("heroic") {
        let Some(app_name) = game
            .external_id
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
        else {
            return emit_error_and_err(
                &app,
                &game.id,
                "launch",
                "Запуск исполняемого файла",
                format!("У игры '{}' отсутствует appName для Heroic", game.title),
            );
        };

        let uri = format!("heroic://launch/{app_name}");
        emit_progress(
            &app,
            &game.id,
            "launch",
            25,
            "Запуск исполняемого файла",
            &uri,
            None,
        );

        if let Err(err) = open_with_xdg(&uri) {
            return emit_error_and_err(&app, &game.id, "launch", "Запуск исполняемого файла", err);
        }

        emit_progress(
            &app,
            &game.id,
            "launch",
            100,
            "Запуск исполняемого файла",
            &uri,
            None,
        );
        emit_started(&app, &game.id, "Запуск исполняемого файла", &uri);
        return Ok(());
    }

    if is_windows_game(&game) {
        return launch_windows_proton(&app, &game, compatibility_layer, launch_args).await;
    }

    // Нативный запуск для Linux
    let target_path = Path::new(game.executable_path.trim());
    let exe_name = executable_display_name(&game.executable_path);
    if game.executable_path.trim().is_empty() || !target_path.exists() {
        return emit_error_and_err(
            &app,
            &game.id,
            "launch",
            "Запуск исполняемого файла",
            format!("Путь не найден: {}", game.executable_path),
        );
    }

    let parsed_args = match parse_launch_args(launch_args.as_deref()) {
        Ok(args) => args,
        Err(err) => {
            return emit_error_and_err(
                &app,
                &game.id,
                "launch",
                "Разбор параметров запуска",
                err,
            );
        }
    };

    emit_progress(
        &app,
        &game.id,
        "launch",
        25,
        "Запуск исполняемого файла",
        &exe_name,
        None,
    );

    if is_executable_file(target_path) {
        let mut cmd = Command::new(target_path);
        cmd.args(&parsed_args)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        if let Some(parent) = target_path.parent() {
            cmd.current_dir(parent);
        }
        if let Err(err) = cmd.spawn() {
            return emit_error_and_err(
                &app,
                &game.id,
                "launch",
                "Запуск исполняемого файла",
                format!("Не удалось запустить '{}': {err}", game.title),
            );
        }
    } else if let Err(err) = open_with_xdg(&game.executable_path) {
        return emit_error_and_err(&app, &game.id, "launch", "Запуск исполняемого файла", err);
    }

    emit_progress(
        &app,
        &game.id,
        "launch",
        100,
        "Запуск исполняемого файла",
        &exe_name,
        None,
    );
    emit_started(&app, &game.id, "Запуск исполняемого файла", &exe_name);

    Ok(())
}
