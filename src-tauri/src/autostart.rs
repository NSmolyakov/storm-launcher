use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

const AUTOSTART_FILE_NAME: &str = "storm-launcher.desktop";

fn autostart_file_path_from(
    xdg_config_home: Option<&Path>,
    home_dir: Option<&Path>,
) -> Result<PathBuf, String> {
    let config_dir = match xdg_config_home {
        Some(path) if !path.as_os_str().is_empty() && path.is_absolute() => path.to_path_buf(),
        _ => dirs::config_dir()
            .or_else(|| home_dir.map(|home| home.join(".config")))
            .ok_or_else(|| "Не удалось определить каталог конфигурации пользователя".to_string())?,
    };

    Ok(config_dir.join("autostart").join(AUTOSTART_FILE_NAME))
}

fn autostart_file_path() -> Result<PathBuf, String> {
    let xdg_config_home = std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from);
    let home_dir = dirs::home_dir();
    autostart_file_path_from(xdg_config_home.as_deref(), home_dir.as_deref())
}

fn quote_exec_arg(arg: &str) -> String {
    let needs_quoting = arg.is_empty()
        || arg.chars().any(|c| {
            matches!(
                c,
                ' ' | '\t'
                    | '\n'
                    | '"'
                    | '\''
                    | '\\'
                    | '>'
                    | '<'
                    | '~'
                    | '|'
                    | '&'
                    | ';'
                    | '$'
                    | '*'
                    | '?'
                    | '#'
                    | '('
                    | ')'
                    | '`'
            )
        });

    if !needs_quoting {
        return arg.to_string();
    }

    let mut escaped = String::with_capacity(arg.len() + 2);
    escaped.push('"');
    for ch in arg.chars() {
        if matches!(ch, '"' | '`' | '$' | '\\') {
            escaped.push('\\');
        }
        escaped.push(ch);
    }
    escaped.push('"');
    escaped
}

fn build_desktop_entry(exe_path: &Path) -> Result<String, String> {
    let exe_str = exe_path
        .to_str()
        .ok_or_else(|| "Путь к исполняемому файлу содержит некорректные символы UTF-8".to_string())?;
    let exec_value = quote_exec_arg(exe_str);

    Ok(format!(
        "[Desktop Entry]\nType=Application\nVersion=1.0\nName=Storm Launcher\nExec={exec_value}\nTerminal=false\nX-GNOME-Autostart-enabled=true\n"
    ))
}

fn is_hidden_desktop_entry(content: &str) -> bool {
    let mut in_desktop_entry = false;

    for raw_line in content.lines() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            in_desktop_entry = line == "[Desktop Entry]";
            continue;
        }
        if !in_desktop_entry {
            continue;
        }
        if let Some((key, value)) = line.split_once('=') {
            if key.trim() == "Hidden" && value.trim().eq_ignore_ascii_case("true") {
                return true;
            }
        }
    }

    false
}

fn is_autostart_enabled_at(path: &Path) -> Result<bool, String> {
    if !path.exists() {
        return Ok(false);
    }

    let content = fs::read_to_string(path)
        .map_err(|err| format!("Не удалось прочитать файл автозапуска {}: {err}", path.display()))?;

    Ok(!is_hidden_desktop_entry(&content))
}

fn set_autostart_enabled_at(path: &Path, enabled: bool, exe_path: &Path) -> Result<(), String> {
    if enabled {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|err| {
                format!(
                    "Не удалось создать каталог автозапуска {}: {err}",
                    parent.display()
                )
            })?;
        }

        let content = build_desktop_entry(exe_path)?;
        fs::write(path, content).map_err(|err| {
            format!(
                "Не удалось записать файл автозапуска {}: {err}",
                path.display()
            )
        })?;
        return Ok(());
    }

    match fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(err) if err.kind() == ErrorKind::NotFound => Ok(()),
        Err(err) => Err(format!(
            "Не удалось удалить файл автозапуска {}: {err}",
            path.display()
        )),
    }
}

#[tauri::command]
pub fn get_autostart_enabled() -> Result<bool, String> {
    let path = autostart_file_path()?;
    is_autostart_enabled_at(&path)
}

#[tauri::command]
pub fn set_autostart_enabled(enabled: bool) -> Result<(), String> {
    let path = autostart_file_path()?;
    let exe_path = std::env::current_exe()
        .map_err(|err| format!("Не удалось определить путь к исполняемому файлу: {err}"))?;
    set_autostart_enabled_at(&path, enabled, &exe_path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn create_temp_dir(label: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let dir = std::env::temp_dir().join(format!(
            "storm-launcher-autostart-test-{label}-{}-{nanos}",
            std::process::id()
        ));
        fs::create_dir_all(&dir).expect("create temp dir");
        dir
    }

    #[test]
    fn desktop_entry_quotes_paths_with_spaces() {
        let exe = Path::new("/opt/Storm Launcher/bin/storm launcher");
        let entry = build_desktop_entry(exe).expect("build desktop entry");

        assert!(entry.contains("[Desktop Entry]\n"));
        assert!(entry.contains("Name=Storm Launcher\n"));
        assert!(entry.contains("Exec=\"/opt/Storm Launcher/bin/storm launcher\"\n"));
        assert!(entry.contains("Terminal=false\n"));
        assert!(entry.contains("X-GNOME-Autostart-enabled=true\n"));
    }

    #[test]
    fn desktop_entry_keeps_simple_path_unquoted() {
        let exe = Path::new("/usr/bin/storm-launcher");
        let entry = build_desktop_entry(exe).expect("build desktop entry");

        assert!(entry.contains("Exec=/usr/bin/storm-launcher\n"));
    }

    #[test]
    fn enable_disable_and_hidden_in_temp_dir() {
        let temp_dir = create_temp_dir("toggle");
        let desktop_path = autostart_file_path_from(Some(&temp_dir), None)
            .expect("resolve autostart path");
        assert_eq!(
            desktop_path,
            temp_dir.join("autostart").join("storm-launcher.desktop")
        );

        let exe = Path::new("/tmp/My Apps/storm-launcher");

        assert!(!is_autostart_enabled_at(&desktop_path).expect("initial state"));

        set_autostart_enabled_at(&desktop_path, true, exe).expect("enable autostart");
        assert!(desktop_path.exists());
        assert!(is_autostart_enabled_at(&desktop_path).expect("enabled state"));

        let saved = fs::read_to_string(&desktop_path).expect("read saved desktop file");
        assert!(saved.contains("Exec=\"/tmp/My Apps/storm-launcher\"\n"));

        fs::write(&desktop_path, format!("{saved}Hidden=true\n")).expect("write hidden entry");
        assert!(!is_autostart_enabled_at(&desktop_path).expect("hidden state"));

        set_autostart_enabled_at(&desktop_path, false, exe).expect("disable autostart");
        assert!(!desktop_path.exists());
        assert!(!is_autostart_enabled_at(&desktop_path).expect("disabled state"));

        set_autostart_enabled_at(&desktop_path, false, exe)
            .expect("disable when already absent succeeds");

        let _ = fs::remove_dir_all(&temp_dir);
    }
}
