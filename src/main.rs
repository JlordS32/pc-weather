#![windows_subsystem = "windows"]

#[cfg(windows)]
mod windows;

fn main() {
    #[cfg(windows)]
    windows::run();
    #[cfg(not(windows))]
    eprintln!("PC Weather runs on Windows only for now.");
}
