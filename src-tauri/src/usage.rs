//! The PC's usage, as Task Manager shows it: the processor's busy share, the memory in use, the busiest graphics
//! engine, the busiest drive's active time and the busiest network link's throughput. The processor and the memory
//! come from two plain calls, the rest from Windows' performance counters, asked by their English names so a French
//! Windows answers too. A share needs two reads a moment apart: one sample once a line in the command bar asks for it, for its chip, and
//! while the gauges panel is open, a sample a second on a thread of its own, which ends as the panel closes. Nothing
//! runs at rest. A graphics engine's use is the count Windows keeps of the time it ran, so a laptop's sleeping second
//! card isn't asked anything. What it reads goes to the page and nowhere else: nothing is logged or stored.

use std::collections::HashMap;
use std::sync::Mutex;
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::time::Duration;

use serde::Serialize;
use tauri::{AppHandle, Emitter};

/// How often the open panel samples, as Task Manager does.
const EVERY: Duration = Duration::from_secs(1);

/// The bar's sample spans this: long enough for a fair share, short enough to come before its word is typed.
const GLANCE: Duration = Duration::from_millis(500);

/// One sample, `None` for what can't be read. Mirrored in src/lib/usage.ts.
#[derive(Clone, Default, Serialize)]
pub struct Load {
    /// The processor's busy share, in %.
    cpu: Option<f64>,
    /// The memory in use and all there is, in bytes.
    memory: Option<(u64, u64)>,
    /// The busiest graphics engine's use, in %, every app's together, as Task Manager shows it.
    gpu: Option<f64>,
    /// The busiest drive's active time, in %.
    disk: Option<f64>,
    /// The busiest network link's throughput, then its speed, in bits/s.
    network: Option<(f64, f64)>,
}

/// The open panel's thread, while there is one: dropping its sender ends it at once.
#[derive(Default)]
pub struct Usage(Mutex<Option<Sender<()>>>);

/// One sample, for the command bar's chip. Off the main thread: it spans `GLANCE`.
#[tauri::command]
pub async fn usage_sample() -> Load {
    tauri::async_runtime::spawn_blocking(|| {
        let mut sampler = Sampler::new();
        std::thread::sleep(GLANCE);
        sampler.read()
    })
    .await
    .unwrap_or_default()
}

/// Samples once a second as the gauges panel opens, each sample on usage://tick, and stops as it closes.
#[tauri::command]
pub fn usage(app: AppHandle, usage: tauri::State<'_, Usage>, open: bool) {
    let Ok(mut thread) = usage.0.lock() else {
        return;
    };
    if !open {
        *thread = None;
        return;
    }
    if thread.is_none() {
        let (tx, rx) = channel();
        *thread = Some(tx);
        std::thread::spawn(move || run(&app, &rx));
    }
}

/// Samples every `EVERY` until the panel closes. Sleeps in between: nothing else wakes it.
fn run(app: &AppHandle, stop: &Receiver<()>) {
    let mut sampler = Sampler::new();
    while matches!(stop.recv_timeout(EVERY), Err(RecvTimeoutError::Timeout)) {
        let _ = app.emit("usage://tick", sampler.read());
    }
}

/// The processor's busy share between two reads of its idle, kernel and user times. The kernel's time counts the
/// idle time too.
fn busy([idle0, kernel0, user0]: [u64; 3], [idle1, kernel1, user1]: [u64; 3]) -> Option<f64> {
    let idle = idle1.checked_sub(idle0)?;
    let all = kernel1
        .checked_sub(kernel0)?
        .checked_add(user1.checked_sub(user0)?)?;
    (all > 0).then(|| (100.0 * all.saturating_sub(idle) as f64 / all as f64).clamp(0.0, 100.0))
}

/// The busiest graphics engine's use, each engine's summed over the apps using it, as Task Manager does. An instance
/// is an app's use of one engine: `pid_1234_luid_0x00000000_0x0000D1B5_phys_0_eng_0_engtype_3D`.
fn busiest_engine(instances: &[(String, f64)]) -> Option<f64> {
    let mut engines = HashMap::<&str, f64>::new();
    for (name, value) in instances {
        let engine = name.find("luid_").map_or(name.as_str(), |at| &name[at..]);
        *engines.entry(engine).or_default() += value;
    }
    engines
        .into_values()
        .reduce(f64::max)
        .map(|n| n.clamp(0.0, 100.0))
}

/// The busiest drive's active time, from each one's idle share. `_Total` is their average, not a drive.
fn busiest_disk(idle: &[(String, f64)]) -> Option<f64> {
    idle.iter()
        .filter(|(name, _)| name != "_Total")
        .map(|(_, idle)| (100.0 - idle).clamp(0.0, 100.0))
        .reduce(f64::max)
}

/// The network link with the most traffic: its bytes/s as bits/s, and its speed, 0 when it gives none.
fn busiest_link(bytes: &[(String, f64)], speeds: &[(String, f64)]) -> Option<(f64, f64)> {
    let (name, bytes) = bytes.iter().max_by(|a, b| a.1.total_cmp(&b.1))?;
    let speed = speeds
        .iter()
        .find(|(n, _)| n == name)
        .map_or(0.0, |(_, s)| *s);
    Some((bytes * 8.0, speed))
}

#[cfg(not(windows))]
struct Sampler;

#[cfg(not(windows))]
impl Sampler {
    fn new() -> Self {
        Self
    }

    fn read(&mut self) -> Load {
        Load::default()
    }
}

#[cfg(windows)]
use win::Sampler;

#[cfg(windows)]
mod win {
    use std::ptr::{null, null_mut};

    use windows_sys::Win32::Foundation::FILETIME;
    use windows_sys::Win32::System::Performance::{
        PDH_CSTATUS_NEW_DATA, PDH_CSTATUS_VALID_DATA, PDH_FMT_COUNTERVALUE_ITEM_W, PDH_FMT_DOUBLE,
        PDH_HCOUNTER, PDH_HQUERY, PDH_MORE_DATA, PdhAddEnglishCounterW, PdhCloseQuery,
        PdhCollectQueryData, PdhGetFormattedCounterArrayW, PdhOpenQueryW,
    };
    use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
    use windows_sys::Win32::System::Threading::GetSystemTimes;

    use super::{Load, busiest_disk, busiest_engine, busiest_link, busy};

    /// What a sample reads twice: the processor's times and the counters, from `new` or the last `read`.
    pub(super) struct Sampler {
        times: Option<[u64; 3]>,
        query: Option<Query>,
    }

    impl Sampler {
        pub(super) fn new() -> Self {
            Self {
                times: times(),
                query: Query::open(),
            }
        }

        /// The usage since the last read. The memory is as it is now.
        pub(super) fn read(&mut self) -> Load {
            let now = times();
            let cpu = self.times.zip(now).and_then(|(then, now)| busy(then, now));
            self.times = now;
            let mut load = Load {
                cpu,
                memory: memory(),
                ..Load::default()
            };
            if let Some(query) = self.query.as_ref().filter(|q| q.collect()) {
                let values =
                    |counter: Option<PDH_HCOUNTER>| counter.map(values).unwrap_or_default();
                load.gpu = busiest_engine(&values(query.gpu));
                load.disk = busiest_disk(&values(query.disk));
                load.network = busiest_link(&values(query.bytes), &values(query.speed));
            }
            load
        }
    }

    /// The processor's idle, kernel and user times so far, in 100 ns.
    fn times() -> Option<[u64; 3]> {
        let [mut idle, mut kernel, mut user] = [FILETIME::default(); 3];
        (unsafe { GetSystemTimes(&mut idle, &mut kernel, &mut user) } != 0).then(|| {
            [idle, kernel, user]
                .map(|t| (u64::from(t.dwHighDateTime) << 32) | u64::from(t.dwLowDateTime))
        })
    }

    /// The memory in use and all there is, in bytes.
    fn memory() -> Option<(u64, u64)> {
        let mut status = MEMORYSTATUSEX {
            dwLength: u32::try_from(size_of::<MEMORYSTATUSEX>()).ok()?,
            ..Default::default()
        };
        (unsafe { GlobalMemoryStatusEx(&mut status) } != 0).then(|| {
            (
                status.ullTotalPhys.saturating_sub(status.ullAvailPhys),
                status.ullTotalPhys,
            )
        })
    }

    /// Windows' counters for the graphics engines, the drives and the network links, each with every instance. One
    /// that can't be added, as on a PC without a graphics card's driver, stays out.
    struct Query {
        handle: PDH_HQUERY,
        gpu: Option<PDH_HCOUNTER>,
        disk: Option<PDH_HCOUNTER>,
        bytes: Option<PDH_HCOUNTER>,
        speed: Option<PDH_HCOUNTER>,
    }

    impl Drop for Query {
        fn drop(&mut self) {
            unsafe { PdhCloseQuery(self.handle) };
        }
    }

    impl Query {
        /// Opens the counters and takes their first read.
        fn open() -> Option<Self> {
            let mut handle = null_mut();
            if unsafe { PdhOpenQueryW(null(), 0, &mut handle) } != 0 {
                return None;
            }
            let mut query = Self {
                handle,
                gpu: None,
                disk: None,
                bytes: None,
                speed: None,
            };
            query.gpu = query.add(r"\GPU Engine(*)\Utilization Percentage");
            query.disk = query.add(r"\PhysicalDisk(*)\% Idle Time");
            query.bytes = query.add(r"\Network Interface(*)\Bytes Total/sec");
            query.speed = query.add(r"\Network Interface(*)\Current Bandwidth");
            query.collect();
            Some(query)
        }

        /// A counter by its English path, whatever Windows' language.
        fn add(&self, path: &str) -> Option<PDH_HCOUNTER> {
            let path: Vec<u16> = path.encode_utf16().chain([0]).collect();
            let mut counter = null_mut();
            // SAFETY: `path` ends in its NUL and outlives the call.
            (unsafe { PdhAddEnglishCounterW(self.handle, path.as_ptr(), 0, &mut counter) } == 0)
                .then_some(counter)
        }

        fn collect(&self) -> bool {
            (unsafe { PdhCollectQueryData(self.handle) }) == 0
        }
    }

    type Item = PDH_FMT_COUNTERVALUE_ITEM_W;

    /// Each instance of a counter, by name, with its value between the last two reads. One new since the read
    /// before has none yet, and stays out.
    fn values(counter: PDH_HCOUNTER) -> Vec<(String, f64)> {
        let (mut size, mut count) = (0, 0);
        // Without a buffer, PDH only gives the size it needs.
        let asked = unsafe {
            PdhGetFormattedCounterArrayW(counter, PDH_FMT_DOUBLE, &mut size, &mut count, null_mut())
        };
        if asked != PDH_MORE_DATA {
            return Vec::new();
        }
        // The items, then their names, in `size` bytes: laid out as items, so they are aligned.
        let mut items = vec![Item::default(); (size as usize).div_ceil(size_of::<Item>())];
        // SAFETY: `items` holds at least the `size` bytes PDH asked for.
        let got = unsafe {
            PdhGetFormattedCounterArrayW(
                counter,
                PDH_FMT_DOUBLE,
                &mut size,
                &mut count,
                items.as_mut_ptr(),
            )
        };
        if got != 0 {
            return Vec::new();
        }
        items
            .iter()
            .take(count as usize)
            .filter(|item| {
                !item.szName.is_null()
                    && matches!(
                        item.FmtValue.CStatus,
                        PDH_CSTATUS_VALID_DATA | PDH_CSTATUS_NEW_DATA
                    )
            })
            .map(|item| {
                // SAFETY: PDH points each name at a NUL-ended string inside `items`, which outlives this, and fills
                // the double it was asked for.
                unsafe {
                    let name = item.szName;
                    let len = (0..).take_while(|&i| *name.add(i) != 0).count();
                    (
                        String::from_utf16_lossy(std::slice::from_raw_parts(name, len)),
                        item.FmtValue.Anonymous.doubleValue,
                    )
                }
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn named(values: &[(&str, f64)]) -> Vec<(String, f64)> {
        values.iter().map(|&(n, v)| (n.into(), v)).collect()
    }

    #[test]
    fn the_processor_is_busy_for_the_time_it_isnt_idle() {
        // 1 s on 4 cores: 40 000 000 units, 30 000 000 of them idle.
        assert_eq!(
            busy([100, 500, 200], [30_000_100, 30_000_500, 10_000_200]),
            Some(25.0)
        );
        assert_eq!(busy([0, 10, 10], [0, 20, 20]), Some(100.0));
        // No time passed, or a count went back.
        assert_eq!(busy([5, 10, 10], [5, 10, 10]), None);
        assert_eq!(busy([5, 10, 10], [4, 20, 20]), None);
    }

    #[test]
    fn the_busiest_engine_sums_its_apps() {
        // Two apps on the RTX's 3D engine, one on the Intel's, one copying.
        let rtx = "luid_0x00000000_0x000176EE_phys_0";
        let gpu: Vec<_> = [
            (format!("pid_2684_{rtx}_eng_0_engtype_3D"), 30.0),
            (format!("pid_3728_{rtx}_eng_0_engtype_3D"), 12.5),
            (
                "pid_3728_luid_0x00000000_0x00017657_phys_0_eng_0_engtype_3D".into(),
                40.0,
            ),
            (format!("pid_3728_{rtx}_eng_4_engtype_Copy"), 1.0),
        ]
        .into();
        assert_eq!(busiest_engine(&gpu), Some(42.5));
        // Rounding may take the sum past 100.
        let full = named(&[("pid_1_luid_a_eng_0", 60.0), ("pid_2_luid_a_eng_0", 60.0)]);
        assert_eq!(busiest_engine(&full), Some(100.0));
        assert_eq!(busiest_engine(&[]), None);
    }

    #[test]
    fn the_busiest_drive_is_the_least_idle() {
        let disks = named(&[("0 C:", 97.0), ("1 D:", 40.0), ("_Total", 68.5)]);
        assert_eq!(busiest_disk(&disks), Some(60.0));
        assert_eq!(busiest_disk(&named(&[("0 C:", 104.0)])), Some(0.0));
        assert_eq!(busiest_disk(&named(&[("_Total", 50.0)])), None);
    }

    #[test]
    fn the_busiest_link_has_the_most_traffic() {
        let bytes = named(&[("Intel[R] Wi-Fi 6E AX211", 125_000.0), ("Hyper-V", 0.0)]);
        let speeds = named(&[("Hyper-V", 1e10), ("Intel[R] Wi-Fi 6E AX211", 866e6)]);
        assert_eq!(busiest_link(&bytes, &speeds), Some((1e6, 866e6)));
        assert_eq!(busiest_link(&bytes, &[]), Some((1e6, 0.0)));
        assert_eq!(busiest_link(&[], &speeds), None);
    }

    #[test]
    fn speaks_the_page_shape() {
        // The same shape is in src/lib/usage.test.ts.
        let load = Load {
            cpu: Some(12.5),
            memory: Some((10_522_669_056, 34_359_738_368)),
            gpu: Some(37.0),
            disk: Some(3.0),
            network: None,
        };
        assert_eq!(
            serde_json::to_string(&load).ok().as_deref(),
            Some(
                r#"{"cpu":12.5,"memory":[10522669056,34359738368],"gpu":37.0,"disk":3.0,"network":null}"#
            )
        );
    }
}
