use pc_weather::settings::Settings;
use std::fs;
use std::path::PathBuf;

fn config_folder() -> Option<PathBuf> {
    let chosen = std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from).filter(|folder| folder.is_absolute());
    chosen.or_else(|| Some(PathBuf::from(std::env::var_os("HOME")?).join(".config")))
}

fn write(file: PathBuf, text: &str) {
    if let Some(folder) = file.parent() {
        fs::create_dir_all(folder).ok();
    }
    fs::write(file, text).ok();
}

fn settings_file() -> Option<PathBuf> {
    Some(config_folder()?.join("pc-weather/settings.txt"))
}

pub fn load() -> Settings {
    let text = settings_file().and_then(|file| fs::read_to_string(file).ok());
    Settings::from_text(&text.unwrap_or_default())
}

pub fn save(settings: &Settings) {
    if let Some(file) = settings_file() {
        write(file, &settings.to_text());
    }
}

fn autostart_file() -> Option<PathBuf> {
    Some(config_folder()?.join("autostart/pc-weather.desktop"))
}

fn autostart_entry() -> Option<String> {
    let program = std::env::current_exe().ok()?;
    Some(format!("[Desktop Entry]\nType=Application\nName=PC Weather\nExec={} auto\n", quoted(program.to_str()?)))
}

fn quoted(program: &str) -> String {
    let escaped: String = program
        .chars()
        .map(|letter| match letter {
            '\\' => r"\\\\".into(),
            '"' | '`' | '$' => format!(r"\\{letter}"),
            '%' => "%%".into(),
            _ => letter.to_string(),
        })
        .collect();
    format!("\"{escaped}\"")
}

pub fn starts_at_login() -> bool {
    let found = autostart_file().and_then(|file| fs::read_to_string(file).ok());
    found.is_some() && found == autostart_entry()
}

pub fn set_starts_at_login(wanted: bool) {
    let Some(file) = autostart_file() else { return };
    match autostart_entry().filter(|_| wanted) {
        Some(entry) => write(file, &entry),
        None => {
            fs::remove_file(file).ok();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strange_folders_are_quoted() {
        assert_eq!(quoted("/opt/my apps/100%/pc-weather"), "\"/opt/my apps/100%%/pc-weather\"");
        assert_eq!(quoted("/a$b"), r#""/a\\$b""#);
    }
}
