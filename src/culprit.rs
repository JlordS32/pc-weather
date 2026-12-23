use std::collections::HashMap;
use std::time::Instant;

#[derive(Clone, Debug)]
pub struct Process {
    pub pid: u32,
    pub name: String,
    pub cpu_seconds: f64,
    pub memory: u64,
}

const LONGEST_NAME: usize = 30;

const WINDOWS_ITSELF: [&str; 12] = [
    "svchost",
    "System",
    "Registry",
    "Memory Compression",
    "dwm",
    "csrss",
    "lsass",
    "WmiPrvSE",
    "conhost",
    "sihost",
    "RuntimeBroker",
    "SearchIndexer",
];

const EVERYDAY_NAMES: [(&str, &str); 9] = [
    ("MsMpEng", "Windows Security"),
    ("TiWorker", "Windows Update"),
    ("TrustedInstaller", "Windows Update"),
    ("wuauclt", "Windows Update"),
    ("explorer", "File Explorer"),
    ("msedge", "Edge"),
    ("msedgewebview2", "Edge"),
    ("chrome", "Chrome"),
    ("firefox", "Firefox"),
];

fn everyday_name(name: &str) -> &str {
    if WINDOWS_ITSELF.contains(&name) {
        return "Windows";
    }
    EVERYDAY_NAMES.iter().find(|(known, _)| *known == name).map_or(name, |(_, everyday)| everyday)
}

fn shortened(name: &str) -> String {
    if name.chars().count() <= LONGEST_NAME {
        return name.into();
    }
    let start: String = name.chars().take(LONGEST_NAME - 3).collect();
    format!("{}...", start.trim_end())
}

#[derive(Default)]
pub struct Culprits {
    seen: HashMap<u32, f64>,
    last_read: Option<Instant>,
    pub busiest: Option<(String, f32)>,
    pub biggest: Option<String>,
}

impl Culprits {
    pub fn read(&mut self, processes: &[Process], now: Instant) {
        let cores = std::thread::available_parallelism().map_or(1, |count| count.get());
        let seconds = self.last_read.map_or(1.0, |then| (now - then).as_secs_f64());
        self.last_read = Some(now);
        let mut used: HashMap<&str, (f64, u64)> = HashMap::new();
        for process in processes {
            let before = self.seen.get(&process.pid).copied().unwrap_or(process.cpu_seconds);
            let total = used.entry(everyday_name(&process.name)).or_default();
            total.0 += (process.cpu_seconds - before).max(0.0);
            total.1 += process.memory;
        }
        let all = seconds.max(0.01) * cores as f64;
        self.busiest = used
            .iter()
            .max_by(|one, other| one.1 .0.total_cmp(&other.1 .0))
            .map(|(name, (cpu, _))| (shortened(name), (cpu / all).min(1.0) as f32))
            .filter(|(_, share)| !self.seen.is_empty() && *share > 0.01);
        self.biggest = used.iter().max_by_key(|(_, (_, memory))| *memory).map(|(name, _)| shortened(name));
        self.seen = processes.iter().map(|process| (process.pid, process.cpu_seconds)).collect();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    fn process(pid: u32, name: &str, cpu_seconds: f64, memory: u64) -> Process {
        Process { pid, name: name.into(), cpu_seconds, memory }
    }

    fn cores() -> f64 {
        std::thread::available_parallelism().unwrap().get() as f64
    }

    #[test]
    fn processes_with_the_same_name_count_together() {
        let (mut culprits, start) = (Culprits::default(), Instant::now());
        let part = cores() / 4.0;
        let first = [process(1, "chrome", 5.0, 30), process(2, "chrome", 9.0, 30), process(3, "game", 100.0, 50)];
        culprits.read(&first, start);
        assert_eq!(culprits.busiest, None);
        let then = [
            process(1, "chrome", 5.0 + part, 30),
            process(2, "chrome", 9.0 + part, 30),
            process(3, "game", 100.0 + part * 1.5, 50),
        ];
        culprits.read(&then, start + Duration::from_secs(1));
        assert_eq!(culprits.busiest, Some(("Chrome".into(), 0.5)));
        assert_eq!(culprits.biggest, Some("Chrome".into()));
    }

    #[test]
    fn endless_names_are_shortened() {
        assert_eq!(shortened("Visual Studio Code"), "Visual Studio Code");
        assert_eq!(shortened(&"é".repeat(170)), "é".repeat(27) + "...");
    }

    #[test]
    fn a_newcomer_is_not_blamed_for_its_past() {
        let (mut culprits, start) = (Culprits::default(), Instant::now());
        culprits.read(&[process(1, "old", 5.0, 1)], start);
        let then = [process(1, "old", 5.0 + cores(), 1), process(2, "new", 900.0, 1)];
        culprits.read(&then, start + Duration::from_secs(2));
        assert_eq!(culprits.busiest, Some(("old".into(), 0.5)));
    }
}
