#![windows_subsystem = "windows"]

#[cfg(target_os = "linux")]
mod linux;
#[cfg(windows)]
mod windows;

fn main() {
    #[cfg(windows)]
    windows::run();
    #[cfg(target_os = "linux")]
    linux::run();
    #[cfg(not(any(windows, target_os = "linux")))]
    eprintln!("PC Weather runs on Windows and Linux.");
}
