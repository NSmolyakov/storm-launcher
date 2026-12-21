use crate::models::{CompatibilityLayer, Game, InstallGameResult};
use serde::Serialize;
use std::collections::{HashMap, HashSet};
use std::ffi::OsStr;
use std::fs::{self, OpenOptions};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus, Stdio};
use std::sync::Mutex;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Emitter, Manager, State};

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

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
struct GameExitedEvent {
    game_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    exit_code: Option<i32>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct RunningGameProcess {
    pid: u32,
    pgid: u32,
    log_path: Option<PathBuf>,
}

#[derive(Default)]
pub struct RunningGamesState {
    processes: Mutex<HashMap<String, RunningGameProcess>>,
}

impl RunningGamesState {
    fn lock_processes(&self) -> std::sync::MutexGuard<'_, HashMap<String, RunningGameProcess>> {
        self.processes.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn register(&self, game_id: &str, pid: u32, log_path: Option<PathBuf>) {
        self.lock_processes().insert(
            game_id.to_string(),
            RunningGameProcess {
                pid,
                pgid: pid,
                log_path,
            },
        );
    }

    fn get(&self, game_id: &str) -> Option<RunningGameProcess> {
        self.lock_processes().get(game_id).cloned()
    }

    fn is_running(&self, game_id: &str) -> bool {
        self.lock_processes().contains_key(game_id)
    }

    fn remove_if_pid(&self, game_id: &str, pid: u32) -> bool {
        let mut guard = self.lock_processes();
        if guard.get(game_id).is_some_and(|entry| entry.pid == pid) {
            guard.remove(game_id);
            return true;
        }
        false
    }
}

fn emit_game_exited(app: &AppHandle, game_id: &str, exit_code: Option<i32>) {
    let _ = app.emit(
        "game-exited",
        GameExitedEvent {
            game_id: game_id.to_string(),
            exit_code,
        },
    );
}

fn configure_process_group(cmd: &mut Command) {
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        cmd.process_group(0);
    }
    #[cfg(not(unix))]
    {
        let _ = cmd;
    }
}

#[cfg(unix)]
fn send_signal(signal_flag: &str, target: &str) -> bool {
    Command::new("kill")
        .arg(signal_flag)
        .arg("--")
        .arg(target)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|s| s.success())
}

#[cfg(unix)]
fn is_process_group_alive(pgid: u32) -> bool {
    if pgid == 0 {
        return false;
    }
    send_signal("-0", &format!("-{pgid}"))
}

#[cfg(unix)]
fn terminate_process_group(entry: &RunningGameProcess) -> Result<(), String> {
    if entry.pid == 0 || entry.pgid == 0 {
        return Err("Некорректный идентификатор процесса".into());
    }

    let pgid_target = format!("-{}", entry.pgid);
    let pid_target = entry.pid.to_string();

    if let Some(ref log_path) = entry.log_path {
        append_launch_log_event(
            log_path,
            &format!(
                "Force stop requested: sending SIGTERM to process group (pid: {}, pgid: {})",
                entry.pid, entry.pgid
            ),
        );
    }

    if !send_signal("-TERM", &pgid_target) {
        let _ = send_signal("-TERM", &pid_target);
    }

    for _ in 0..20 {
        std::thread::sleep(Duration::from_millis(100));
        if !is_process_group_alive(entry.pgid) {
            return Ok(());
        }
    }

    if let Some(ref log_path) = entry.log_path {
        append_launch_log_event(
            log_path,
            &format!(
                "Force stop escalated: sending SIGKILL to process group (pid: {}, pgid: {})",
                entry.pid, entry.pgid
            ),
        );
    }

    if !send_signal("-KILL", &pgid_target) {
        let _ = send_signal("-KILL", &pid_target);
    }

    Ok(())
}

#[cfg(not(unix))]
fn terminate_process_group(entry: &RunningGameProcess) -> Result<(), String> {
    let status = Command::new("taskkill")
        .args(["/PID", &entry.pid.to_string(), "/T", "/F"])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map_err(|e| format!("Не удалось завершить процесс игры: {e}"))?;

    if status.success() {
        Ok(())
    } else {
        Err(format!("Не удалось завершить процесс игры (код {status})"))
    }
}

fn record_launch(app: &AppHandle, game_id: &str) {
    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs();
    if let Err(err) = crate::local::update_statistics(app, game_id, |stats| stats.last_played = Some(now)) {
        eprintln!("Failed to save launch statistics: {err}");
    }
}

fn spawn_exit_monitor(
    app: AppHandle,
    game_id: String,
    mut child: std::process::Child,
    log_path: Option<PathBuf>,
    started_at: Instant,
) {
    let pid = child.id();
    let state = app.state::<RunningGamesState>();
    state.register(&game_id, pid, log_path.clone());

    std::thread::spawn(move || {
        let status = child.wait().ok();
        let exit_code = status.and_then(|s| s.code());
        let elapsed = started_at.elapsed();
        if let Some(ref path) = log_path {
            let code_label = exit_code
                .map(|c| c.to_string())
                .unwrap_or_else(|| "unknown (signal)".to_string());
            append_launch_log_event(
                path,
                &format!(
                    "Process exited (code: {code_label}, runtime: {})",
                    format_runtime(elapsed)
                ),
            );
        }
        let state = app.state::<RunningGamesState>();
        if state.remove_if_pid(&game_id, pid) {
            if let Err(err) = crate::local::update_statistics(&app, &game_id, |stats| stats.add_session(elapsed.as_secs())) {
                eprintln!("Failed to save playtime: {err}");
            }
            emit_game_exited(&app, &game_id, exit_code);
        }
    });
}

#[tauri::command]
pub fn is_game_running(
    state: State<'_, RunningGamesState>,
    game_id: String,
) -> Result<bool, String> {
    let trimmed = game_id.trim();
    if trimmed.is_empty() {
        return Ok(false);
    }
    Ok(state.is_running(trimmed))
}

#[tauri::command]
pub async fn force_stop_game(
    state: State<'_, RunningGamesState>,
    game_id: String,
) -> Result<bool, String> {
    let trimmed = game_id.trim().to_string();
    let Some(entry) = state.get(&trimmed) else {
        return Ok(false);
    };

    tokio::task::spawn_blocking(move || terminate_process_group(&entry))
        .await
        .map_err(|e| format!("Ошибка завершения процесса игры: {e}"))??;

    for _ in 0..3 {
        if !state.is_running(&trimmed) {
            return Ok(true);
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }

    // The exit monitor owns completion and persists the session once.
    Ok(true)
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

pub(crate) fn sanitize_game_id(game_id: &str) -> String {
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

fn find_umu_run_with(path_var: Option<&OsStr>, home_dir: Option<&Path>) -> Option<PathBuf> {
    if let Some(paths) = path_var {
        for dir in std::env::split_paths(paths) {
            let candidate = dir.join("umu-run");
            if is_executable_file(&candidate) {
                return Some(candidate);
            }
        }
    }

    let home = home_dir?;
    let candidates = [
        home.join("Storm Launcher/Runtimes/umu/umu-run"),
        home.join(".var/app/com.heroicgameslauncher.hgl/config/heroic/tools/runtimes/umu/umu-run"),
        home.join(".config/heroic/tools/runtimes/umu/umu-run"),
        home.join(".var/app/net.lutris.Lutris/data/lutris/runtime/umu/umu-run"),
        home.join(".local/share/lutris/runtime/umu/umu-run"),
    ];

    candidates
        .into_iter()
        .find(|candidate| is_executable_file(candidate))
}

fn find_umu_run() -> Option<PathBuf> {
    let path_var = std::env::var_os("PATH");
    let home_dir = dirs::home_dir();
    find_umu_run_with(path_var.as_deref(), home_dir.as_deref())
}

fn open_launch_log(log_path: &Path, launch_summary: Option<&str>) -> Result<(Stdio, Stdio), String> {
    use std::io::Write;

    let mut stdout_file = OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(true)
        .open(log_path)
        .map_err(|e| format!("Не удалось создать файл журнала '{}': {e}", log_path.display()))?;

    if let Some(summary) = launch_summary {
        stdout_file
            .write_all(summary.as_bytes())
            .map_err(|e| format!("Не удалось записать заголовок журнала '{}': {e}", log_path.display()))?;
        stdout_file
            .flush()
            .map_err(|e| format!("Не удалось сбросить буфер журнала '{}': {e}", log_path.display()))?;
    }

    let stderr_file = stdout_file
        .try_clone()
        .map_err(|e| format!("Не удалось открыть stderr журнала '{}': {e}", log_path.display()))?;

    Ok((Stdio::from(stdout_file), Stdio::from(stderr_file)))
}

fn read_launch_log_tail(log_path: &Path, max_lines: usize, max_chars: usize) -> Option<String> {
    let bytes = fs::read(log_path).ok()?;
    let content = String::from_utf8_lossy(&bytes);
    let meaningful: Vec<&str> = content
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect();

    if meaningful.is_empty() {
        return None;
    }

    let start = meaningful.len().saturating_sub(max_lines);
    let mut tail = meaningful[start..].join("\n");
    if tail.chars().count() > max_chars {
        let skip = tail.chars().count() - max_chars;
        tail = format!("…{}", tail.chars().skip(skip).collect::<String>());
    }

    Some(tail)
}

fn format_exit_status(status: ExitStatus) -> String {
    match status.code() {
        Some(code) => code.to_string(),
        None => status.to_string(),
    }
}

fn format_timestamp_utc(now: SystemTime) -> String {
    let total_secs = now
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let secs_of_day = total_secs % 86_400;
    let hour = secs_of_day / 3600;
    let minute = (secs_of_day % 3600) / 60;
    let second = secs_of_day % 60;

    // Howard Hinnant's civil_from_days algorithm (UTC).
    let z = (total_secs / 86_400) as i64 + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = if month <= 2 { y + 1 } else { y };

    format!("{year:04}-{month:02}-{day:02} {hour:02}:{minute:02}:{second:02} UTC")
}

fn format_runtime(duration: Duration) -> String {
    let total_secs = duration.as_secs();
    if total_secs < 60 {
        format!("{:.1}s", duration.as_secs_f64())
    } else if total_secs < 3600 {
        let mins = total_secs / 60;
        let secs = total_secs % 60;
        format!("{mins}m {secs}s")
    } else {
        let hours = total_secs / 3600;
        let mins = (total_secs % 3600) / 60;
        let secs = total_secs % 60;
        format!("{hours}h {mins}m {secs}s")
    }
}

fn append_launch_log_event(log_path: &Path, message: &str) {
    use std::io::Write;
    let Ok(mut file) = OpenOptions::new().create(true).append(true).open(log_path) else {
        return;
    };
    let timestamp = format_timestamp_utc(SystemTime::now());
    let _ = writeln!(file, "[{timestamp}] {message}");
}

fn launch_log_path(game_id: &str) -> Result<PathBuf, String> {
    let prefixes_root = storm_prefixes_root()?;
    let sanitized_id = sanitize_game_id(game_id);
    Ok(prefixes_root.join(sanitized_id).join("launch.log"))
}

fn read_launch_log_from_path(log_path: &Path) -> Result<String, String> {
    if !log_path.exists() {
        return Ok(String::new());
    }
    let bytes = fs::read(log_path)
        .map_err(|e| format!("Не удалось прочитать файл журнала '{}': {e}", log_path.display()))?;
    Ok(String::from_utf8_lossy(&bytes).into_owned())
}

#[tauri::command]
pub fn read_launch_log(game_id: String) -> Result<String, String> {
    let trimmed = game_id.trim();
    if trimmed.is_empty() {
        return Ok(String::new());
    }
    let log_path = launch_log_path(trimmed)?;
    read_launch_log_from_path(&log_path)
}

pub(crate) fn storm_prefixes_root() -> Result<PathBuf, String> {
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

#[derive(Debug, Clone, PartialEq, Eq)]
struct ParsedToken {
    value: String,
    first_unquoted_eq: Option<usize>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct ParsedLaunchOptions {
    envs: Vec<(String, String)>,
    wrapper_args: Vec<String>,
    game_args: Vec<String>,
    used_command_placeholder: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct ResolvedLaunchCommand {
    program: String,
    args: Vec<String>,
    envs: Vec<(String, String)>,
    overridden_env_keys: Vec<String>,
    used_command_placeholder: bool,
    used_wrapper: bool,
}

fn is_valid_env_key(key: &str) -> bool {
    let mut chars = key.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    if !(first.is_ascii_alphabetic() || first == '_') {
        return false;
    }
    chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
}

fn set_env_entry(envs: &mut Vec<(String, String)>, key: String, value: String) -> bool {
    if let Some((_, existing_value)) = envs.iter_mut().find(|(k, _)| k == &key) {
        *existing_value = value;
        return true;
    }
    envs.push((key, value));
    false
}

fn tokenize_launch_options(raw: Option<&str>) -> Result<Vec<ParsedToken>, String> {
    let Some(input) = raw.map(str::trim).filter(|s| !s.is_empty()) else {
        return Ok(Vec::new());
    };

    let mut tokens = Vec::new();
    let mut current = String::new();
    let mut first_unquoted_eq: Option<usize> = None;
    let mut in_single_quote = false;
    let mut in_double_quote = false;
    let mut escaped = false;
    let mut token_started = false;

    for ch in input.chars() {
        if escaped {
            if in_double_quote && !matches!(ch, '"' | '\\' | '$' | '`' | '\n') {
                current.push('\\');
            }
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
                tokens.push(ParsedToken {
                    value: std::mem::take(&mut current),
                    first_unquoted_eq: first_unquoted_eq.take(),
                });
                token_started = false;
            }
            continue;
        }

        if ch == '=' && !in_single_quote && !in_double_quote && first_unquoted_eq.is_none() {
            first_unquoted_eq = Some(current.len());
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
        tokens.push(ParsedToken {
            value: current,
            first_unquoted_eq,
        });
    }

    Ok(tokens)
}

fn split_env_assignment(token: &ParsedToken) -> Option<(String, String)> {
    let eq_idx = token.first_unquoted_eq?;
    let key = &token.value[..eq_idx];
    if !is_valid_env_key(key) {
        return None;
    }
    let val = &token.value[eq_idx + 1..];
    Some((key.to_string(), val.to_string()))
}

fn parse_launch_options(raw: Option<&str>) -> Result<ParsedLaunchOptions, String> {
    let tokens = tokenize_launch_options(raw)?;
    let mut envs = Vec::new();
    let mut idx = 0;

    while idx < tokens.len() {
        if let Some((key, value)) = split_env_assignment(&tokens[idx]) {
            set_env_entry(&mut envs, key, value);
            idx += 1;
        } else {
            break;
        }
    }

    let remaining = &tokens[idx..];
    let command_positions: Vec<usize> = remaining
        .iter()
        .enumerate()
        .filter_map(|(i, token)| (token.value == "%command%").then_some(i))
        .collect();

    if command_positions.len() > 1 {
        return Err(
            "Некорректные параметры запуска: %command% указан более одного раза".into(),
        );
    }

    if let Some(&cmd_idx) = command_positions.first() {
        let wrapper_args = remaining[..cmd_idx]
            .iter()
            .map(|t| t.value.clone())
            .collect();
        let game_args = remaining[cmd_idx + 1..]
            .iter()
            .map(|t| t.value.clone())
            .collect();
        Ok(ParsedLaunchOptions {
            envs,
            wrapper_args,
            game_args,
            used_command_placeholder: true,
        })
    } else {
        // Deterministic fallback when %command% is omitted:
        // leading KEY=VALUE pairs become env vars; remaining tokens are appended as game args.
        let game_args = remaining.iter().map(|t| t.value.clone()).collect();
        Ok(ParsedLaunchOptions {
            envs,
            wrapper_args: Vec::new(),
            game_args,
            used_command_placeholder: false,
        })
    }
}

fn resolve_launch_command(
    base_program: &str,
    base_args: &[String],
    default_envs: &[(&str, String)],
    parsed: &ParsedLaunchOptions,
) -> ResolvedLaunchCommand {
    let mut envs: Vec<(String, String)> = default_envs
        .iter()
        .map(|(k, v)| ((*k).to_string(), v.clone()))
        .collect();
    let mut overridden_env_keys = Vec::new();

    for (key, value) in &parsed.envs {
        if set_env_entry(&mut envs, key.clone(), value.clone())
            && !overridden_env_keys.contains(key)
        {
            overridden_env_keys.push(key.clone());
        }
    }

    let (program, args, used_wrapper) = if let Some((wrapper_bin, wrapper_rest)) =
        parsed.wrapper_args.split_first()
    {
        let mut expanded = Vec::with_capacity(
            wrapper_rest.len() + 1 + base_args.len() + parsed.game_args.len(),
        );
        expanded.extend(wrapper_rest.iter().cloned());
        expanded.push(base_program.to_string());
        expanded.extend(base_args.iter().cloned());
        expanded.extend(parsed.game_args.iter().cloned());
        (wrapper_bin.clone(), expanded, true)
    } else {
        let mut direct_args = Vec::with_capacity(base_args.len() + parsed.game_args.len());
        direct_args.extend(base_args.iter().cloned());
        direct_args.extend(parsed.game_args.iter().cloned());
        (base_program.to_string(), direct_args, false)
    };

    ResolvedLaunchCommand {
        program,
        args,
        envs,
        overridden_env_keys,
        used_command_placeholder: parsed.used_command_placeholder,
        used_wrapper,
    }
}

fn is_sensitive_env_key(key: &str) -> bool {
    let upper = key.to_ascii_uppercase();
    const SENSITIVE_MARKERS: [&str; 11] = [
        "TOKEN",
        "SECRET",
        "PASSWORD",
        "PASSWD",
        "API_KEY",
        "APIKEY",
        "COOKIE",
        "AUTH",
        "CREDENTIAL",
        "SESSION",
        "PRIVATE_KEY",
    ];
    SENSITIVE_MARKERS.iter().any(|marker| upper.contains(marker))
}

fn value_looks_sensitive(value: &str) -> bool {
    let trimmed = value.trim();
    let lower = trimmed.to_ascii_lowercase();
    if lower.starts_with("bearer ") {
        return true;
    }
    if let Some(scheme_pos) = trimmed.find("://") {
        let rest = &trimmed[scheme_pos + 3..];
        let authority = rest.split('/').next().unwrap_or(rest);
        if authority.contains('@') && authority.contains(':') {
            return true;
        }
    }
    false
}

fn escape_log_text(raw: &str) -> String {
    raw.replace('\r', "\\r").replace('\n', "\\n")
}

fn format_log_value(raw: &str) -> String {
    let escaped = escape_log_text(raw);
    if escaped.is_empty() || escaped.chars().any(char::is_whitespace) {
        format!("\"{}\"", escaped.replace('"', "\\\""))
    } else {
        escaped
    }
}

fn sanitize_env_value(key: &str, value: &str) -> String {
    if is_sensitive_env_key(key) || value_looks_sensitive(value) {
        "<redacted>".to_string()
    } else {
        format_log_value(value)
    }
}

struct LaunchLogContext<'a> {
    launcher_version: &'a str,
    game_title: &'a str,
    game_id: &'a str,
    runner_label: &'a str,
    runner_path: &'a str,
    executable: &'a str,
    prefix: Option<&'a Path>,
    raw_launch_options: Option<&'a str>,
}

fn sanitize_raw_launch_options(raw: &str, parsed: &ParsedLaunchOptions) -> String {
    let mut sanitized = raw.to_string();
    for (key, value) in &parsed.envs {
        if !value.is_empty() && (is_sensitive_env_key(key) || value_looks_sensitive(value)) {
            sanitized = sanitized.replace(&format!("{key}=\"{value}\""), &format!("{key}=<redacted>"));
            sanitized = sanitized.replace(&format!("{key}='{value}'"), &format!("{key}=<redacted>"));
            sanitized = sanitized.replace(&format!("{key}={value}"), &format!("{key}=<redacted>"));
        }
    }
    sanitized
}

fn format_launch_summary(
    ctx: &LaunchLogContext<'_>,
    parsed: &ParsedLaunchOptions,
    resolved: &ResolvedLaunchCommand,
    cwd: Option<&Path>,
) -> String {
    let timestamp = format_timestamp_utc(SystemTime::now());
    let mut lines = Vec::new();

    lines.push(format!(
        "[{timestamp}] [Storm Launcher {}] Starting game: {} (id: {})",
        ctx.launcher_version, ctx.game_title, ctx.game_id
    ));
    lines.push(format!(
        "[{timestamp}] Runner: {} ({})",
        ctx.runner_label, ctx.runner_path
    ));
    lines.push(format!("[{timestamp}] Executable: {}", ctx.executable));
    if let Some(dir) = cwd {
        lines.push(format!(
            "[{timestamp}] Working directory: {}",
            dir.to_string_lossy()
        ));
    }
    if let Some(prefix_dir) = ctx.prefix {
        lines.push(format!(
            "[{timestamp}] Prefix: {}",
            prefix_dir.to_string_lossy()
        ));
    } else {
        lines.push(format!("[{timestamp}] Prefix: N/A (native)"));
    }

    lines.push(String::new());
    lines.push("--- Parsed Launch Options ---".to_string());
    let raw_input = ctx
        .raw_launch_options
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| sanitize_raw_launch_options(s, parsed))
        .unwrap_or_else(|| "(none)".to_string());
    lines.push(format!("Raw input: {raw_input}"));

    if parsed.envs.is_empty() {
        lines.push("Env overrides: (none)".to_string());
    } else {
        lines.push("Env overrides:".to_string());
        for (key, value) in &parsed.envs {
            lines.push(format!("  {}={}", key, sanitize_env_value(key, value)));
        }
    }

    if resolved.envs.is_empty() {
        lines.push("Resolved envs: (none)".to_string());
    } else {
        lines.push("Resolved envs:".to_string());
        for (key, value) in &resolved.envs {
            lines.push(format!("  {}={}", key, sanitize_env_value(key, value)));
        }
    }

    let mut command_parts = Vec::with_capacity(1 + resolved.args.len());
    command_parts.push(format_log_value(&resolved.program));
    command_parts.extend(resolved.args.iter().map(|a| format_log_value(a)));
    lines.push("Resolved command:".to_string());
    lines.push(format!("  {}", command_parts.join(" ")));

    lines.push(String::new());
    lines.push("--- Process Output ---".to_string());

    let mut output = lines.join("\n");
    output.push('\n');
    output
}

fn build_process_command(resolved: &ResolvedLaunchCommand, cwd: Option<&Path>) -> Command {
    let mut cmd = Command::new(&resolved.program);
    cmd.args(&resolved.args);
    for (key, value) in &resolved.envs {
        cmd.env(key, value);
    }
    if let Some(dir) = cwd {
        cmd.current_dir(dir);
    }
    cmd
}

fn resolve_game_folder_path(raw: &str, home_dir: Option<&Path>) -> Result<PathBuf, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err("Путь к папке с игрой не указан".into());
    }

    let expanded = if let Some(rest) = trimmed.strip_prefix("~/") {
        let Some(home) = home_dir else {
            return Err("Не удалось определить домашнюю директорию пользователя".into());
        };
        home.join(rest)
    } else if trimmed == "~" {
        let Some(home) = home_dir else {
            return Err("Не удалось определить домашнюю директорию пользователя".into());
        };
        home.to_path_buf()
    } else {
        PathBuf::from(trimmed)
    };

    if !expanded.exists() {
        return Err(format!("Папка с игрой не найдена: {}", expanded.display()));
    }

    let target_dir = if expanded.is_file() {
        expanded
            .parent()
            .map(Path::to_path_buf)
            .ok_or_else(|| format!("Не удалось определить папку для файла: {}", expanded.display()))?
    } else {
        expanded
    };

    if !target_dir.is_dir() {
        return Err(format!("Указанный путь не является папкой: {}", target_dir.display()));
    }

    Ok(fs::canonicalize(&target_dir).unwrap_or(target_dir))
}

#[tauri::command]
pub fn open_game_folder(path: String) -> Result<(), String> {
    let home_dir = dirs::home_dir();
    let folder = resolve_game_folder_path(&path, home_dir.as_deref())?;
    let folder_str = folder.to_string_lossy();
    open_with_xdg(&folder_str)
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
        .env("SteamAppId", "0")
        .env("SteamGameId", "0")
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

async fn spawn_and_verify_runner(
    app: &AppHandle,
    game_id: &str,
    game_title: &str,
    exe_name: &str,
    runner_name: &str,
    mut cmd: Command,
    log_path: &Path,
    launch_summary: Option<&str>,
) -> Result<(), String> {
    let (stdout_stdio, stderr_stdio) = match open_launch_log(log_path, launch_summary) {
        Ok(handles) => handles,
        Err(err) => {
            return emit_error_and_err(app, game_id, "launch", "Запуск исполняемого файла", err);
        }
    };

    cmd.stdin(Stdio::null())
        .stdout(stdout_stdio)
        .stderr(stderr_stdio);
    configure_process_group(&mut cmd);

    let started_at = Instant::now();
    let mut child = match cmd.spawn() {
        Ok(child) => child,
        Err(err) => {
            append_launch_log_event(
                log_path,
                &format!("Failed to spawn process via {runner_name}: {err}"),
            );
            return emit_error_and_err(
                app,
                game_id,
                "launch",
                "Запуск исполняемого файла",
                format!("Не удалось запустить '{game_title}' через {runner_name}: {err}"),
            );
        }
    };

    let pid = child.id();
    append_launch_log_event(
        log_path,
        &format!("Spawned process group (pid: {pid}, pgid: {pid})"),
    );

    let mut exited_early_code: Option<Option<i32>> = None;
    for _ in 0..5 {
        tokio::time::sleep(Duration::from_millis(100)).await;
        if let Ok(Some(status)) = child.try_wait() {
            let elapsed = started_at.elapsed();
            let code_label = format_exit_status(status);
            append_launch_log_event(
                log_path,
                &format!(
                    "Process exited (code: {code_label}, runtime: {})",
                    format_runtime(elapsed)
                ),
            );
            if !status.success() {
                let base_msg = format!(
                    "Процесс {runner_name} завершился сразу после запуска (код {code_label})"
                );
                let error_msg = match read_launch_log_tail(log_path, 6, 600) {
                    Some(tail) => format!("{base_msg}.\nПоследние строки launch.log:\n{tail}"),
                    None => format!("{base_msg}. Лог: {}", log_path.display()),
                };
                return emit_error_and_err(
                    app,
                    game_id,
                    "launch",
                    "Запуск исполняемого файла",
                    error_msg,
                );
            }
            exited_early_code = Some(status.code());
            break;
        }
    }

    record_launch(app, game_id);
    if exited_early_code.is_none() {
        spawn_exit_monitor(
            app.clone(),
            game_id.to_string(),
            child,
            Some(log_path.to_path_buf()),
            started_at,
        );
    }

    emit_progress(
        app,
        game_id,
        "launch",
        100,
        "Запуск исполняемого файла",
        exe_name,
        None,
    );
    emit_started(app, game_id, "Запуск исполняемого файла", exe_name);

    if let Some(code) = exited_early_code {
        emit_game_exited(app, game_id, code);
    }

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

    let parsed_options = match parse_launch_options(launch_args.as_deref()) {
        Ok(options) => options,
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

    if let Err(err) = fs::create_dir_all(&prefix_dir) {
        return emit_error_and_err(
            app,
            &game.id,
            "prefix",
            "Создание изолированной среды",
            format!(
                "Не удалось создать директорию префикса '{}': {err}",
                prefix_dir.display()
            ),
        );
    }

    let log_path = prefix_dir.join("launch.log");

    if let Some(umu_run_path) = find_umu_run() {
        let pfx_dir = prefix_dir.join("pfx");
        let step_title = if pfx_dir.exists() {
            "Подготовка изолированной среды"
        } else {
            "Создание изолированной среды"
        };
        let next_step = Some(LaunchStepInfo {
            title: "Запуск исполняемого файла".to_string(),
            subtitle: exe_name.clone(),
            progress: 0,
        });

        emit_progress(
            app,
            &game.id,
            "prefix",
            100,
            step_title,
            &prefix_subtitle,
            next_step,
        );

        emit_progress(
            app,
            &game.id,
            "launch",
            20,
            "Запуск исполняемого файла",
            &exe_name,
            None,
        );

        let base_program = umu_run_path.to_string_lossy().into_owned();
        let base_args = vec![exe_path.to_string_lossy().into_owned()];
        let default_envs = [
            ("PROTONPATH", layer_path.to_string()),
            ("WINEPREFIX", pfx_dir.to_string_lossy().into_owned()),
            ("GAMEID", "0".to_string()),
            ("STORE", "none".to_string()),
        ];
        let resolved =
            resolve_launch_command(&base_program, &base_args, &default_envs, &parsed_options);
        let cwd = exe_path.parent();
        let launcher_version = app.package_info().version.to_string();
        let exe_str = exe_path.to_string_lossy();
        let log_ctx = LaunchLogContext {
            launcher_version: &launcher_version,
            game_title: &game.title,
            game_id: &game.id,
            runner_label: &format!("umu-run / {}", layer.name),
            runner_path: &base_program,
            executable: &exe_str,
            prefix: Some(&prefix_dir),
            raw_launch_options: launch_args.as_deref(),
        };
        let summary = format_launch_summary(&log_ctx, &parsed_options, &resolved, cwd);
        let cmd = build_process_command(&resolved, cwd);

        return spawn_and_verify_runner(
            app,
            &game.id,
            &game.title,
            &exe_name,
            "umu-run",
            cmd,
            &log_path,
            Some(&summary),
        )
        .await;
    }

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

    let base_program = proton_bin.to_string_lossy().into_owned();
    let base_args = vec!["run".to_string(), exe_path.to_string_lossy().into_owned()];
    let default_envs = [
        (
            "STEAM_COMPAT_DATA_PATH",
            prefix_dir.to_string_lossy().into_owned(),
        ),
        (
            "STEAM_COMPAT_CLIENT_INSTALL_PATH",
            client_install_path.to_string_lossy().into_owned(),
        ),
        ("SteamAppId", "0".to_string()),
        ("SteamGameId", "0".to_string()),
    ];
    let resolved =
        resolve_launch_command(&base_program, &base_args, &default_envs, &parsed_options);
    let cwd = exe_path.parent();
    let launcher_version = app.package_info().version.to_string();
    let exe_str = exe_path.to_string_lossy();
    let log_ctx = LaunchLogContext {
        launcher_version: &launcher_version,
        game_title: &game.title,
        game_id: &game.id,
        runner_label: &layer.name,
        runner_path: &base_program,
        executable: &exe_str,
        prefix: Some(&prefix_dir),
        raw_launch_options: launch_args.as_deref(),
    };
    let summary = format_launch_summary(&log_ctx, &parsed_options, &resolved, cwd);
    let cmd = build_process_command(&resolved, cwd);

    spawn_and_verify_runner(
        app,
        &game.id,
        &game.title,
        &exe_name,
        "Proton",
        cmd,
        &log_path,
        Some(&summary),
    )
    .await
}

fn is_msi_path(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|ext| ext.eq_ignore_ascii_case("msi"))
}

fn collect_exe_files(dir: &Path, out: &mut HashSet<PathBuf>) {
    if !dir.is_dir() {
        return;
    }

    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };

    for entry in entries.flatten() {
        let Ok(file_type) = entry.file_type() else {
            continue;
        };
        if file_type.is_symlink() {
            continue;
        }

        let path = entry.path();
        if file_type.is_dir() {
            collect_exe_files(&path, out);
        } else if file_type.is_file()
            && path
                .extension()
                .and_then(|e| e.to_str())
                .is_some_and(|ext| ext.eq_ignore_ascii_case("exe"))
        {
            out.insert(path);
        }
    }
}

fn is_ignored_installer_exe(path: &Path, drive_c: &Path) -> bool {
    if let Ok(rel) = path.strip_prefix(drive_c) {
        let mut components = rel.components().peekable();
        if let Some(first) = components.peek() {
            if first
                .as_os_str()
                .to_str()
                .is_some_and(|s| s.eq_ignore_ascii_case("windows"))
            {
                return true;
            }
        }

        let dir_components: Vec<_> = rel.parent().into_iter().flat_map(|p| p.components()).collect();
        for comp in dir_components {
            if let Some(name) = comp.as_os_str().to_str() {
                let lower = name.to_ascii_lowercase();
                if lower == "temp"
                    || lower == "tmp"
                    || lower == "package cache"
                    || lower == "$recycle.bin"
                {
                    return true;
                }
            }
        }
    }

    let Some(file_name) = path.file_name().and_then(|n| n.to_str()) else {
        return true;
    };
    let lower = file_name.to_ascii_lowercase();

    lower.starts_with("unins")
        || lower.starts_with("uninstall")
        || lower.starts_with("uninst")
        || lower.starts_with("vcredist")
        || lower.starts_with("vc_redist")
        || lower == "dxsetup.exe"
        || lower == "dxwebsetup.exe"
        || lower.starts_with("unitycrashhandler")
        || lower.starts_with("crashpad")
        || lower.starts_with("dotnet")
        || lower.starts_with("ue4prereqsetup")
        || lower.starts_with("ueprereqsetup")
}

fn normalize_alpha(input: &str) -> String {
    input
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .map(|c| c.to_ascii_lowercase())
        .collect()
}

fn is_secondary_tool_exe(path: &Path) -> bool {
    let lower_path = path.to_string_lossy().to_ascii_lowercase();
    const SECONDARY_MARKERS: [&str; 14] = [
        "server",
        "dedicated",
        "editor",
        "config",
        "settings",
        "benchmark",
        "updater",
        "helper",
        "redist",
        "directx",
        "physx",
        "openal",
        "crash",
        "report",
    ];
    SECONDARY_MARKERS
        .iter()
        .any(|marker| lower_path.contains(marker))
}

fn rank_discovered_exes(candidates: Vec<PathBuf>, drive_c: &Path, game_title: &str) -> Vec<String> {
    let norm_title = normalize_alpha(game_title);

    let mut scored: Vec<(i32, usize, u64, String)> = candidates
        .into_iter()
        .map(|path| {
            let secondary_penalty = if is_secondary_tool_exe(&path) { 100 } else { 0 };
            let stem = path
                .file_stem()
                .and_then(|s| s.to_str())
                .map(normalize_alpha)
                .unwrap_or_default();

            let title_bonus = if !norm_title.is_empty() && !stem.is_empty() {
                if stem == norm_title {
                    -50
                } else if stem.contains(&norm_title) || norm_title.contains(&stem) {
                    -25
                } else {
                    0
                }
            } else {
                0
            };

            let depth = path
                .strip_prefix(drive_c)
                .map(|rel| rel.components().count())
                .unwrap_or(99);
            let file_size = fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
            let path_str = path.to_string_lossy().into_owned();

            (secondary_penalty + title_bonus, depth, file_size, path_str)
        })
        .collect();

    scored.sort_by(|a, b| {
        a.0.cmp(&b.0)
            .then_with(|| a.1.cmp(&b.1))
            .then_with(|| b.2.cmp(&a.2))
            .then_with(|| a.3.cmp(&b.3))
    });

    scored.into_iter().map(|entry| entry.3).collect()
}

#[tauri::command]
pub async fn install_game(
    app: AppHandle,
    game: Game,
    compatibility_layer: Option<CompatibilityLayer>,
) -> Result<InstallGameResult, String> {
    let raw_installer = game
        .installer_path
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| game.executable_path.trim());

    let installer_path = Path::new(raw_installer);
    let installer_name = executable_display_name(raw_installer);

    if raw_installer.is_empty() || !installer_path.exists() {
        return Err(
            emit_error_and_err(
                &app,
                &game.id,
                "install",
                "Запуск установщика",
                format!("Файл установщика не найден: {raw_installer}"),
            )
            .unwrap_err(),
        );
    }

    let Some(layer) = compatibility_layer else {
        return Err(
            emit_error_and_err(
                &app,
                &game.id,
                "prefix",
                "Проверка слоя совместимости",
                "Не выбран слой совместимости Proton. Выберите или установите слой в настройках."
                    .into(),
            )
            .unwrap_err(),
        );
    };

    let layer_path = layer.path.trim();
    if layer_path.is_empty() {
        return Err(
            emit_error_and_err(
                &app,
                &game.id,
                "prefix",
                "Проверка слоя совместимости",
                format!(
                    "Выбранный слой «{}» не содержит пути к Proton. Установите Proton-GE или Proton-CachyOS в Настройки → Слои совместимости.",
                    layer.name
                ),
            )
            .unwrap_err(),
        );
    }

    let proton_bin = Path::new(layer_path).join("proton");
    if !proton_bin.exists() {
        return Err(
            emit_error_and_err(
                &app,
                &game.id,
                "prefix",
                "Проверка слоя совместимости",
                format!("Не найден исполняемый файл Proton: {}", proton_bin.display()),
            )
            .unwrap_err(),
        );
    }

    let prefixes_root = match storm_prefixes_root() {
        Ok(root) => root,
        Err(err) => {
            return Err(
                emit_error_and_err(&app, &game.id, "prefix", "Создание изолированной среды", err)
                    .unwrap_err(),
            );
        }
    };

    let sanitized_id = sanitize_game_id(&game.id);
    let prefix_dir = prefixes_root.join(&sanitized_id);
    let prefix_subtitle = format!("StormLauncher/Prefixes/{sanitized_id}");

    if let Err(err) = fs::create_dir_all(&prefix_dir) {
        return Err(
            emit_error_and_err(
                &app,
                &game.id,
                "prefix",
                "Создание изолированной среды",
                format!(
                    "Не удалось создать директорию префикса '{}': {err}",
                    prefix_dir.display()
                ),
            )
            .unwrap_err(),
        );
    }

    let pfx_dir = prefix_dir.join("pfx");
    let drive_c_dir = pfx_dir.join("drive_c");
    let log_path = prefix_dir.join("launch.log");

    let mut pre_snapshot = HashSet::new();
    collect_exe_files(&drive_c_dir, &mut pre_snapshot);

    let install_next_step = Some(LaunchStepInfo {
        title: "Установка игры".to_string(),
        subtitle: installer_name.clone(),
        progress: 0,
    });

    let umu_run_opt = find_umu_run();
    let (mut cmd, runner_name) = if let Some(umu_run_path) = umu_run_opt {
        let prefix_title = if pfx_dir.exists() {
            "Подготовка изолированной среды"
        } else {
            "Создание изолированной среды"
        };
        emit_progress(
            &app,
            &game.id,
            "prefix",
            100,
            prefix_title,
            &prefix_subtitle,
            install_next_step.clone(),
        );

        let mut command = Command::new(&umu_run_path);
        if is_msi_path(installer_path) {
            command.arg("msiexec").arg("/i").arg(installer_path);
        } else {
            command.arg(installer_path);
        }
        command
            .env("PROTONPATH", layer_path)
            .env("WINEPREFIX", &pfx_dir)
            .env("GAMEID", "0")
            .env("STORE", "none");
        (command, "umu-run")
    } else {
        let client_install_path = match resolve_steam_compat_client_path() {
            Ok(path) => path,
            Err(err) => {
                return Err(emit_error_and_err(
                    &app,
                    &game.id,
                    "prefix",
                    "Создание изолированной среды",
                    err,
                )
                .unwrap_err());
            }
        };

        let step_title_for_error = if pfx_dir.exists() {
            "Обновление изолированной среды"
        } else {
            "Создание изолированной среды"
        };

        if let Err(err) = ensure_proton_prefix(
            &app,
            &game.id,
            &proton_bin,
            &layer.id,
            &prefix_dir,
            &prefix_subtitle,
            &client_install_path,
            &installer_name,
        )
        .await
        {
            return Err(
                emit_error_and_err(&app, &game.id, "prefix", step_title_for_error, err)
                    .unwrap_err(),
            );
        }

        let mut command = Command::new(&proton_bin);
        command.arg("run");
        if is_msi_path(installer_path) {
            command.arg("msiexec").arg("/i").arg(installer_path);
        } else {
            command.arg(installer_path);
        }
        command
            .env("STEAM_COMPAT_DATA_PATH", &prefix_dir)
            .env("STEAM_COMPAT_CLIENT_INSTALL_PATH", &client_install_path)
            .env("SteamAppId", "0")
            .env("SteamGameId", "0");
        (command, "Proton")
    };

    if let Some(parent) = installer_path.parent() {
        cmd.current_dir(parent);
    }

    let (stdout_stdio, stderr_stdio) = match open_launch_log(&log_path, None) {
        Ok(handles) => handles,
        Err(err) => {
            return Err(
                emit_error_and_err(&app, &game.id, "install", "Запуск установщика", err)
                    .unwrap_err(),
            );
        }
    };

    cmd.stdin(Stdio::null())
        .stdout(stdout_stdio)
        .stderr(stderr_stdio);

    emit_progress(
        &app,
        &game.id,
        "install",
        35,
        "Выполнение установщика",
        &installer_name,
        Some(LaunchStepInfo {
            title: "Поиск исполняемого файла".to_string(),
            subtitle: format!("{prefix_subtitle}/pfx"),
            progress: 0,
        }),
    );

    let mut child = match cmd.spawn() {
        Ok(child) => child,
        Err(err) => {
            return Err(emit_error_and_err(
                &app,
                &game.id,
                "install",
                "Запуск установщика",
                format!(
                    "Не удалось запустить установщик '{}' через {runner_name}: {err}",
                    game.title
                ),
            )
            .unwrap_err());
        }
    };

    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) => {
                tokio::time::sleep(Duration::from_millis(250)).await;
            }
            Err(err) => {
                return Err(emit_error_and_err(
                    &app,
                    &game.id,
                    "install",
                    "Выполнение установщика",
                    format!("Ошибка ожидания установщика: {err}"),
                )
                .unwrap_err());
            }
        }
    };

    if !status.success() {
        let code_label = format_exit_status(status);
        let base_msg = format!("Установщик завершился с кодом {code_label}");
        let error_msg = match read_launch_log_tail(&log_path, 6, 600) {
            Some(tail) => format!("{base_msg}.\nПоследние строки launch.log:\n{tail}"),
            None => format!("{base_msg}. Лог: {}", log_path.display()),
        };
        return Err(
            emit_error_and_err(&app, &game.id, "install", "Выполнение установщика", error_msg)
                .unwrap_err(),
        );
    }

    emit_progress(
        &app,
        &game.id,
        "install",
        85,
        "Поиск исполняемого файла",
        &prefix_subtitle,
        None,
    );

    let mut post_snapshot = HashSet::new();
    collect_exe_files(&drive_c_dir, &mut post_snapshot);

    let new_candidates: Vec<PathBuf> = post_snapshot
        .into_iter()
        .filter(|path| !pre_snapshot.contains(path) && !is_ignored_installer_exe(path, &drive_c_dir))
        .collect();

    let ranked = rank_discovered_exes(new_candidates, &drive_c_dir, &game.title);

    emit_progress(
        &app,
        &game.id,
        "install",
        100,
        "Установка завершена",
        ranked
            .first()
            .map(|p| executable_display_name(p))
            .unwrap_or_else(|| installer_name.clone()),
        None,
    );

    if ranked.is_empty() {
        return Ok(InstallGameResult {
            success: false,
            executable_path: None,
            discovered_exes: Vec::new(),
            cancelled_or_empty: true,
            message: Some(
                "Установщик завершился, но исполняемые файлы игры не найдены. Вы можете запустить установку повторно или указать .exe вручную в настройках."
                    .into(),
            ),
        });
    }

    Ok(InstallGameResult {
        success: true,
        executable_path: ranked.first().cloned(),
        discovered_exes: ranked,
        cancelled_or_empty: false,
        message: None,
    })
}

#[tauri::command]
pub async fn launch_game(
    app: AppHandle,
    running_state: State<'_, RunningGamesState>,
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

    if running_state.is_running(&game.id) {
        return emit_error_and_err(
            &app,
            &game.id,
            "launch",
            "Запуск исполняемого файла",
            "Игра уже запущена.".into(),
        );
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

    let parsed_options = match parse_launch_options(launch_args.as_deref()) {
        Ok(options) => options,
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
        let base_program = target_path.to_string_lossy().into_owned();
        let resolved = resolve_launch_command(&base_program, &[], &[], &parsed_options);
        let cwd = target_path.parent();
        let launcher_version = app.package_info().version.to_string();
        let log_ctx = LaunchLogContext {
            launcher_version: &launcher_version,
            game_title: &game.title,
            game_id: &game.id,
            runner_label: "Native",
            runner_path: &base_program,
            executable: &base_program,
            prefix: None,
            raw_launch_options: launch_args.as_deref(),
        };
        let summary = format_launch_summary(&log_ctx, &parsed_options, &resolved, cwd);
        let log_path_opt = launch_log_path(&game.id).ok();
        let (stdout_stdio, stderr_stdio) = if let Some(ref lp) = log_path_opt {
            if let Some(parent) = lp.parent() {
                let _ = fs::create_dir_all(parent);
            }
            match open_launch_log(lp, Some(&summary)) {
                Ok(handles) => handles,
                Err(_) => (Stdio::null(), Stdio::null()),
            }
        } else {
            (Stdio::null(), Stdio::null())
        };

        let mut cmd = build_process_command(&resolved, cwd);
        cmd.stdin(Stdio::null())
            .stdout(stdout_stdio)
            .stderr(stderr_stdio);
        configure_process_group(&mut cmd);
        let started_at = Instant::now();
        match cmd.spawn() {
            Ok(child) => {
                record_launch(&app, &game.id);
                if let Some(ref lp) = log_path_opt {
                    let pid = child.id();
                    append_launch_log_event(
                        lp,
                        &format!("Spawned process group (pid: {pid}, pgid: {pid})"),
                    );
                }
                spawn_exit_monitor(
                    app.clone(),
                    game.id.clone(),
                    child,
                    log_path_opt,
                    started_at,
                );
            }
            Err(err) => {
                if let Some(ref lp) = log_path_opt {
                    append_launch_log_event(
                        lp,
                        &format!("Failed to spawn native process: {err}"),
                    );
                }
                return emit_error_and_err(
                    &app,
                    &game.id,
                    "launch",
                    "Запуск исполняемого файла",
                    format!("Не удалось запустить '{}': {err}", game.title),
                );
            }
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn unique_temp_dir(label: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("storm_launcher_test_{label}_{nanos}"));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[cfg(unix)]
    fn create_exec_file(path: &Path) {
        use std::os::unix::fs::PermissionsExt;
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        fs::write(path, "#!/bin/sh\nexit 0\n").unwrap();
        let mut perms = fs::metadata(path).unwrap().permissions();
        perms.set_mode(0o755);
        fs::set_permissions(path, perms).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn find_umu_run_respects_priority_order() {
        let root = unique_temp_dir("umu_order");
        let path_bin_dir = root.join("bin");
        let home = root.join("home");

        let lutris_native = home.join(".local/share/lutris/runtime/umu/umu-run");
        create_exec_file(&lutris_native);
        assert_eq!(
            find_umu_run_with(None, Some(&home)),
            Some(lutris_native.clone())
        );

        let heroic_flatpak =
            home.join(".var/app/com.heroicgameslauncher.hgl/config/heroic/tools/runtimes/umu/umu-run");
        create_exec_file(&heroic_flatpak);
        assert_eq!(
            find_umu_run_with(None, Some(&home)),
            Some(heroic_flatpak.clone())
        );

        let storm_umu = home.join("Storm Launcher/Runtimes/umu/umu-run");
        create_exec_file(&storm_umu);
        assert_eq!(find_umu_run_with(None, Some(&home)), Some(storm_umu.clone()));

        let path_umu = path_bin_dir.join("umu-run");
        create_exec_file(&path_umu);
        assert_eq!(
            find_umu_run_with(Some(path_bin_dir.as_os_str()), Some(&home)),
            Some(path_umu)
        );

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn read_launch_log_tail_extracts_last_meaningful_lines() {
        let root = unique_temp_dir("log_tail");
        let log_path = root.join("launch.log");

        fs::write(&log_path, "\n   \n\n").unwrap();
        assert_eq!(read_launch_log_tail(&log_path, 5, 500), None);

        fs::write(
            &log_path,
            "line 1\n\nline 2\n  line 3  \nline 4\n   \nline 5\n",
        )
        .unwrap();
        assert_eq!(
            read_launch_log_tail(&log_path, 3, 500),
            Some("line 3\nline 4\nline 5".to_string())
        );

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn filters_and_ranks_discovered_installer_exes() {
        let root = unique_temp_dir("discover_exes");
        let drive_c = root.join("pfx/drive_c");

        let windows_exe = drive_c.join("windows/system32/cmd.exe");
        let unins_exe = drive_c.join("Games/Moonlit Ronin/unins000.exe");
        let vcredist_exe = drive_c.join("Games/Moonlit Ronin/Redist/vcredist_x64.exe");
        let crash_exe = drive_c.join("Games/Moonlit Ronin/UnityCrashHandler64.exe");
        let config_exe = drive_c.join("Games/Moonlit Ronin/Tools/SettingsConfig.exe");
        let game_exe = drive_c.join("Games/Moonlit Ronin/Moonlit_Ronin.exe");

        for path in [
            &windows_exe,
            &unins_exe,
            &vcredist_exe,
            &crash_exe,
            &config_exe,
            &game_exe,
        ] {
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, b"MZ").unwrap();
        }

        let mut all = HashSet::new();
        collect_exe_files(&drive_c, &mut all);
        let filtered: Vec<PathBuf> = all
            .into_iter()
            .filter(|p| !is_ignored_installer_exe(p, &drive_c))
            .collect();

        let ranked = rank_discovered_exes(filtered, &drive_c, "Moonlit Ronin");
        assert_eq!(ranked.len(), 2);
        assert_eq!(ranked[0], game_exe.to_string_lossy());
        assert_eq!(ranked[1], config_exe.to_string_lossy());

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn parse_launch_options_handles_env_quotes_and_spaces() {
        let raw = r#"PROTON_LOG=1 DXVK_HUD="fps,compiler" SINGLE='hello world' ESC=foo\ bar QUOTED="a \"b\" c" WINEDLLOVERRIDES=dinput8=n,b EMPTY="" %command% --path "/home/user/My Games/Moonlit Ronin" -dx11"#;
        let parsed = parse_launch_options(Some(raw)).unwrap();

        assert!(parsed.used_command_placeholder);
        assert!(parsed.wrapper_args.is_empty());
        assert_eq!(
            parsed.envs,
            vec![
                ("PROTON_LOG".to_string(), "1".to_string()),
                ("DXVK_HUD".to_string(), "fps,compiler".to_string()),
                ("SINGLE".to_string(), "hello world".to_string()),
                ("ESC".to_string(), "foo bar".to_string()),
                ("QUOTED".to_string(), "a \"b\" c".to_string()),
                ("WINEDLLOVERRIDES".to_string(), "dinput8=n,b".to_string()),
                ("EMPTY".to_string(), String::new()),
            ]
        );
        assert_eq!(
            parsed.game_args,
            vec![
                "--path".to_string(),
                "/home/user/My Games/Moonlit Ronin".to_string(),
                "-dx11".to_string(),
            ]
        );
    }

    #[test]
    fn parse_launch_options_preserves_windows_backslashes_in_double_quotes() {
        let raw = r#"GAME_CFG="C:\Program Files\My Game\config.ini" %command% -cfg "C:\My Games\user.ini""#;
        let parsed = parse_launch_options(Some(raw)).unwrap();

        assert_eq!(
            parsed.envs,
            vec![(
                "GAME_CFG".to_string(),
                r"C:\Program Files\My Game\config.ini".to_string()
            )]
        );
        assert_eq!(
            parsed.game_args,
            vec!["-cfg".to_string(), r"C:\My Games\user.ini".to_string()]
        );
    }

    #[test]
    fn parse_launch_options_supports_wrapper_and_missing_command_fallback() {
        let with_wrapper = parse_launch_options(Some(
            r#"MANGOHUD=1 "/opt/My Tools/gamemoderun" -v %command% --windowed"#,
        ))
        .unwrap();
        assert!(with_wrapper.used_command_placeholder);
        assert_eq!(
            with_wrapper.envs,
            vec![("MANGOHUD".to_string(), "1".to_string())]
        );
        assert_eq!(
            with_wrapper.wrapper_args,
            vec!["/opt/My Tools/gamemoderun".to_string(), "-v".to_string()]
        );
        assert_eq!(with_wrapper.game_args, vec!["--windowed".to_string()]);

        let resolved_wrapper = resolve_launch_command(
            "/usr/bin/umu-run",
            &["/home/user/My Games/Game.exe".to_string()],
            &[("GAMEID", "0".to_string())],
            &with_wrapper,
        );
        assert_eq!(resolved_wrapper.program, "/opt/My Tools/gamemoderun");
        assert_eq!(
            resolved_wrapper.args,
            vec![
                "-v".to_string(),
                "/usr/bin/umu-run".to_string(),
                "/home/user/My Games/Game.exe".to_string(),
                "--windowed".to_string(),
            ]
        );
        assert!(resolved_wrapper.used_wrapper);

        let fallback = parse_launch_options(Some(
            r#"PROTON_LOG=1 --res "1920 1080" LATE_KEY=val"#,
        ))
        .unwrap();
        assert!(!fallback.used_command_placeholder);
        assert!(fallback.wrapper_args.is_empty());
        assert_eq!(
            fallback.envs,
            vec![("PROTON_LOG".to_string(), "1".to_string())]
        );
        assert_eq!(
            fallback.game_args,
            vec![
                "--res".to_string(),
                "1920 1080".to_string(),
                "LATE_KEY=val".to_string(),
            ]
        );

        let env_only = parse_launch_options(Some("PROTON_LOG=1")).unwrap();
        assert!(!env_only.used_command_placeholder);
        assert_eq!(env_only.envs, vec![("PROTON_LOG".to_string(), "1".to_string())]);
        assert!(env_only.game_args.is_empty());

        let quoted_eq = parse_launch_options(Some(r#""FOO=bar" --arg"#)).unwrap();
        assert!(quoted_eq.envs.is_empty());
        assert_eq!(
            quoted_eq.game_args,
            vec!["FOO=bar".to_string(), "--arg".to_string()]
        );
    }

    #[test]
    fn resolve_launch_command_overrides_defaults_without_duplicating() {
        let parsed = parse_launch_options(Some(
            r#"PROTONPATH="/custom/My Proton" GAMEID=umu-10 GAMEID=umu-42 CUSTOM_VAR="hello world" %command% -fullscreen"#,
        ))
        .unwrap();

        let defaults = [
            ("PROTONPATH", "/default/proton".to_string()),
            ("WINEPREFIX", "/home/user/Storm Launcher/Prefixes/game".to_string()),
            ("GAMEID", "0".to_string()),
            ("STORE", "none".to_string()),
        ];

        let resolved = resolve_launch_command(
            "/home/user/bin/umu-run",
            &["/home/user/Storm Launcher/Library/Moonlit Ronin/Moonlit_Ronin.exe".to_string()],
            &defaults,
            &parsed,
        );

        assert_eq!(resolved.envs.len(), 5);
        assert_eq!(
            resolved.envs,
            vec![
                ("PROTONPATH".to_string(), "/custom/My Proton".to_string()),
                (
                    "WINEPREFIX".to_string(),
                    "/home/user/Storm Launcher/Prefixes/game".to_string()
                ),
                ("GAMEID".to_string(), "umu-42".to_string()),
                ("STORE".to_string(), "none".to_string()),
                ("CUSTOM_VAR".to_string(), "hello world".to_string()),
            ]
        );
        assert_eq!(
            resolved.overridden_env_keys,
            vec!["PROTONPATH".to_string(), "GAMEID".to_string()]
        );
        assert_eq!(resolved.program, "/home/user/bin/umu-run");
        assert_eq!(
            resolved.args,
            vec![
                "/home/user/Storm Launcher/Library/Moonlit Ronin/Moonlit_Ronin.exe".to_string(),
                "-fullscreen".to_string(),
            ]
        );
    }

    #[test]
    fn parse_launch_options_rejects_malformed_inputs() {
        assert!(parse_launch_options(Some(r#"FOO="unclosed %command%"#)).is_err());
        assert!(parse_launch_options(Some("FOO='unclosed %command%")).is_err());
        assert!(parse_launch_options(Some(r"FOO=bar\")).is_err());
        assert!(parse_launch_options(Some("%command% --arg %command%")).is_err());
    }

    #[test]
    fn format_launch_summary_sanitizes_sensitive_values() {
        let raw = r#"API_TOKEN=supersecret GAMEID=umu-7 AUTH_HEADER="Bearer abc123" PROXY="http://user:pass@localhost:8080" %command% "/games/My Game/arg 1""#;
        let parsed = parse_launch_options(Some(raw)).unwrap();
        let resolved = resolve_launch_command(
            "/usr/bin/umu-run",
            &["/games/My Game/game.exe".to_string()],
            &[("GAMEID", "0".to_string())],
            &parsed,
        );

        let ctx = LaunchLogContext {
            launcher_version: "0.1.0",
            game_title: "Moonlit Ronin",
            game_id: "moonlit-ronin",
            runner_label: "umu-run",
            runner_path: "/usr/bin/umu-run",
            executable: "/games/My Game/game.exe",
            prefix: Some(Path::new("/home/user/Storm Launcher/Prefixes/moonlit-ronin")),
            raw_launch_options: Some(raw),
        };

        let summary = format_launch_summary(&ctx, &parsed, &resolved, Some(Path::new("/games/My Game")));
        assert!(summary.contains("[Storm Launcher 0.1.0] Starting game: Moonlit Ronin (id: moonlit-ronin)"));
        assert!(summary.contains("Runner: umu-run (/usr/bin/umu-run)"));
        assert!(summary.contains("Executable: /games/My Game/game.exe"));
        assert!(summary.contains("Working directory: /games/My Game"));
        assert!(summary.contains("Prefix: /home/user/Storm Launcher/Prefixes/moonlit-ronin"));
        assert!(summary.contains("--- Parsed Launch Options ---"));
        assert!(summary.contains("Raw input:"));
        assert!(summary.contains("Env overrides:"));
        assert!(summary.contains("Resolved envs:"));
        assert!(summary.contains("Resolved command:"));
        assert!(summary.contains("--- Process Output ---"));
        assert!(summary.contains("API_TOKEN=<redacted>"));
        assert!(summary.contains("AUTH_HEADER=<redacted>"));
        assert!(summary.contains("PROXY=<redacted>"));
        assert!(summary.contains("GAMEID=umu-7"));
        assert!(!summary.contains("supersecret"));
        assert!(!summary.contains("abc123"));
        assert!(!summary.contains("user:pass"));
    }

    #[test]
    fn read_and_append_launch_log_handles_missing_and_events() {
        let root = unique_temp_dir("read_append_log");
        let log_path = root.join("launch.log");

        assert_eq!(read_launch_log_from_path(&log_path).unwrap(), "");

        let _ = open_launch_log(&log_path, Some("header\n")).unwrap();
        append_launch_log_event(&log_path, "Spawned process group (pid: 42, pgid: 42)");
        append_launch_log_event(&log_path, "Process exited (code: 0, runtime: 1.5s)");

        let content = read_launch_log_from_path(&log_path).unwrap();
        assert!(content.starts_with("header\n"));
        assert!(content.contains("Spawned process group (pid: 42, pgid: 42)"));
        assert!(content.contains("Process exited (code: 0, runtime: 1.5s)"));

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn format_runtime_formats_seconds_minutes_and_hours() {
        assert_eq!(format_runtime(Duration::from_millis(1500)), "1.5s");
        assert_eq!(format_runtime(Duration::from_secs(75)), "1m 15s");
        assert_eq!(format_runtime(Duration::from_secs(3665)), "1h 1m 5s");
    }

    #[test]
    fn resolve_game_folder_path_handles_dirs_files_spaces_tilde_and_missing() {
        let root = unique_temp_dir("open_folder");
        let game_dir = root.join("Storm Launcher/Moonlit Ronin");
        let game_exe = game_dir.join("Moonlit_Ronin.exe");
        fs::create_dir_all(&game_dir).unwrap();
        fs::write(&game_exe, b"MZ").unwrap();

        let expected = fs::canonicalize(&game_dir).unwrap();
        assert_eq!(
            resolve_game_folder_path(&game_dir.to_string_lossy(), Some(&root)).unwrap(),
            expected
        );
        assert_eq!(
            resolve_game_folder_path(&game_exe.to_string_lossy(), Some(&root)).unwrap(),
            expected
        );
        assert_eq!(
            resolve_game_folder_path("~/Storm Launcher/Moonlit Ronin", Some(&root)).unwrap(),
            expected
        );
        assert!(resolve_game_folder_path("", Some(&root)).is_err());
        assert!(
            resolve_game_folder_path(&root.join("does_not_exist").to_string_lossy(), Some(&root))
                .is_err()
        );

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn session_completion_after_force_stop_is_counted_once() {
        let state = RunningGamesState::default();
        let mut stats = crate::local::GameStatistics::default();
        state.register("game", 42, None);
        // A force-stop and the monitor can both observe the same PID.
        for _ in 0..2 {
            if state.remove_if_pid("game", 42) {
                stats.add_session(65);
            }
        }
        state.register("game", 43, None);
        if state.remove_if_pid("game", 43) {
            stats.add_session(35);
        }
        assert_eq!(stats.play_time_seconds, 100);
    }

    #[test]
    fn running_games_state_respects_pid_ownership() {
        let state = RunningGamesState::default();
        assert!(!state.is_running("game-1"));

        state.register("game-1", 101, None);
        assert!(state.is_running("game-1"));
        assert_eq!(
            state.get("game-1"),
            Some(RunningGameProcess {
                pid: 101,
                pgid: 101,
                log_path: None,
            })
        );

        // Stale PID must not remove a newer process entry.
        assert!(!state.remove_if_pid("game-1", 99));
        assert!(state.is_running("game-1"));

        assert!(state.remove_if_pid("game-1", 101));
        assert!(!state.is_running("game-1"));
    }

    #[cfg(unix)]
    #[test]
    fn terminate_process_group_stops_child_tree() {
        let mut cmd = Command::new("sh");
        cmd.args(["-c", "sleep 30 & wait"])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        configure_process_group(&mut cmd);

        let mut child = cmd.spawn().unwrap();
        let entry = RunningGameProcess {
            pid: child.id(),
            pgid: child.id(),
            log_path: None,
        };

        assert!(is_process_group_alive(entry.pgid));
        terminate_process_group(&entry).unwrap();
        let _ = child.wait();
        assert!(!is_process_group_alive(entry.pgid));
    }
}
