//! The battery of Razer's wireless mice on their USB receiver, which gives Windows none. pads.rs finds the receiver
//! and asks it the one question Razer's own app asks: a feature report with class 0x07, command 0x80, whose answer
//! carries the level from 0 to 255. Nothing that changes how the mouse works is ever sent, and Synapse keeps working
//! beside it. The models and their timings come from xzeldon's razer-battery-report (MIT, see
//! THIRD_PARTY_NOTICES.md), the bytes from the same project and openrazer's facts, with no code taken from openrazer.

/// Razer's USB vendor id.
pub const RAZER: u16 = 0x1532;

/// The feature report Windows moves: report id 0, then the 90 bytes the receiver reads.
pub const LEN: usize = 91;

/// How many times a question is asked while the receiver says it is busy, and the pause in between, as openrazer.
pub const TRIES: usize = 5;
pub const RETRY: std::time::Duration = std::time::Duration::from_millis(10);

/// A wireless mouse's receiver: its product id, the name it shows under, the transaction byte its firmware expects,
/// the USB interface that answers, and how long it takes to, in µs.
pub struct Mouse {
    product: u16,
    pub name: &'static str,
    tid: u8,
    pub interface: u8,
    pub wait_us: u32,
}

const fn m(product: u16, name: &'static str, tid: u8, interface: u8, wait_us: u32) -> Mouse {
    Mouse {
        product,
        name,
        tid,
        interface,
        wait_us,
    }
}

/// The receivers, from razer-battery-report's catalog. A mouse on its cable charges, and on Bluetooth gives Windows
/// its level: neither is here.
const MICE: &[Mouse] = &[
    m(0x0025, "Razer Mamba 2012", 0xFF, 0, 600),
    m(0x003F, "Razer Naga Epic Chroma", 0xFF, 0, 600),
    m(0x0045, "Razer Mamba Chroma", 0xFF, 0, 600),
    m(0x005A, "Razer Lancehead", 0x3F, 0, 600),
    m(0x0062, "Razer Atheris", 0x1F, 0, 400_000),
    m(0x006F, "Razer Lancehead Wireless", 0x1F, 0, 31_000),
    m(0x0072, "Razer Mamba Wireless", 0x3F, 0, 31_000),
    m(0x0077, "Razer Pro Click", 0x1F, 0, 31_000),
    m(0x007B, "Razer Viper Ultimate", 0xFF, 0, 59_900),
    m(0x007D, "Razer DeathAdder V2 Pro", 0x3F, 0, 59_900),
    m(0x0083, "Razer Basilisk X HyperSpeed", 0xFF, 0, 31_000),
    m(0x0088, "Razer Basilisk Ultimate", 0x1F, 0, 31_000),
    m(0x0090, "Razer Naga Pro", 0x1F, 0, 31_000),
    m(0x0094, "Razer Orochi V2", 0x1F, 0, 400_000),
    m(0x009A, "Razer Pro Click Mini", 0x1F, 0, 31_000),
    m(0x009C, "Razer DeathAdder V2 X HyperSpeed", 0x1F, 0, 31_000),
    m(0x009F, "Razer Viper Mini SE", 0x1F, 0, 59_900),
    m(0x00A6, "Razer Viper V2 Pro", 0x1F, 0, 31_000),
    m(0x00A8, "Razer Naga V2 Pro", 0x1F, 0, 31_000),
    m(0x00AB, "Razer Basilisk V3 Pro", 0x1F, 0, 31_000),
    m(0x00B0, "Razer Cobra Pro", 0x1F, 0, 31_000),
    m(
        0x00B3,
        "Razer HyperPolling Wireless Dongle",
        0x1F,
        0,
        59_900,
    ),
    m(0x00B4, "Razer Naga V2 HyperSpeed", 0x1F, 0, 31_000),
    m(0x00B7, "Razer DeathAdder V3 Pro", 0x1F, 0, 31_000),
    m(0x00B8, "Razer Viper V3 HyperSpeed", 0x1F, 0, 59_900),
    m(0x00B9, "Razer Basilisk V3 X HyperSpeed", 0x1F, 0, 31_000),
    m(0x00BF, "Razer DeathAdder V4 Pro", 0x1F, 0, 31_000),
    m(0x00C1, "Razer Viper V3 Pro", 0x1F, 0, 59_900),
    m(0x00C3, "Razer DeathAdder V3 Pro", 0x1F, 0, 31_000),
    m(0x00C5, "Razer DeathAdder V3 HyperSpeed", 0x1F, 0, 31_000),
    m(
        0x00C8,
        "Razer Pro Click V2 Vertical Edition",
        0x1F,
        0,
        31_000,
    ),
    m(0x00CD, "Razer Basilisk V3 Pro 35K", 0x1F, 0, 31_000),
    m(0x00D1, "Razer Pro Click V2", 0x1F, 0, 31_000),
    m(0x00D4, "Razer Basilisk Mobile", 0x1F, 0, 31_000),
    m(
        0x00D7,
        "Razer Basilisk V3 Pro 35K Phantom Green Edition",
        0x1F,
        0,
        31_000,
    ),
    m(0x00DB, "Razer Cobra HyperSpeed", 0x1F, 0, 31_000),
    m(0x00DF, "Razer Viper V3 Pro SE", 0x1F, 0, 59_900),
    m(0x00E3, "Razer Basilisk V4 Pro", 0x1F, 3, 59_900),
    m(0x00E6, "Razer Viper V4 Pro", 0x1F, 3, 59_900),
    m(0x00E8, "Razer Naga V3 Pro", 0x1F, 3, 99_900),
];

pub fn mouse(product: u16) -> Option<&'static Mouse> {
    MICE.iter().find(|m| m.product == product)
}

/// The USB interface in a HID device's instance id: `HID\VID_1532&PID_00D4&MI_00\7&…` is 0.
pub fn interface(instance: &str) -> Option<u8> {
    let at = instance.to_ascii_uppercase().find("&MI_")? + 4;
    u8::from_str_radix(instance.get(at..at + 2)?, 16).ok()
}

/// The battery question, for `mouse`'s firmware.
pub fn request(mouse: &Mouse) -> [u8; LEN] {
    let mut report = [0; LEN];
    report[2] = mouse.tid;
    // The answer's size, then the class (power) and the command (battery).
    report[6..9].copy_from_slice(&[0x02, 0x07, 0x80]);
    report[89] = check(&report);
    report
}

/// Razer's checksum: the bytes between the transaction and the checksum, XORed.
fn check(report: &[u8; LEN]) -> u8 {
    report[3..89].iter().fold(0, |sum, byte| sum ^ byte)
}

#[derive(Debug, PartialEq)]
pub enum Reply {
    Level(u8),
    /// Busy, the mouse asleep or out of reach, or a garbled answer: ask again.
    Again,
    /// The receiver doesn't know the question.
    No,
}

pub fn reply(answer: &[u8; LEN]) -> Reply {
    if check(answer) != answer[89] || answer[7..9] != [0x07, 0x80] {
        return Reply::Again;
    }
    match answer[1] {
        0x02 => {
            Reply::Level(u8::try_from((u16::from(answer[10]) * 100 + 127) / 255).unwrap_or(100))
        }
        0x01 | 0x04 => Reply::Again,
        _ => Reply::No,
    }
}

#[cfg(test)]
mod tests {
    use super::{LEN, Reply, interface, mouse, reply, request};

    fn answer(status: u8, raw: u8) -> [u8; LEN] {
        let mut answer = request(mouse(0x00D4).unwrap());
        answer[1] = status;
        answer[10] = raw;
        answer[89] = super::check(&answer);
        answer
    }

    #[test]
    fn asks_for_the_battery_with_the_mouses_transaction_and_a_checksum() {
        let basilisk = request(mouse(0x00D4).unwrap());
        assert_eq!(basilisk[..9], [0, 0, 0x1F, 0, 0, 0, 0x02, 0x07, 0x80]);
        assert_eq!(basilisk[89], 0x02 ^ 0x07 ^ 0x80);
        assert_eq!(request(mouse(0x007B).unwrap())[2], 0xFF);
    }

    #[test]
    fn reads_the_level_and_asks_again_while_busy_or_garbled() {
        // The Basilisk Mobile answered 220 on 2026-12-11, which Synapse shows as 86 %.
        assert_eq!(reply(&answer(0x02, 220)), Reply::Level(86));
        assert_eq!(reply(&answer(0x02, 255)), Reply::Level(100));
        assert_eq!(reply(&answer(0x02, 0)), Reply::Level(0));
        assert_eq!(reply(&answer(0x01, 0)), Reply::Again);
        assert_eq!(reply(&answer(0x04, 0)), Reply::Again);
        assert_eq!(reply(&answer(0x05, 0)), Reply::No);
        let mut garbled = answer(0x02, 220);
        garbled[10] = 1;
        assert_eq!(reply(&garbled), Reply::Again);
    }

    #[test]
    fn finds_the_interface_and_only_wireless_receivers() {
        assert_eq!(
            interface(r"HID\VID_1532&PID_00D4&MI_00\7&2B47C2AA&0&0000"),
            Some(0)
        );
        assert_eq!(
            interface(r"HID\VID_1532&PID_00E3&MI_03&COL01\8&1&0&0000"),
            Some(3)
        );
        assert_eq!(interface(r"HID\VID_1532&PID_00D4\7&2B47C2AA&0&0000"), None);
        assert_eq!(mouse(0x00D4).map(|m| m.name), Some("Razer Basilisk Mobile"));
        // The same mouse on its cable.
        assert!(mouse(0x00D3).is_none());
    }
}
