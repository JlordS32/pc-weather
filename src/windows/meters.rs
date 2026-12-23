use super::wide;
use std::ptr::{null, null_mut};
use windows_sys::Win32::NetworkManagement::IpHelper::{FreeMibTable, GetIfTable2};
use windows_sys::Win32::System::Performance::{
    PdhAddEnglishCounterW, PdhCloseQuery, PdhCollectQueryData, PdhGetFormattedCounterArrayW, PdhOpenQueryW,
    PDH_CSTATUS_NEW_DATA, PDH_FMT_COUNTERVALUE_ITEM_W, PDH_FMT_DOUBLE, PDH_HCOUNTER, PDH_HQUERY,
};

pub struct DiskMeter {
    query: PDH_HQUERY,
    idle: PDH_HCOUNTER,
}

impl DiskMeter {
    pub fn new() -> Self {
        let (mut query, mut idle) = (null_mut(), null_mut());
        unsafe {
            PdhOpenQueryW(null(), 0, &mut query);
            PdhAddEnglishCounterW(query, wide(r"\PhysicalDisk(*)\% Idle Time").as_ptr(), 0, &mut idle);
            PdhCollectQueryData(query);
        }
        Self { query, idle }
    }

    pub fn read(&self) -> f32 {
        unsafe {
            if PdhCollectQueryData(self.query) != 0 {
                return 0.0;
            }
            let (mut bytes, mut count) = (0, 0);
            PdhGetFormattedCounterArrayW(self.idle, PDH_FMT_DOUBLE, &mut bytes, &mut count, null_mut());
            let mut space = vec![0u64; bytes as usize / 8 + 1];
            let items = space.as_mut_ptr() as *mut PDH_FMT_COUNTERVALUE_ITEM_W;
            if bytes == 0 || PdhGetFormattedCounterArrayW(self.idle, PDH_FMT_DOUBLE, &mut bytes, &mut count, items) != 0
            {
                return 0.0;
            }
            let values = std::slice::from_raw_parts(items, count as usize);
            let least_idle = values
                .iter()
                .filter(|item| item.FmtValue.CStatus <= PDH_CSTATUS_NEW_DATA)
                .map(|item| item.FmtValue.Anonymous.doubleValue)
                .fold(100.0, f64::min);
            (1.0 - least_idle / 100.0).clamp(0.0, 1.0) as f32
        }
    }
}

impl Drop for DiskMeter {
    fn drop(&mut self) {
        unsafe { PdhCloseQuery(self.query) };
    }
}

#[derive(Default)]
pub struct TrafficMeter {
    seen: Vec<(u64, u64)>,
}

impl TrafficMeter {
    pub fn read(&mut self, seconds: f32) -> f32 {
        let now = totals();
        let grown = now.iter().filter_map(|(id, total)| {
            let (_, before) = self.seen.iter().find(|(seen, _)| seen == id)?;
            Some(total.saturating_sub(*before))
        });
        let busiest = grown.max().unwrap_or(0);
        self.seen = now;
        busiest as f32 / seconds.max(0.1)
    }
}

fn totals() -> Vec<(u64, u64)> {
    unsafe {
        let mut table = null_mut();
        if GetIfTable2(&mut table) != 0 || table.is_null() {
            return Vec::new();
        }
        let rows = std::slice::from_raw_parts((*table).Table.as_ptr(), (*table).NumEntries as usize);
        let totals = rows.iter().map(|row| (row.InterfaceLuid.Value, row.InOctets + row.OutOctets)).collect();
        FreeMibTable(table as _);
        totals
    }
}
