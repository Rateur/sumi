//! Decides when the island hides or goes quiet. It hides for a borderless window over the whole of the island's
//! screen, exclusive Direct3D or a presentation. A hook hears each change of app instead of polling; a check once a second
//! still catches F11. Another hears a window start and end a move or a resize, so the island can tuck out of Snap
//! layouts' way. Windows also says when the screen turns off and on: the poll rests while it is off.

use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::Thread;

use serde::Serialize;
use tauri::WebviewWindow;

/// How much of the island shows. Mirrored in `src/lib/activities.ts`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Presence {
    Shown,
    /// Windows says you're busy: news updates in place, and only calls peek.
    Quiet,
    /// Something fills the island's screen: the window is hidden.
    Hidden,
}

// Win32 values, so the decisions build and test on any system.
const WS_THICKFRAME: u32 = 0x0004_0000;
const WS_DLGFRAME: u32 = 0x0040_0000;
const WS_EX_TOOLWINDOW: u32 = 0x0000_0080;
const WS_EX_WINDOWEDGE: u32 = 0x0000_0100;
const QUNS_NOT_PRESENT: i32 = 1;
const QUNS_BUSY: i32 = 2;
const QUNS_RUNNING_D3D_FULL_SCREEN: i32 = 3;
const QUNS_PRESENTATION_MODE: i32 = 4;

/// The desktop and the taskbars cover a screen without being fullscreen.
const SHELL: [&str; 4] = [
    "Progman",
    "WorkerW",
    "Shell_TrayWnd",
    "Shell_SecondaryTrayWnd",
];

/// Left, top, right, bottom, in physical pixels.
pub type Bounds = [i32; 4];

/// Chromium's test (`fullscreen_win.cc`): the window covers the whole monitor and has no frame.
/// A maximized window overhangs the screen too, but keeps its resizing frame.
pub fn fills(window: Bounds, monitor: Bounds, style: u32, ex_style: u32, class: &str) -> bool {
    let [left, top, right, bottom] = window;
    left <= monitor[0]
        && top <= monitor[1]
        && right >= monitor[2]
        && bottom >= monitor[3]
        && style & (WS_THICKFRAME | WS_DLGFRAME) == 0
        && ex_style & (WS_EX_WINDOWEDGE | WS_EX_TOOLWINDOW) == 0
        && !SHELL.contains(&class)
}

/// In front, these say nothing about the island's screen, so what fills it stays in charge. The desktop spans every
/// screen. Alt+Tab and Task View pass over a video: Windows 11's, then Windows 10's and the window shown as it switches.
const ELSEWHERE: [&str; 5] = [
    "Progman",
    "WorkerW",
    "XamlExplorerHostIslandWindow",
    "MultitaskingViewFrame",
    "ForegroundStaging",
];

/// Whether the window in front is one on the island's screen.
fn on_screen(class: &str, same_screen: bool) -> bool {
    same_screen && !ELSEWHERE.contains(&class)
}

/// The window in front, as the check sees it. `window` is 0 when no window is in front.
#[derive(Clone, Copy, Debug)]
pub struct Front {
    pub window: usize,
    pub fills: bool,
    pub on_screen: bool,
}

/// The window that keeps the island hidden. It stays until it stops filling the screen, or until
/// another window on the island's screen comes to the front: a click on a chat on another screen
/// keeps a video's island hidden. While the front is elsewhere, `under`, the window filling the
/// island's screen at its center, takes over, such as a video that was never in front.
pub fn trigger(
    current: Option<usize>,
    holds: bool,
    front: Front,
    under: Option<usize>,
) -> Option<usize> {
    match current {
        Some(window) if holds && (front.window == window || !front.on_screen) => current,
        _ if front.fills => Some(front.window),
        _ if !front.on_screen => under,
        _ => None,
    }
}

/// Hidden for a window that fills the island's screen, and for what Windows itself calls fullscreen:
/// exclusive Direct3D and presentation mode. Its "busy" state, which also covers other screens, and a
/// locked screen only keep it quiet. Quiet time after an upgrade doesn't: it would mute Sumi for an hour.
pub fn presence(trigger: Option<usize>, quns: i32) -> Presence {
    match quns {
        _ if trigger.is_some() => Presence::Hidden,
        QUNS_RUNNING_D3D_FULL_SCREEN | QUNS_PRESENTATION_MODE => Presence::Hidden,
        QUNS_NOT_PRESENT | QUNS_BUSY => Presence::Quiet,
        _ => Presence::Shown,
    }
}

/// Set by the foreground hook, read by the poll.
static SWITCHED: AtomicBool = AtomicBool::new(false);

/// The poll's thread, which a change of app or the screen coming back on wakes while it rests.
static POLL: OnceLock<Thread> = OnceLock::new();

/// Whether another window came to the front since the last call.
pub fn switched() -> bool {
    SWITCHED.swap(false, Ordering::Relaxed)
}

/// Called from the poll's thread: a change of app, or the screen coming back on, then wakes it while it rests.
pub fn wakes_me() {
    let _ = POLL.set(std::thread::current());
}

/// Set while the screen is off, as Windows tells for this session.
static DARK: AtomicBool = AtomicBool::new(false);

/// Whether the screen is off: nothing on it needs the cursor.
pub fn dark() -> bool {
    DARK.load(Ordering::Relaxed)
}

/// Hears the session's screen turn off and on, for as long as Sumi runs. Windows also tells its state at once.
#[cfg(windows)]
pub fn watch_display() {
    use std::ffi::c_void;
    use windows_sys::Win32::System::Power::{
        DEVICE_NOTIFY_SUBSCRIBE_PARAMETERS, POWERBROADCAST_SETTING,
        PowerSettingRegisterNotification,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        DEVICE_NOTIFY_CALLBACK, PBT_POWERSETTINGCHANGE,
    };
    use windows_sys::core::GUID;

    /// GUID_SESSION_DISPLAY_STATUS, in windows-sys's SystemServices, which Sumi doesn't turn on for one value.
    const SESSION_DISPLAY: GUID = GUID::from_u128(0x2b84c20e_ad23_4ddf_93db_05ffbd7efca5);

    /// Windows calls this, on a thread of its own, with the screen's state: 0 off, 1 on, 2 dimmed.
    unsafe extern "system" fn display(_: *const c_void, kind: u32, setting: *const c_void) -> u32 {
        if kind == PBT_POWERSETTINGCHANGE && !setting.is_null() {
            // SAFETY: for this kind, `setting` points to a POWERBROADCAST_SETTING whose Data holds the state as a
            // DWORD. Its first byte, the only one read, is the whole of 0, 1 and 2.
            let off = unsafe { (*setting.cast::<POWERBROADCAST_SETTING>()).Data[0] } == 0;
            DARK.store(off, Ordering::Relaxed);
            if !off && let Some(poll) = POLL.get() {
                poll.unpark();
            }
        }
        0
    }

    let params = Box::leak(Box::new(DEVICE_NOTIFY_SUBSCRIBE_PARAMETERS {
        Callback: Some(display),
        Context: std::ptr::null_mut(),
    }));
    let mut registration = std::ptr::null_mut();
    // SAFETY: `params` is leaked, so it outlives the registration, which lasts as long as Sumi.
    let _ = unsafe {
        PowerSettingRegisterNotification(
            &SESSION_DISPLAY,
            DEVICE_NOTIFY_CALLBACK,
            std::ptr::from_mut(params).cast(),
            &mut registration,
        )
    };
}

#[cfg(not(windows))]
pub fn watch_display() {}

/// Set by the move hook while a window is being moved or resized, read by the poll.
static MOVING: AtomicBool = AtomicBool::new(false);

/// Whether a window is being moved or resized right now.
pub fn moving() -> bool {
    MOVING.load(Ordering::Relaxed)
}

/// Hears every change of foreground window, and every window that starts or ends a move or a resize.
/// Out-of-context events arrive on the registering thread through its message loop, so this runs on
/// Tauri's main thread, and the callbacks only set a flag.
#[cfg(windows)]
pub fn watch_foreground() {
    use windows_sys::Win32::Foundation::HWND;
    use windows_sys::Win32::UI::Accessibility::{HWINEVENTHOOK, SetWinEventHook};
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        EVENT_SYSTEM_FOREGROUND, EVENT_SYSTEM_MOVESIZEEND, EVENT_SYSTEM_MOVESIZESTART,
        WINEVENT_OUTOFCONTEXT, WINEVENT_SKIPOWNPROCESS,
    };

    unsafe extern "system" fn on_foreground(
        _: HWINEVENTHOOK,
        _: u32,
        _: HWND,
        _: i32,
        _: i32,
        _: u32,
        _: u32,
    ) {
        SWITCHED.store(true, Ordering::Relaxed);
        if let Some(poll) = POLL.get() {
            poll.unpark();
        }
    }

    unsafe extern "system" fn on_move(
        _: HWINEVENTHOOK,
        event: u32,
        _: HWND,
        _: i32,
        _: i32,
        _: u32,
        _: u32,
    ) {
        MOVING.store(event == EVENT_SYSTEM_MOVESIZESTART, Ordering::Relaxed);
    }

    unsafe {
        SetWinEventHook(
            EVENT_SYSTEM_FOREGROUND,
            EVENT_SYSTEM_FOREGROUND,
            std::ptr::null_mut(),
            Some(on_foreground),
            0,
            0,
            WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS,
        );
        SetWinEventHook(
            EVENT_SYSTEM_MOVESIZESTART,
            EVENT_SYSTEM_MOVESIZEEND,
            std::ptr::null_mut(),
            Some(on_move),
            0,
            0,
            WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS,
        );
    }
}

#[cfg(not(windows))]
pub fn watch_foreground() {}

/// Reads the window in front and Windows' notification state, and decides. `own` is the island's window.
#[cfg(windows)]
pub fn check(own: usize, current: Option<usize>) -> (Option<usize>, Presence) {
    use windows_sys::Win32::Foundation::{HWND, POINT, RECT};
    use windows_sys::Win32::Graphics::Dwm::{DWMWA_CLOAKED, DwmGetWindowAttribute};
    use windows_sys::Win32::Graphics::Gdi::{
        GetMonitorInfoW, HMONITOR, MONITOR_DEFAULTTONULL, MONITORINFO, MonitorFromWindow,
    };
    use windows_sys::Win32::UI::Shell::SHQueryUserNotificationState;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        GA_ROOT, GWL_EXSTYLE, GWL_STYLE, GetAncestor, GetClassNameW, GetForegroundWindow,
        GetWindowLongW, GetWindowRect, IsIconic, IsWindowVisible, WindowFromPoint,
    };

    unsafe {
        let screen = crate::island::screen(own).0 as HMONITOR;
        let mut info = MONITORINFO {
            cbSize: size_of::<MONITORINFO>() as u32,
            ..std::mem::zeroed()
        };
        GetMonitorInfoW(screen, &mut info);
        let monitor = info.rcMonitor;
        let monitor = [monitor.left, monitor.top, monitor.right, monitor.bottom];

        let class_of = |window: HWND| {
            let mut class = [0u16; 32];
            let len = GetClassNameW(window, class.as_mut_ptr(), class.len() as i32);
            String::from_utf16_lossy(&class[..len.max(0) as usize])
        };
        // A closed window is not visible, so this also drops a trigger that went away. A window on
        // another virtual desktop stays visible but cloaked.
        let fills_screen = |window: HWND| {
            if window as usize == own || IsWindowVisible(window) == 0 || IsIconic(window) != 0 {
                return false;
            }
            let mut cloaked = 0u32;
            DwmGetWindowAttribute(
                window,
                DWMWA_CLOAKED as u32,
                (&raw mut cloaked).cast(),
                size_of::<u32>() as u32,
            );
            let mut rect: RECT = std::mem::zeroed();
            cloaked == 0
                && GetWindowRect(window, &mut rect) != 0
                && fills(
                    [rect.left, rect.top, rect.right, rect.bottom],
                    monitor,
                    GetWindowLongW(window, GWL_STYLE) as u32,
                    GetWindowLongW(window, GWL_EXSTYLE) as u32,
                    &class_of(window),
                )
        };

        let window = GetForegroundWindow();
        let same_screen = MonitorFromWindow(window, MONITOR_DEFAULTTONULL) == screen;
        let front = Front {
            window: window as usize,
            fills: fills_screen(window),
            on_screen: !window.is_null() && on_screen(&class_of(window), same_screen),
        };
        let center = POINT {
            x: (monitor[0] + monitor[2]) / 2,
            y: (monitor[1] + monitor[3]) / 2,
        };
        let under = GetAncestor(WindowFromPoint(center), GA_ROOT);
        let under = fills_screen(under).then_some(under as usize);
        let holds = current.is_some_and(|trigger| fills_screen(trigger as HWND));
        let next = trigger(current, holds, front, under);
        let mut quns = 0;
        SHQueryUserNotificationState(&mut quns);
        (next, presence(next, quns))
    }
}

#[cfg(not(windows))]
pub fn check(_: usize, _: Option<usize>) -> (Option<usize>, Presence) {
    (None, Presence::Shown)
}

/// Hides or shows the island's window without taking focus. Tauri's `show()` uses `SW_SHOW`, which
/// activates, so this goes around it: Tauri keeps believing the window is visible, which leaves its own
/// `SW_SHOW` on later style changes a no-op. Nothing may change the window's styles while it is hidden.
/// The webview stays visible: a hidden one lets go of its GPU memory, and its first blurs after coming
/// back drop frames, 50 to 90 ms at a time. With nothing animating, it draws nothing in the meantime.
#[cfg(windows)]
pub fn set_visible(island: &WebviewWindow, visible: bool) -> tauri::Result<()> {
    use windows_sys::Win32::UI::WindowsAndMessaging::{SW_HIDE, SW_SHOWNOACTIVATE, ShowWindow};

    let show = if visible { SW_SHOWNOACTIVATE } else { SW_HIDE };
    unsafe { ShowWindow(island.hwnd()?.0, show) };
    Ok(())
}

#[cfg(not(windows))]
pub fn set_visible(island: &WebviewWindow, visible: bool) -> tauri::Result<()> {
    if visible {
        island.show()
    } else {
        island.hide()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SCREEN: Bounds = [0, 0, 1920, 1080];
    const POPUP: u32 = 0x8000_0000 | 0x1000_0000;
    const OVERLAPPED: u32 = 0x00CF_0000;

    fn front(window: usize, fills: bool, on_screen: bool) -> Front {
        Front {
            window,
            fills,
            on_screen,
        }
    }

    #[test]
    fn a_borderless_window_over_the_whole_screen_fills_it() {
        assert!(fills(SCREEN, SCREEN, POPUP, 0, "Chrome_WidgetWin_1"));
        assert!(fills(
            [-1, -1, 1921, 1081],
            SCREEN,
            POPUP,
            0,
            "UnityWndClass"
        ));
    }

    #[test]
    fn a_maximized_window_keeps_its_frame() {
        assert!(!fills(
            [-8, -8, 1928, 1088],
            SCREEN,
            OVERLAPPED,
            0x100,
            "Notepad"
        ));
        assert!(!fills(
            [-8, -8, 1928, 1088],
            SCREEN,
            WS_THICKFRAME,
            0,
            "Chrome_WidgetWin_1"
        ));
    }

    #[test]
    fn a_window_short_of_an_edge_does_not_fill() {
        assert!(!fills([0, 0, 1920, 1040], SCREEN, POPUP, 0, "x"));
        assert!(!fills([1, 0, 1920, 1080], SCREEN, POPUP, 0, "x"));
    }

    #[test]
    fn a_fullscreen_window_on_another_screen_does_not_fill_the_islands_one() {
        assert!(!fills([1920, 0, 4480, 1440], SCREEN, POPUP, 0, "x"));
    }

    #[test]
    fn dialog_frames_and_tool_windows_do_not_fill() {
        assert!(!fills(SCREEN, SCREEN, WS_DLGFRAME, 0, "x"));
        assert!(!fills(SCREEN, SCREEN, POPUP, WS_EX_WINDOWEDGE, "x"));
        assert!(!fills(SCREEN, SCREEN, POPUP, WS_EX_TOOLWINDOW, "x"));
    }

    #[test]
    fn the_desktop_and_the_taskbars_never_fill() {
        for class in SHELL {
            assert!(!fills(SCREEN, SCREEN, POPUP, 0, class));
        }
    }

    #[test]
    fn a_window_that_fills_the_screen_hides_the_island() {
        assert_eq!(trigger(None, false, front(7, true, true), None), Some(7));
        assert_eq!(trigger(None, false, front(7, false, true), None), None);
    }

    #[test]
    fn a_click_on_another_screen_keeps_it_hidden() {
        assert_eq!(
            trigger(Some(7), true, front(9, false, false), None),
            Some(7)
        );
        assert_eq!(
            trigger(Some(7), true, front(0, false, false), None),
            Some(7)
        );
    }

    #[test]
    fn the_desktop_and_the_app_switcher_are_on_no_screen() {
        for class in [
            "Progman",
            "WorkerW",
            "XamlExplorerHostIslandWindow",
            "MultitaskingViewFrame",
        ] {
            assert!(!on_screen(class, true), "{class}");
        }
        assert!(on_screen("Chrome_WidgetWin_1", true));
        assert!(!on_screen("Chrome_WidgetWin_1", false));
        // Each taskbar is on its own screen.
        assert!(on_screen("Shell_TrayWnd", true));
    }

    #[test]
    fn the_desktop_or_alt_tab_in_front_keeps_it_hidden() {
        for class in ["WorkerW", "XamlExplorerHostIslandWindow"] {
            let front = front(9, false, on_screen(class, true));
            assert_eq!(trigger(Some(7), true, front, Some(7)), Some(7), "{class}");
            // The video gone, the island is back.
            assert_eq!(trigger(Some(7), false, front, None), None, "{class}");
        }
    }

    #[test]
    fn another_window_on_the_islands_screen_brings_it_back() {
        assert_eq!(trigger(Some(7), true, front(9, false, true), None), None);
        assert_eq!(trigger(Some(7), true, front(9, true, true), None), Some(9));
    }

    #[test]
    fn a_window_filling_the_islands_screen_hides_it_while_the_front_is_elsewhere() {
        assert_eq!(
            trigger(None, false, front(9, false, false), Some(7)),
            Some(7)
        );
        assert_eq!(
            trigger(Some(5), false, front(0, false, false), Some(7)),
            Some(7)
        );
        assert_eq!(trigger(None, false, front(9, false, true), Some(7)), None);
    }

    #[test]
    fn it_comes_back_when_the_trigger_leaves_fullscreen() {
        assert_eq!(trigger(Some(7), false, front(7, false, true), None), None);
        assert_eq!(trigger(Some(7), false, front(9, false, false), None), None);
    }

    #[test]
    fn exclusive_fullscreen_and_presentations_hide_it() {
        assert_eq!(
            presence(None, QUNS_RUNNING_D3D_FULL_SCREEN),
            Presence::Hidden
        );
        assert_eq!(presence(None, QUNS_PRESENTATION_MODE), Presence::Hidden);
        assert_eq!(presence(Some(7), 5), Presence::Hidden);
    }

    #[test]
    fn busy_or_locked_keeps_it_quiet_without_hiding_it() {
        assert_eq!(presence(None, QUNS_BUSY), Presence::Quiet);
        assert_eq!(presence(None, QUNS_NOT_PRESENT), Presence::Quiet);
    }

    #[test]
    fn otherwise_it_shows() {
        // Accepts notifications, quiet time, a Windows Store app in front.
        for quns in [5, 6, 7] {
            assert_eq!(presence(None, quns), Presence::Shown);
        }
    }
}
