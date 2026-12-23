use pc_weather::order::Order;
use pc_weather::shared::Shared;
use std::io::{Read, Write};
use std::os::fd::AsRawFd;
use std::os::linux::net::SocketAddrExt;
use std::os::unix::net::{SocketAddr, UnixListener, UnixStream};
use std::sync::Arc;
use std::time::Duration;

const LONGEST_WORD: u64 = 32;
const PATIENCE: Duration = Duration::from_secs(1);

fn number() -> Option<SocketAddr> {
    let display = std::env::var("DISPLAY").unwrap_or_default();
    let display = display.strip_suffix(".0").unwrap_or(&display);
    SocketAddr::from_abstract_name(format!("pc-weather {} {display}", unsafe { libc::getuid() })).ok()
}

pub fn pick_up() -> Option<UnixListener> {
    UnixListener::bind_addr(&number()?).ok()
}

pub fn pass_on(word: Option<&str>) -> bool {
    let Some(mut line) = number().and_then(|number| UnixStream::connect_addr(&number).ok()) else { return false };
    match word {
        Some(word) => line.write_all(word.as_bytes()).is_ok(),
        None => {
            println!("PC Weather is already running. Click the weather icon in the tray to change things.");
            true
        }
    }
}

fn is_ours(line: &UnixStream) -> bool {
    unsafe {
        let mut caller: libc::ucred = std::mem::zeroed();
        let mut size = std::mem::size_of::<libc::ucred>() as libc::socklen_t;
        let (kind, slot) = (libc::SO_PEERCRED, &raw mut caller);
        let answer = libc::getsockopt(line.as_raw_fd(), libc::SOL_SOCKET, kind, slot.cast(), &mut size);
        answer == 0 && caller.uid == libc::getuid()
    }
}

pub fn listen(phone: UnixListener, shared: Arc<Shared>) {
    std::thread::spawn(move || {
        for line in phone.incoming().flatten().filter(is_ours) {
            let mut word = String::new();
            line.set_read_timeout(Some(PATIENCE)).ok();
            line.take(LONGEST_WORD).read_to_string(&mut word).ok();
            if let Some(order) = Order::from_word(&word) {
                shared.give(order);
            }
        }
    });
}
