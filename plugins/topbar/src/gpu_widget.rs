//! Opt-in GPU counters. A slow or unsupported WMI provider must not block the taskbar.
use super::{Opt, opt};
use std::{collections::HashMap, sync::{Mutex, atomic::{AtomicBool, Ordering::Relaxed}}, time::{Duration, Instant}};

type Sample = (Option<u8>, Option<u64>);
static VALUE: Mutex<Sample> = Mutex::new((None, None));
static LAST: Mutex<Option<Instant>> = Mutex::new(None);
static BUSY: AtomicBool = AtomicBool::new(false);

/// Windows Task Manager's busiest-engine approach: add per-process usage of each
/// physical engine, not dissimilar engines/adapters. Never report more than 100%.
pub(super) fn busiest_engine(rows: &[(String, u64)]) -> Option<u8> {
    let mut engines = HashMap::<&str, u64>::new();
    for (name, value) in rows {
        let key = name.split_once("_luid_").map_or(name.as_str(), |(_, rest)| rest);
        let total = engines.entry(key).or_default();
        *total = total.saturating_add(*value);
    }
    engines.into_values().max().map(|pct| pct.min(100) as u8)
}

pub(super) fn sample() -> Sample {
    let (load, memory) = (opt(Opt::GpuWidget) != 0, opt(Opt::VramWidget) != 0);
    if !load && !memory { return (None, None); }
    let mut last = LAST.lock().unwrap();
    let now = Instant::now();
    if last.is_none_or(|t| now.duration_since(t) >= Duration::from_secs(3)) && !BUSY.swap(true, Relaxed) {
        *last = Some(now);
        if std::thread::Builder::new().name("gpu-counters".into()).spawn(move || {
            let sample = super::wmi::gpu_counters(load, memory);
            *VALUE.lock().unwrap() = sample;
            BUSY.store(false, Relaxed);
        }).is_err() {
            BUSY.store(false, Relaxed);
        }
    }
    *VALUE.lock().unwrap()
}

pub(super) fn vram_text(bytes: u64) -> String {
    let gib = bytes as f64 / 1073741824.0;
    format!("VRAM {:.1}G", gib)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn combines_processes_only_on_the_same_engine() {
        let rows = vec![
            ("pid_1_luid_A_phys_0_eng_0_engtype_3D".into(), 30),
            ("pid_2_luid_A_phys_0_eng_0_engtype_3D".into(), 35),
            ("pid_3_luid_A_phys_0_eng_1_engtype_Copy".into(), 55),
            ("pid_4_luid_B_phys_0_eng_0_engtype_3D".into(), 22),
        ];
        assert_eq!(busiest_engine(&rows), Some(65));
        assert_eq!(busiest_engine(&[]), None);
        assert_eq!(busiest_engine(&[("engine".into(), 120)]), Some(100));
        assert_eq!(vram_text(3 * 1073741824), "VRAM 3.0G");
    }
}
