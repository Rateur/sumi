//! Start with Windows: a value in the user's `Run` key that holds this exe's quoted path. It is named after the app's
//! identifier, with `.dev` for a dev build, so a test build never touches the installed Sumi's. Task Manager's Startup
//! apps turns it off without deleting it, through a mark in `StartupApproved\Run`: Sumi then shows it off and never
//! writes it back, until the settings window turns it on again. The uninstaller deletes both
//! (src-tauri/windows/hooks.nsh). The Microsoft Store's Sumi has a startup task instead (store.rs).

use tauri::AppHandle;

use crate::store;

const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const APPROVED: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run";

/// Whether a start writes the `Run` value, which holds `there` now, if anything. On Sumi's first start with settings,
/// it starts with Windows by default; after that, a value already there gets this exe's path again if it changed, so
/// a moved install still starts. Task Manager's off always wins, and is read only then: most starts read one value.
fn writes_at_start(
    first: bool,
    there: Option<&str>,
    command: &str,
    disabled: impl FnOnce() -> bool,
) -> bool {
    (first || there.is_some()) && there != Some(command) && !disabled()
}

/// Whether Task Manager turned the value off: its mark's first byte is odd (2 on, 3 off).
fn disabled(mark: &[u8]) -> bool {
    mark.first().is_some_and(|byte| byte & 1 == 1)
}

/// The value's name, which the uninstaller deletes too.
fn name(app: &AppHandle) -> String {
    let id = &app.config().identifier;
    if cfg!(debug_assertions) {
        format!("{id}.dev")
    } else {
        id.clone()
    }
}

/// This exe's path, quoted, as the `Run` key expects a path with spaces.
fn command() -> Option<String> {
    std::env::current_exe()
        .ok()
        .map(|exe| format!("\"{}\"", exe.display()))
}

/// At each start. `first` is Sumi's first start with settings.
pub fn at_start(app: &AppHandle, first: bool) {
    // A dev build writes it only from the settings window: it would start a debug console at each login.
    // The Store's package is on from the install, by its manifest.
    if cfg!(debug_assertions) || store::packaged() {
        return;
    }
    let (name, Some(command)) = (name(app), command()) else {
        return;
    };
    let there = os::read(RUN, &name);
    if writes_at_start(first, there.as_deref(), &command, || {
        disabled(&os::mark(APPROVED, &name))
    }) {
        os::write(RUN, &name, &command);
    }
}

/// Whether Sumi starts with Windows: the value is there, and Task Manager didn't turn it off.
pub fn is_on(app: &AppHandle) -> bool {
    if store::packaged() {
        return store::startup(None);
    }
    let name = name(app);
    os::read(RUN, &name).is_some() && !disabled(&os::mark(APPROVED, &name))
}

/// Turned on from the settings window: the value, and no Task Manager mark. Turned off: no value.
pub fn set(app: &AppHandle, on: bool) {
    if store::packaged() {
        store::startup(Some(on));
        return;
    }
    let name = name(app);
    if !on {
        os::delete(RUN, &name);
    } else if let Some(command) = command()
        && os::write(RUN, &name, &command)
    {
        os::delete(APPROVED, &name);
    }
}

#[cfg(windows)]
mod os {
    use windows_sys::Win32::Foundation::{ERROR_MORE_DATA, ERROR_SUCCESS};
    use windows_sys::Win32::System::Registry::{
        HKEY_CURRENT_USER, REG_SZ, RRF_RT_REG_BINARY, RRF_RT_REG_SZ, RegDeleteKeyValueW,
        RegGetValueW, RegSetKeyValueW,
    };

    fn wide(text: &str) -> Vec<u16> {
        text.encode_utf16().chain([0]).collect()
    }

    /// The text value `name` in the user's `key`, or nothing. One longer than any path reads as empty, so it is
    /// written again.
    pub fn read(key: &str, name: &str) -> Option<String> {
        let (key, name) = (wide(key), wide(name));
        let mut data = [0u16; 1024];
        let mut len = size_of_val(&data) as u32;
        // SAFETY: both strings are NUL-terminated and outlive the call, and `len` is `data`'s size in bytes, which
        // Windows writes no further than.
        let read = unsafe {
            RegGetValueW(
                HKEY_CURRENT_USER,
                key.as_ptr(),
                name.as_ptr(),
                RRF_RT_REG_SZ,
                std::ptr::null_mut(),
                data.as_mut_ptr().cast(),
                &mut len,
            )
        };
        match read {
            ERROR_SUCCESS => {
                let text = &data[..(len as usize / 2).min(data.len())];
                Some(
                    String::from_utf16_lossy(text)
                        .trim_end_matches('\0')
                        .to_string(),
                )
            }
            ERROR_MORE_DATA => Some(String::new()),
            _ => None,
        }
    }

    /// The binary value `name` in the user's `key`, or nothing.
    pub fn mark(key: &str, name: &str) -> Vec<u8> {
        let (key, name) = (wide(key), wide(name));
        let mut data = [0u8; 64];
        let mut len = data.len() as u32;
        // SAFETY: both strings are NUL-terminated and outlive the call, and `len` is `data`'s size, which Windows
        // writes no further than.
        let read = unsafe {
            RegGetValueW(
                HKEY_CURRENT_USER,
                key.as_ptr(),
                name.as_ptr(),
                RRF_RT_REG_BINARY,
                std::ptr::null_mut(),
                data.as_mut_ptr().cast(),
                &mut len,
            )
        };
        if read != ERROR_SUCCESS {
            return Vec::new();
        }
        data[..(len as usize).min(data.len())].to_vec()
    }

    /// Writes `text` as the value `name` in the user's `key`. False when Windows refuses.
    pub fn write(key: &str, name: &str, text: &str) -> bool {
        let (key, name, text) = (wide(key), wide(name), wide(text));
        // SAFETY: the strings are NUL-terminated and outlive the call, and the size given is `text`'s, its NUL
        // included, in bytes.
        let written = unsafe {
            RegSetKeyValueW(
                HKEY_CURRENT_USER,
                key.as_ptr(),
                name.as_ptr(),
                REG_SZ,
                text.as_ptr().cast(),
                (text.len() * 2) as u32,
            )
        };
        written == ERROR_SUCCESS
    }

    /// Deletes the value `name` from the user's `key`, if it is there.
    pub fn delete(key: &str, name: &str) {
        let (key, name) = (wide(key), wide(name));
        // SAFETY: both strings are NUL-terminated and outlive the call.
        unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, key.as_ptr(), name.as_ptr()) };
    }
}

#[cfg(not(windows))]
mod os {
    pub fn read(_: &str, _: &str) -> Option<String> {
        None
    }
    pub fn mark(_: &str, _: &str) -> Vec<u8> {
        Vec::new()
    }
    pub fn write(_: &str, _: &str, _: &str) -> bool {
        false
    }
    pub fn delete(_: &str, _: &str) {}
}

#[cfg(test)]
mod tests {
    use super::*;

    const HERE: &str = r#""C:\Users\me\AppData\Local\Sumi\sumi.exe""#;
    const MOVED: &str = r#""D:\Apps\Sumi\sumi.exe""#;
    const ON: fn() -> bool = || false;
    const OFF: fn() -> bool = || true;
    /// For the starts that must not read Task Manager's mark at all.
    fn unread() -> bool {
        panic!("the mark was read")
    }

    #[test]
    fn on_by_default_at_the_first_start() {
        assert!(writes_at_start(true, None, HERE, ON));
        assert!(writes_at_start(true, Some(MOVED), HERE, ON));
    }

    #[test]
    fn then_follows_the_toggle() {
        // On, after a move: the path is written again. Off: nothing is written back, and the mark isn't read.
        assert!(writes_at_start(false, Some(MOVED), HERE, ON));
        assert!(!writes_at_start(false, None, HERE, unread));
    }

    #[test]
    fn a_value_already_right_is_left_alone() {
        assert!(!writes_at_start(false, Some(HERE), HERE, unread));
        assert!(!writes_at_start(true, Some(HERE), HERE, unread));
    }

    #[test]
    fn task_managers_off_wins() {
        for (first, there) in [(true, None), (true, Some(MOVED)), (false, Some(MOVED))] {
            assert!(!writes_at_start(first, there, HERE, OFF));
        }
    }

    #[test]
    fn reads_task_managers_mark() {
        let at = [0x1A, 0x2B, 0x3C, 0x4D, 0x5E, 0x6F, 0x70, 0x01];
        assert!(!disabled(&[0x02, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]));
        assert!(disabled(&[[0x03, 0, 0, 0].as_slice(), &at].concat()));
        assert!(!disabled(&[0x06]));
        assert!(disabled(&[0x07]));
        // No mark: Task Manager never touched it.
        assert!(!disabled(&[]));
    }
}
