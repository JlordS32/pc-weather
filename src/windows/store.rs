use super::wide;
use pc_weather::settings::Settings;
use std::path::PathBuf;
use std::ptr::null_mut;
use windows_sys::Win32::System::Registry::{
    RegDeleteKeyValueW, RegGetValueW, RegSetKeyValueW, HKEY_CURRENT_USER, REG_SZ, RRF_RT_REG_SZ,
};

const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const RUN_NAME: &str = "PC Weather";

fn settings_file() -> Option<PathBuf> {
    Some(PathBuf::from(std::env::var_os("APPDATA")?).join("PC Weather").join("settings.txt"))
}

pub fn load() -> Settings {
    let text = settings_file().and_then(|file| std::fs::read_to_string(file).ok());
    Settings::from_text(&text.unwrap_or_default())
}

pub fn save(settings: &Settings) {
    let Some(file) = settings_file() else { return };
    if let Some(folder) = file.parent() {
        std::fs::create_dir_all(folder).ok();
    }
    std::fs::write(file, settings.to_text()).ok();
}

fn launch_line() -> Option<Vec<u16>> {
    Some(wide(&format!("\"{}\" auto", std::env::current_exe().ok()?.display())))
}

pub fn starts_with_windows() -> bool {
    let Some(ours) = launch_line() else { return false };
    let mut found = vec![0u16; ours.len()];
    let mut size = (found.len() * 2) as u32;
    let status = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            wide(RUN_KEY).as_ptr(),
            wide(RUN_NAME).as_ptr(),
            RRF_RT_REG_SZ,
            null_mut(),
            found.as_mut_ptr() as _,
            &mut size,
        )
    };
    status == 0 && found == ours
}

pub fn set_starts_with_windows(wanted: bool) {
    let (key, name) = (wide(RUN_KEY), wide(RUN_NAME));
    unsafe {
        match launch_line().filter(|_| wanted) {
            Some(line) => {
                let size = (line.len() * 2) as u32;
                RegSetKeyValueW(HKEY_CURRENT_USER, key.as_ptr(), name.as_ptr(), REG_SZ, line.as_ptr() as _, size);
            }
            None => {
                RegDeleteKeyValueW(HKEY_CURRENT_USER, key.as_ptr(), name.as_ptr());
            }
        }
    }
}
