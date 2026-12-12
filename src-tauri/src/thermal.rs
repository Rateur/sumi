//! The PC's temperatures: each graphics card's, from DirectX's kernel interface (D3DKMT), and each NVMe drive's, from
//! its own sensor, without admin. The processor's needs a kernel driver, which Sumi never installs, so it isn't shown.
//! A graphics card is read only while Windows has it awake: a laptop's second card sleeps when nothing uses it, and a
//! query could wake it. Its power state comes from Windows' device list, without touching the card. Only NVMe drives
//! are read: a hard drive would spin up for it. The parts are read once as the command bar or the panel opens, and
//! every 60 s while the hot warning is on, which is the one thread Sumi runs at rest by choice: a part running hot
//! sends no event to wait for. With the warning off, nothing runs. What it reads goes to the page and nowhere else:
//! nothing is logged or stored.

use std::collections::HashMap;
use std::sync::Mutex;
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::time::Duration;

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};

/// How often the parts are read while the warning is on.
const EVERY: Duration = Duration::from_secs(60);

/// The warning comes after this many reads in a row at or above the line, and again only once the part has been
/// this many °C under it.
const READS: u8 = 2;
const COOLED: i16 = 5;

/// The line a part warns at when it gives none of its own, in °C.
const GPU: i16 = 85;
const DRIVE: i16 = 70;

/// What a part is, for its glyph and its word. Mirrored in src/lib/thermal.ts.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Gpu,
    Drive,
}

/// A part's temperature in °C, and the line it warns at by itself: its own warning, or `GPU` or `DRIVE` when it gives
/// none. Mirrored in src/lib/thermal.ts.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Part {
    name: String,
    kind: Kind,
    celsius: i16,
    warning: i16,
}

/// Each part's run of reads at or above the line, and whether it warned since it last cooled, by its name and its
/// place among the parts of that name: two drives of one model stay apart.
#[derive(Default)]
struct Watch(HashMap<(String, usize), (u8, bool)>);

impl Watch {
    /// The parts to warn about after this reading, at `hot` °C, or at each one's own line without it. A part out of
    /// the reading, as a graphics card gone to sleep, starts again.
    fn read(&mut self, parts: &[Part], hot: Option<u8>) -> Vec<Part> {
        let mut before = std::mem::take(&mut self.0);
        let mut warn = Vec::new();
        for (i, part) in parts.iter().enumerate() {
            let twin = parts[..i].iter().filter(|p| p.name == part.name).count();
            let key = (part.name.clone(), twin);
            let (mut run, mut warned) = before.remove(&key).unwrap_or_default();
            let line = hot.map_or(part.warning, i16::from);
            if part.celsius >= line {
                run = run.saturating_add(1);
                if run >= READS && !std::mem::replace(&mut warned, true) {
                    warn.push(part.clone());
                }
            } else {
                run = 0;
                warned &= part.celsius > line - COOLED;
            }
            self.0.insert(key, (run, warned));
        }
        warn
    }
}

/// The warning's thread, while it runs: dropping its sender ends it at once.
#[derive(Default)]
pub struct Thermal(Mutex<Option<Sender<()>>>);

/// One read as the bar or the panel opens. Off the main thread: a drive may take a moment to answer.
#[tauri::command]
pub async fn temperatures() -> Vec<Part> {
    tauri::async_runtime::spawn_blocking(read)
        .await
        .unwrap_or_default()
}

/// Starts the warning's thread, or ends it, as the settings say.
pub fn watch(app: &AppHandle, on: bool) {
    let Some(thermal) = app.try_state::<Thermal>() else {
        return;
    };
    let Ok(mut thread) = thermal.0.lock() else {
        return;
    };
    if !on {
        *thread = None;
        return;
    }
    if thread.is_none() {
        let (tx, rx) = channel();
        *thread = Some(tx);
        let app = app.clone();
        std::thread::spawn(move || run(&app, &rx));
    }
}

/// Reads every `EVERY` and sends thermal://hot for each part that warns, until the warning is turned off. Sleeps in
/// between: nothing else wakes it.
fn run(app: &AppHandle, stop: &Receiver<()>) {
    let mut watch = Watch::default();
    loop {
        let hot = crate::settings::get(app).hot;
        for part in watch.read(&read(), hot) {
            let _ = app.emit("thermal://hot", part);
        }
        if !matches!(stop.recv_timeout(EVERY), Err(RecvTimeoutError::Timeout)) {
            break;
        }
    }
}

#[cfg(not(windows))]
fn read() -> Vec<Part> {
    Vec::new()
}

#[cfg(windows)]
use win::read;

#[cfg(windows)]
mod win {
    use std::mem::offset_of;
    use std::ptr::{null, null_mut};

    use windows_sys::Wdk::Graphics::Direct3D::{
        D3DKMT_ADAPTER_PERFDATA, D3DKMT_ADAPTER_PERFDATACAPS, D3DKMT_CLOSEADAPTER,
        D3DKMT_OPENADAPTERFROMDEVICENAME, D3DKMT_QUERYADAPTERINFO, D3DKMTCloseAdapter,
        D3DKMTOpenAdapterFromDeviceName, D3DKMTQueryAdapterInfo, KMTQAITYPE_ADAPTERPERFDATA,
        KMTQAITYPE_ADAPTERPERFDATA_CAPS, KMTQUERYADAPTERINFOTYPE,
    };
    use windows_sys::Win32::Devices::DeviceAndDriverInstallation::{
        CM_GET_DEVICE_INTERFACE_LIST_PRESENT, CM_Get_DevNode_PropertyW,
        CM_Get_Device_Interface_List_SizeW, CM_Get_Device_Interface_ListW,
        CM_Get_Device_Interface_PropertyW, CM_LOCATE_DEVNODE_NORMAL, CM_Locate_DevNodeW, CONFIGRET,
        CR_SUCCESS,
    };
    use windows_sys::Win32::Devices::Display::GUID_DISPLAY_DEVICE_ARRIVAL;
    use windows_sys::Win32::Devices::Properties::{
        DEVPKEY_Device_DeviceDesc, DEVPKEY_Device_InstanceId, DEVPKEY_Device_PowerData,
    };
    use windows_sys::Win32::Foundation::{
        CloseHandle, DEVPROPKEY, HANDLE, INVALID_HANDLE_VALUE, STATUS_SUCCESS,
    };
    use windows_sys::Win32::Storage::FileSystem::{
        BusTypeNvme, CreateFileW, FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING,
    };
    use windows_sys::Win32::System::IO::DeviceIoControl;
    use windows_sys::Win32::System::Ioctl::{
        GUID_DEVINTERFACE_DISK, IOCTL_STORAGE_QUERY_PROPERTY, PropertyStandardQuery,
        STORAGE_DEVICE_DESCRIPTOR, STORAGE_PROPERTY_ID, STORAGE_PROPERTY_QUERY,
        STORAGE_TEMPERATURE_DATA_DESCRIPTOR, STORAGE_TEMPERATURE_INFO, StorageDeviceProperty,
        StorageDeviceTemperatureProperty,
    };
    use windows_sys::Win32::System::Power::{CM_POWER_DATA, PowerDeviceD0};
    use windows_sys::core::GUID;

    use super::{DRIVE, GPU, Kind, Part};

    /// Far more than a device's name, its power data or a drive's descriptors take.
    const ROOM: usize = 1024;

    /// The graphics cards awake, then the NVMe drives, in Windows' order.
    pub(super) fn read() -> Vec<Part> {
        let cards = interfaces(&GUID_DISPLAY_DEVICE_ARRIVAL);
        let drives = interfaces(&GUID_DEVINTERFACE_DISK);
        cards
            .iter()
            .filter_map(|path| card(path))
            .chain(drives.iter().filter_map(|path| drive(path)))
            .collect()
    }

    /// The paths of a class's device interfaces here now, each ending in its NUL.
    fn interfaces(class: &GUID) -> Vec<Vec<u16>> {
        let mut len = 0;
        // SAFETY: `len` and `class` are live locals the call only reads or fills, and the filter is none.
        if unsafe {
            CM_Get_Device_Interface_List_SizeW(
                &mut len,
                class,
                null(),
                CM_GET_DEVICE_INTERFACE_LIST_PRESENT,
            )
        } != CR_SUCCESS
        {
            return Vec::new();
        }
        let mut list = vec![0; len as usize];
        // SAFETY: `list` holds the `len` characters the call is told. A device that came meanwhile fails it.
        if unsafe {
            CM_Get_Device_Interface_ListW(
                class,
                null(),
                list.as_mut_ptr(),
                len,
                CM_GET_DEVICE_INTERFACE_LIST_PRESENT,
            )
        } != CR_SUCCESS
        {
            return Vec::new();
        }
        list.split(|&c| c == 0)
            .filter(|path| !path.is_empty())
            .map(|path| path.iter().copied().chain([0]).collect())
            .collect()
    }

    /// A property's bytes, from a call given a buffer of `ROOM` bytes and its size.
    fn property(get: impl FnOnce(*mut u8, &mut u32) -> CONFIGRET) -> Option<Vec<u8>> {
        let mut bytes = vec![0; ROOM];
        let mut size = u32::try_from(ROOM).ok()?;
        if get(bytes.as_mut_ptr(), &mut size) != CR_SUCCESS {
            return None;
        }
        bytes.truncate(size as usize);
        Some(bytes)
    }

    /// The device node behind an interface, from its instance id.
    fn node(path: &[u16]) -> Option<u32> {
        let mut kind = 0;
        // SAFETY: `path` ends in its NUL, and the buffer is the size `property` gives.
        let id = property(|bytes, size| unsafe {
            CM_Get_Device_Interface_PropertyW(
                path.as_ptr(),
                &DEVPKEY_Device_InstanceId,
                &mut kind,
                bytes,
                size,
                0,
            )
        })?;
        let id: Vec<u16> = utf16(&id).chain([0]).collect();
        let mut node = 0;
        // SAFETY: `id` ends in its NUL and outlives the call, which only reads it.
        (unsafe { CM_Locate_DevNodeW(&mut node, id.as_ptr(), CM_LOCATE_DEVNODE_NORMAL) }
            == CR_SUCCESS)
            .then_some(node)
    }

    fn node_property(node: u32, key: &DEVPROPKEY) -> Option<Vec<u8>> {
        let mut kind = 0;
        // SAFETY: the buffer is the size `property` gives.
        property(|bytes, size| unsafe {
            CM_Get_DevNode_PropertyW(node, key, &mut kind, bytes, size, 0)
        })
    }

    /// The characters of a UTF-16 string in little-endian bytes, up to its NUL.
    fn utf16(bytes: &[u8]) -> impl Iterator<Item = u16> {
        bytes
            .as_chunks::<2>()
            .0
            .iter()
            .map(|&pair| u16::from_le_bytes(pair))
            .take_while(|&c| c != 0)
    }

    /// A string property, as Device Manager names the device.
    pub(super) fn text(bytes: &[u8]) -> String {
        String::from_utf16_lossy(&utf16(bytes).collect::<Vec<_>>())
    }

    /// Whether a device is awake, from its CM_POWER_DATA: in D0, its working state.
    pub(super) fn awake(power: &[u8]) -> bool {
        let at = offset_of!(CM_POWER_DATA, PD_MostRecentPowerState);
        power
            .get(at..at + 4)
            .and_then(|bytes| bytes.try_into().ok())
            .map(i32::from_le_bytes)
            == Some(PowerDeviceD0)
    }

    /// A reading in °C that a sensor could give: 0 or less is none, and past 150 a fault.
    fn plausible(celsius: i16) -> Option<i16> {
        (1..=150).contains(&celsius).then_some(celsius)
    }

    /// A graphics card's temperature and its own warning, in tenths of °C in its perf data and caps, rounded. A card
    /// without a sensor, as Intel's often are, says 0.
    pub(super) fn heat(
        perf: &D3DKMT_ADAPTER_PERFDATA,
        caps: Option<&D3DKMT_ADAPTER_PERFDATACAPS>,
    ) -> Option<(i16, Option<i16>)> {
        let celsius = |tenths: u32| {
            i16::try_from(tenths.saturating_add(5) / 10)
                .ok()
                .and_then(plausible)
        };
        Some((
            celsius(perf.Temperature)?,
            caps.and_then(|caps| celsius(caps.TemperatureWarning)),
        ))
    }

    /// A drive's temperature and its own warning, from its STORAGE_TEMPERATURE_DATA_DESCRIPTOR: the first sensor's,
    /// the composite one NVMe reports for the whole drive.
    pub(super) fn sensor(descriptor: &[u8]) -> Option<(i16, Option<i16>)> {
        let two = |at: usize| -> Option<[u8; 2]> { descriptor.get(at..at + 2)?.try_into().ok() };
        type Data = STORAGE_TEMPERATURE_DATA_DESCRIPTOR;
        let count = u16::from_le_bytes(two(offset_of!(Data, InfoCount))?);
        if count == 0 {
            return None;
        }
        let first =
            offset_of!(Data, TemperatureInfo) + offset_of!(STORAGE_TEMPERATURE_INFO, Temperature);
        let celsius = plausible(i16::from_le_bytes(two(first)?))?;
        let warning = plausible(i16::from_le_bytes(two(offset_of!(
            Data,
            WarningTemperature
        ))?));
        Some((celsius, warning))
    }

    /// An NVMe drive's model, from its STORAGE_DEVICE_DESCRIPTOR: its product id, spaces tidied. `None` on another
    /// bus.
    pub(super) fn nvme(descriptor: &[u8]) -> Option<String> {
        let four = |at: usize| -> Option<[u8; 4]> { descriptor.get(at..at + 4)?.try_into().ok() };
        type Device = STORAGE_DEVICE_DESCRIPTOR;
        if i32::from_le_bytes(four(offset_of!(Device, BusType))?) != BusTypeNvme {
            return None;
        }
        let at = u32::from_le_bytes(four(offset_of!(Device, ProductIdOffset))?) as usize;
        let text = descriptor.get(at..).filter(|_| at > 0)?;
        let text = &text[..text.iter().position(|&c| c == 0).unwrap_or(text.len())];
        Some(
            String::from_utf8_lossy(text)
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" "),
        )
    }

    /// A graphics card awake, by its interface's path: its name, then its temperature. Nothing for one asleep, for one
    /// without a sensor, or for Microsoft's software renderer, which has no perf data.
    fn card(path: &[u16]) -> Option<Part> {
        let node = node(path)?;
        if !awake(&node_property(node, &DEVPKEY_Device_PowerData)?) {
            return None;
        }
        let name = text(&node_property(node, &DEVPKEY_Device_DeviceDesc)?);
        let mut open = D3DKMT_OPENADAPTERFROMDEVICENAME {
            pDeviceName: path.as_ptr(),
            ..Default::default()
        };
        // SAFETY: `path` ends in its NUL and outlives the call.
        if unsafe { D3DKMTOpenAdapterFromDeviceName(&mut open) } != STATUS_SUCCESS {
            return None;
        }
        let perf = query::<D3DKMT_ADAPTER_PERFDATA>(open.hAdapter, KMTQAITYPE_ADAPTERPERFDATA);
        let caps =
            query::<D3DKMT_ADAPTER_PERFDATACAPS>(open.hAdapter, KMTQAITYPE_ADAPTERPERFDATA_CAPS);
        unsafe {
            D3DKMTCloseAdapter(&D3DKMT_CLOSEADAPTER {
                hAdapter: open.hAdapter,
            })
        };
        let (celsius, warning) = heat(&perf?, caps.as_ref())?;
        Some(Part {
            name,
            kind: Kind::Gpu,
            celsius,
            warning: warning.unwrap_or(GPU),
        })
    }

    /// What an adapter answers to one query, for its first physical card.
    fn query<T: Default>(adapter: u32, kind: KMTQUERYADAPTERINFOTYPE) -> Option<T> {
        let mut data = T::default();
        let mut query = D3DKMT_QUERYADAPTERINFO {
            hAdapter: adapter,
            Type: kind,
            pPrivateDriverData: (&raw mut data).cast(),
            PrivateDriverDataSize: u32::try_from(size_of::<T>()).ok()?,
        };
        // SAFETY: the query points at `data`, a `T` of the size it says, which outlives the call.
        (unsafe { D3DKMTQueryAdapterInfo(&mut query) } == STATUS_SUCCESS).then_some(data)
    }

    /// A drive opened to ask its properties, which needs no right to read it, nor admin.
    struct Drive(HANDLE);

    impl Drop for Drive {
        fn drop(&mut self) {
            unsafe { CloseHandle(self.0) };
        }
    }

    impl Drive {
        fn ask(&self, id: STORAGE_PROPERTY_ID) -> Option<Vec<u8>> {
            let query = STORAGE_PROPERTY_QUERY {
                PropertyId: id,
                QueryType: PropertyStandardQuery,
                AdditionalParameters: [0],
            };
            let mut reply = vec![0u8; ROOM];
            let mut got = 0;
            // SAFETY: the query and the reply are the sizes given and outlive the call, which returns once done: the
            // handle isn't overlapped.
            let ok = unsafe {
                DeviceIoControl(
                    self.0,
                    IOCTL_STORAGE_QUERY_PROPERTY,
                    (&raw const query).cast(),
                    u32::try_from(size_of::<STORAGE_PROPERTY_QUERY>()).ok()?,
                    reply.as_mut_ptr().cast(),
                    u32::try_from(ROOM).ok()?,
                    &mut got,
                    null_mut(),
                )
            };
            reply.truncate(got as usize);
            (ok != 0).then_some(reply)
        }
    }

    /// An NVMe drive, by its interface's path: its model, then its temperature. The bus comes first: another drive is
    /// never asked for its temperature.
    fn drive(path: &[u16]) -> Option<Part> {
        // SAFETY: `path` ends in its NUL and outlives the call.
        let handle = unsafe {
            CreateFileW(
                path.as_ptr(),
                0,
                FILE_SHARE_READ | FILE_SHARE_WRITE,
                null(),
                OPEN_EXISTING,
                0,
                null_mut(),
            )
        };
        if handle == INVALID_HANDLE_VALUE {
            return None;
        }
        let drive = Drive(handle);
        let name = nvme(&drive.ask(StorageDeviceProperty)?)?;
        let (celsius, warning) = sensor(&drive.ask(StorageDeviceTemperatureProperty)?)?;
        Some(Part {
            name,
            kind: Kind::Drive,
            celsius,
            warning: warning.unwrap_or(DRIVE),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn part(name: &str, kind: Kind, celsius: i16, warning: i16) -> Part {
        Part {
            name: name.into(),
            kind,
            celsius,
            warning,
        }
    }

    /// The parts that warn over a run of readings of one part.
    fn warns(watch: &mut Watch, readings: &[i16], hot: Option<u8>) -> Vec<bool> {
        readings
            .iter()
            .map(|&c| {
                !watch
                    .read(&[part("SSD", Kind::Drive, c, 81)], hot)
                    .is_empty()
            })
            .collect()
    }

    #[test]
    fn warns_on_the_second_hot_read_in_a_row() {
        let mut watch = Watch::default();
        assert_eq!(
            warns(&mut watch, &[54, 81, 82, 83, 90], None),
            [false, false, true, false, false]
        );
        // One read under the line breaks the run.
        let mut watch = Watch::default();
        assert_eq!(
            warns(&mut watch, &[81, 80, 81, 79, 81, 81], None),
            [false, false, false, false, false, true]
        );
    }

    #[test]
    fn warns_again_only_once_5_degrees_cooler() {
        let mut watch = Watch::default();
        // Down to 77 isn't enough; 76, 5 under 81, is.
        assert_eq!(
            warns(&mut watch, &[85, 85, 77, 85, 85, 76, 81, 81], None),
            [false, true, false, false, false, false, false, true]
        );
    }

    #[test]
    fn warns_at_the_line_picked_over_the_parts_own() {
        let mut watch = Watch::default();
        assert_eq!(warns(&mut watch, &[71, 72], Some(70)), [false, true]);
        let mut watch = Watch::default();
        assert_eq!(
            warns(&mut watch, &[85, 85, 90, 90], Some(90)),
            [false, false, false, true]
        );
    }

    #[test]
    fn keeps_two_drives_of_one_model_apart() {
        let mut watch = Watch::default();
        let read = |watch: &mut Watch, a: i16, b: i16| {
            watch
                .read(
                    &[
                        part("GPU", Kind::Gpu, 60, 85),
                        part("SSD", Kind::Drive, a, 70),
                        part("SSD", Kind::Drive, b, 70),
                    ],
                    None,
                )
                .len()
        };
        assert_eq!(read(&mut watch, 72, 50), 0);
        assert_eq!(read(&mut watch, 50, 72), 0);
        assert_eq!(read(&mut watch, 50, 72), 1);
        assert_eq!(read(&mut watch, 72, 72), 0);
        assert_eq!(read(&mut watch, 72, 72), 1);
    }

    #[test]
    fn a_card_that_falls_asleep_starts_again() {
        let mut watch = Watch::default();
        let gpu = [part("GPU", Kind::Gpu, 90, 85)];
        assert!(watch.read(&gpu, None).is_empty());
        assert!(watch.read(&[], None).is_empty());
        assert!(watch.read(&gpu, None).is_empty());
        assert_eq!(watch.read(&gpu, None), gpu);
    }

    #[test]
    fn speaks_the_page_shape() {
        // The same shape is in src/lib/thermal.test.ts.
        assert_eq!(
            serde_json::to_string(&part(
                "NVIDIA GeForce RTX 4070 Laptop GPU",
                Kind::Gpu,
                57,
                85
            ))
            .ok()
            .as_deref(),
            Some(
                r#"{"name":"NVIDIA GeForce RTX 4070 Laptop GPU","kind":"gpu","celsius":57,"warning":85}"#
            )
        );
    }

    #[cfg(windows)]
    mod descriptors {
        use super::super::win::{awake, heat, nvme, sensor, text};
        use windows_sys::Wdk::Graphics::Direct3D::{
            D3DKMT_ADAPTER_PERFDATA, D3DKMT_ADAPTER_PERFDATACAPS,
        };

        /// A drive's temperature descriptor as a Samsung 990 EVO Plus gives it: critical 85, warning 81, and three
        /// sensors, the composite one first at 54 °C.
        fn temperatures(count: u16, celsius: i16, warning: i16) -> Vec<u8> {
            let mut bytes = vec![0; 72];
            bytes[0..4].copy_from_slice(&32u32.to_le_bytes());
            bytes[4..8].copy_from_slice(&72u32.to_le_bytes());
            bytes[8..10].copy_from_slice(&85i16.to_le_bytes());
            bytes[10..12].copy_from_slice(&warning.to_le_bytes());
            bytes[12..14].copy_from_slice(&count.to_le_bytes());
            for (i, c) in [celsius, 75, 55].into_iter().enumerate() {
                let at = 24 + 16 * i;
                bytes[at..at + 2].copy_from_slice(&u16::try_from(i).unwrap_or(0).to_le_bytes());
                bytes[at + 2..at + 4].copy_from_slice(&c.to_le_bytes());
            }
            bytes
        }

        #[test]
        fn reads_a_drives_composite_sensor_and_its_warning() {
            assert_eq!(sensor(&temperatures(3, 54, 81)), Some((54, Some(81))));
            assert_eq!(sensor(&temperatures(1, 48, 0)), Some((48, None)));
            // No sensor, a fault, or a reply cut short.
            assert_eq!(sensor(&temperatures(0, 54, 81)), None);
            assert_eq!(sensor(&temperatures(3, -274, 81)), None);
            assert_eq!(sensor(&temperatures(3, 54, 81)[..20]), None);
            assert_eq!(sensor(&[]), None);
        }

        /// A device descriptor on `bus`, its product id where it says, padded with spaces as drives give it.
        fn device(bus: i32, product: &str) -> Vec<u8> {
            let mut bytes = vec![0; 64];
            bytes[16..20].copy_from_slice(&40u32.to_le_bytes());
            bytes[28..32].copy_from_slice(&bus.to_le_bytes());
            bytes.truncate(40);
            bytes.extend_from_slice(product.as_bytes());
            bytes.push(0);
            bytes
        }

        #[test]
        fn names_an_nvme_drive_and_no_other() {
            assert_eq!(
                nvme(&device(17, "Samsung SSD 990 EVO Plus 1TB          ")).as_deref(),
                Some("Samsung SSD 990 EVO Plus 1TB")
            );
            assert_eq!(
                nvme(&device(17, "  SAMSUNG  MZVL21T0HCLR-00BH1")).as_deref(),
                Some("SAMSUNG MZVL21T0HCLR-00BH1")
            );
            // SATA and USB drives aren't read: a hard drive would spin up.
            assert_eq!(nvme(&device(11, "ST2000DM008-2FR102")), None);
            assert_eq!(nvme(&device(7, "SanDisk Ultra")), None);
            assert_eq!(nvme(&device(17, "x")[..30]), None);
        }

        #[test]
        fn reads_a_cards_tenths_of_degrees() {
            let perf = |tenths| D3DKMT_ADAPTER_PERFDATA {
                Temperature: tenths,
                ..Default::default()
            };
            let caps = |warning| D3DKMT_ADAPTER_PERFDATACAPS {
                TemperatureMax: 1050,
                TemperatureWarning: warning,
                ..Default::default()
            };
            // NVIDIA's: a temperature, no warning of its own.
            assert_eq!(heat(&perf(574), Some(&caps(0))), Some((57, None)));
            assert_eq!(heat(&perf(578), Some(&caps(870))), Some((58, Some(87))));
            assert_eq!(heat(&perf(574), None), Some((57, None)));
            // Intel's: no sensor.
            assert_eq!(heat(&perf(0), Some(&caps(0))), None);
            assert_eq!(heat(&perf(u32::MAX), None), None);
        }

        #[test]
        fn a_card_is_awake_in_d0_only() {
            let power = |state: i32| {
                let mut bytes = vec![0; 56];
                bytes[0..4].copy_from_slice(&56u32.to_le_bytes());
                bytes[4..8].copy_from_slice(&state.to_le_bytes());
                bytes
            };
            assert!(awake(&power(1)));
            assert!(!awake(&power(4)));
            assert!(!awake(&power(0)));
            assert!(!awake(&[]));
        }

        #[test]
        fn reads_a_name_up_to_its_nul() {
            let name: Vec<u8> = "NVIDIA GeForce RTX 4070 Laptop GPU\0\0"
                .encode_utf16()
                .flat_map(u16::to_le_bytes)
                .collect();
            assert_eq!(text(&name), "NVIDIA GeForce RTX 4070 Laptop GPU");
        }
    }
}
