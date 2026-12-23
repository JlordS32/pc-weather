use pc_weather::culprit::Process;
use std::fs;

pub fn list() -> Vec<Process> {
    let (tick, page) = unsafe { (libc::sysconf(libc::_SC_CLK_TCK) as f64, libc::sysconf(libc::_SC_PAGESIZE) as u64) };
    let Ok(folders) = fs::read_dir("/proc") else { return Vec::new() };
    let numbered = folders.flatten().filter_map(|folder| folder.file_name().to_str()?.parse::<u32>().ok());
    numbered
        .filter_map(|pid| look_at(pid, &fs::read_to_string(format!("/proc/{pid}/stat")).ok()?, tick, page))
        .collect()
}

fn look_at(pid: u32, line: &str, ticks_per_second: f64, page: u64) -> Option<Process> {
    let (before, after) = line.rsplit_once(')')?;
    let (_, name) = before.split_once('(')?;
    let facts: Vec<&str> = after.split_whitespace().collect();
    let fact = |index: usize| facts.get(index)?.parse::<u64>().ok();
    let (user, kernel, space, pages) = (fact(11)?, fact(12)?, fact(20)?, fact(21)?);
    let is_kernel_thread = space == 0;
    (!is_kernel_thread).then(|| Process {
        pid,
        name: name.into(),
        cpu_seconds: (user + kernel) as f64 / ticks_per_second,
        memory: pages * page,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn odd_names_and_kernel_threads_are_understood() {
        let line = "42 (Web (Content) 1) S 1 1 1 0 -1 0 0 0 0 0 250 50 0 0 20 0 9 0 7 9000 12 0";
        let process = look_at(42, line, 100.0, 4096).unwrap();
        assert_eq!((process.name.as_str(), process.cpu_seconds, process.memory), ("Web (Content) 1", 3.0, 49152));
        let thread = "7 (kworker/0:1) I 2 0 0 0 -1 0 0 0 0 0 250 50 0 0 20 0 1 0 7 0 0 0";
        assert!(look_at(7, thread, 100.0, 4096).is_none());
        assert!(look_at(7, "gibberish", 100.0, 4096).is_none());
    }

    #[test]
    fn this_very_process_is_found() {
        let ours = list().into_iter().find(|process| process.pid == std::process::id()).unwrap();
        assert!(ours.memory > 0);
    }
}
