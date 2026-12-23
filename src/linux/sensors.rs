use pc_weather::forecast::Readings;
use std::fs;
use std::path::Path;

const NOT_REAL_DISKS: [&str; 5] = ["loop", "ram", "zram", "dm-", "md"];

type Counts = Vec<(String, u64)>;

#[derive(Default)]
pub struct Sensors {
    processor: (u64, u64),
    disks: Counts,
    traffic: Counts,
}

impl Sensors {
    pub fn new() -> Self {
        let mut sensors = Self::default();
        sensors.read(1.0, 0.0);
        sensors
    }

    pub fn read(&mut self, seconds: f32, idle_seconds: f32) -> Readings {
        let file = |name: &str| fs::read_to_string(Path::new("/proc").join(name)).unwrap_or_default();
        let (rested, total) = processor(&file("stat"));
        let passed = total.saturating_sub(self.processor.1).max(1) as f32;
        let rest = rested.saturating_sub(self.processor.0) as f32;
        self.processor = (rested, total);

        let disks = disks(&file("diskstats"));
        let busy_milliseconds = most_grown(&self.disks, &disks) as f32;
        self.disks = disks;
        let traffic = traffic(&file("net/dev"));
        let bytes = most_grown(&self.traffic, &traffic) as f32;
        self.traffic = traffic;

        let seconds = seconds.max(0.1);
        Readings {
            cpu: (1.0 - rest / passed).clamp(0.0, 1.0),
            memory: memory(&file("meminfo")),
            disk: (busy_milliseconds / (seconds * 1000.0)).clamp(0.0, 1.0),
            traffic: bytes / seconds,
            idle_seconds,
        }
    }
}

fn most_grown(before: &Counts, now: &Counts) -> u64 {
    let grown = now.iter().filter_map(|(name, count)| {
        let (_, old) = before.iter().find(|(known, _)| known == name)?;
        Some(count.saturating_sub(*old))
    });
    grown.max().unwrap_or(0)
}

fn processor(stat: &str) -> (u64, u64) {
    let line = stat.lines().next().unwrap_or_default();
    let ticks: Vec<u64> = line.split_whitespace().skip(1).take(8).filter_map(|tick| tick.parse().ok()).collect();
    let rested = ticks.iter().skip(3).take(2).sum();
    (rested, ticks.iter().sum())
}

fn memory(meminfo: &str) -> f32 {
    let amount = |name: &str| {
        let line = meminfo.lines().find_map(|line| line.strip_prefix(name))?;
        line.split_whitespace().next()?.parse::<f32>().ok()
    };
    match (amount("MemTotal:"), amount("MemAvailable:")) {
        (Some(total), Some(free)) if total > 0.0 => (1.0 - free / total).clamp(0.0, 1.0),
        _ => 0.0,
    }
}

fn disks(diskstats: &str) -> Counts {
    let read = |line: &str| {
        let facts: Vec<&str> = line.split_whitespace().collect();
        let name = *facts.get(2)?;
        let is_real = !NOT_REAL_DISKS.iter().any(|kind| name.starts_with(kind));
        is_real.then_some((name.to_string(), facts.get(12)?.parse().ok()?))
    };
    diskstats.lines().filter_map(read).collect()
}

fn traffic(dev: &str) -> Counts {
    let read = |line: &str| {
        let (name, facts) = line.split_once(':')?;
        let facts: Vec<u64> = facts.split_whitespace().filter_map(|fact| fact.parse().ok()).collect();
        let name = name.trim();
        (name != "lo").then_some((name.to_string(), facts.first()? + facts.get(8)?))
    };
    dev.lines().filter_map(read).collect()
}

pub fn hour() -> u32 {
    unsafe {
        let now = libc::time(std::ptr::null_mut());
        let mut local: libc::tm = std::mem::zeroed();
        libc::localtime_r(&now, &mut local);
        local.tm_hour as u32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_kernels_files_are_understood() {
        assert_eq!(processor("cpu  10 0 20 60 10 0 0 0 5 0\ncpu0 1 1 1 1\n"), (70, 100));
        assert_eq!(memory("MemTotal: 1000 kB\nMemFree: 10 kB\nMemAvailable: 250 kB\n"), 0.75);
        assert_eq!(memory(""), 0.0);
        let stats = "8 0 sda 1 2 3 4 5 6 7 8 0 900 9\n7 0 loop0 1 2 3 4 5 6 7 8 0 900 9\n";
        assert_eq!(disks(stats), vec![("sda".into(), 900)]);
        let dev = "Inter-| Receive\n face |bytes\n    lo: 9 0 0 0 0 0 0 0 9 0\n  eth0: 100 1 0 0 0 0 0 0 50 1\n";
        assert_eq!(traffic(dev), vec![("eth0".into(), 150)]);
    }

    #[test]
    fn only_growth_since_last_time_counts() {
        let before = vec![("one".into(), 100), ("two".into(), 100)];
        let now = vec![("one".into(), 130), ("two".into(), 90), ("new".into(), 9000)];
        assert_eq!(most_grown(&before, &now), 30);
    }
}
