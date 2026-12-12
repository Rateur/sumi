//! The island's window: kept at the top center of the screen the settings pick, the main one by default, letting
//! clicks through everywhere but the shapes the page draws, closing the open panel on Esc, a click elsewhere or a
//! change of app, and telling the page when a window is dragged, so the island tucks out of Snap layouts' way. It
//! moves to another screen while hidden, and keeps out of screen shares when the settings ask.

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, LogicalSize, Manager, PhysicalPosition, WebviewWindow};

use crate::fullscreen::{self, Presence};
use crate::{settings, tray};

/// Poll ticks between the island starting to slide up and its window hiding. The content leaves, then the
/// island slides up (`FULLSCREEN` in src/lib/motion.ts): about 550 ms in all.
const HIDE_AFTER: u32 = 20;
/// Poll ticks after the window hides, at most, for a move to another screen to land: Windows gives the window the new
/// screen's scale in between, which resizes it.
const LAND: u32 = 10;

/// A screen the island can sit on. Mirrored as `Screen` in src/lib/settings.ts.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Screen {
    /// Windows' path for the monitor, as `\\?\DISPLAY#BOE0B81#4&7f7fffe&0&UID8388688#{…}`: what the settings keep.
    pub id: String,
    /// The monitor's own name, as Windows' display settings show it, or empty when it gives none.
    pub name: String,
    pub main: bool,
    /// Left, top, right, bottom, in physical pixels.
    pub bounds: [i32; 4],
    /// Its work area, without the taskbar, the same way: the settings' map draws the taskbar in the gap.
    pub work: [i32; 4],
    #[serde(skip)]
    pub dpi: u32,
    /// Its `HMONITOR`, which Windows gives anew when the screens change.
    #[serde(skip)]
    pub monitor: usize,
}

/// The model code in a monitor's path, `BOE0B81` in `\\?\DISPLAY#BOE0B81#…`.
fn model(id: &str) -> Option<&str> {
    id.split('#').nth(1).filter(|code| !code.is_empty())
}

/// The screen `id` names: the one with that path, or else the only one of the same model, since a switch of graphics
/// card can give the same screen a new path.
pub fn chosen<'a>(screens: &'a [Screen], id: Option<&str>) -> Option<&'a Screen> {
    let id = id?;
    screens.iter().find(|s| s.id == id).or_else(|| {
        let code = model(id)?;
        let mut same = screens.iter().filter(|s| model(&s.id) == Some(code));
        let one = same.next()?;
        same.next().is_none().then_some(one)
    })
}

/// The screen the island sits on: the one `id` names while it is there, else the main one.
pub fn pick<'a>(screens: &'a [Screen], id: Option<&str>) -> Option<&'a Screen> {
    chosen(screens, id)
        .or_else(|| screens.iter().find(|s| s.main))
        .or(screens.first())
}

/// Set by the settings when another screen is picked, read by the poll at its next tick.
static REPICK: AtomicBool = AtomicBool::new(false);

/// Moves the island to the screen the settings now pick, from the poll's next tick.
pub fn repick() {
    REPICK.store(true, Ordering::Relaxed);
}

/// Whether a move to another screen, `since` ticks after the island started to slide up, shows the window again: once
/// it hid, and `placed` says place() found it in place, or the wait ran out.
fn lands(since: u32, placed: bool) -> bool {
    since > HIDE_AFTER && (placed || since >= HIDE_AFTER + LAND)
}

/// Keeps the island out of screen shares, recordings and screenshots while `hidden`, and always when the settings
/// ask. The clipboard history's list and the capture hide it for a while: as they end, the setting holds again.
#[cfg(windows)]
pub fn exclude(window: &WebviewWindow, hidden: bool) {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        SetWindowDisplayAffinity, WDA_EXCLUDEFROMCAPTURE, WDA_NONE,
    };
    let affinity = if hidden || settings::get(window.app_handle()).unshared {
        WDA_EXCLUDEFROMCAPTURE
    } else {
        WDA_NONE
    };
    if let Ok(hwnd) = window.hwnd() {
        unsafe { SetWindowDisplayAffinity(hwnd.0, affinity) };
    }
}

#[cfg(not(windows))]
pub fn exclude(_: &WebviewWindow, _: bool) {}

/// Bounds in CSS pixels, relative to the window: the island, and the bubble and the privacy tag when they show.
/// Mirrored in `src/lib/shapes.ts`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Deserialize)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    pub radius: f64,
}

impl Rect {
    /// Follows the rounded corners, as the page does: a click in a corner falls through.
    pub fn contains(&self, x: f64, y: f64) -> bool {
        let (right, bottom) = (self.x + self.width, self.y + self.height);
        if !(x >= self.x && x < right && y >= self.y && y < bottom) {
            return false;
        }
        let r = self.radius;
        let dx = (self.x + r - x).max(x - (right - r)).max(0.0);
        let dy = (self.y + r - y).max(y - (bottom - r)).max(0.0);
        dx * dx + dy * dy <= r * r
    }
}

/// Where the island and its bubble are. The frontend sends them on every frame while they spring:
/// only what is drawn takes clicks, where a union of start and end would also catch the empty
/// corners around a growing panel.
#[derive(Default)]
pub struct IslandRects(pub Mutex<Vec<Rect>>);

#[tauri::command]
pub fn set_island_rects(state: tauri::State<'_, IslandRects>, rects: Vec<Rect>) {
    if let Ok(mut current) = state.0.lock() {
        *current = rects;
    }
}

/// Whether the panel is open, so Esc and clicks elsewhere are watched only while it is.
#[derive(Default)]
pub struct IslandExpanded(pub AtomicBool);

#[tauri::command]
pub fn set_island_expanded(state: tauri::State<'_, IslandExpanded>, expanded: bool) {
    state.0.store(expanded, Ordering::Relaxed);
}

/// Whether the island waits to tuck itself, so a click elsewhere is heard only then.
#[derive(Default)]
pub struct IslandWaiting(pub AtomicBool);

#[tauri::command]
pub fn set_island_waiting(state: tauri::State<'_, IslandWaiting>, waiting: bool) {
    state.0.store(waiting, Ordering::Relaxed);
}

/// The presence the poll last decided, for a page that loads after `island://presence` was sent.
pub struct IslandPresence(pub Mutex<Presence>);

#[tauri::command]
pub fn island_presence(state: tauri::State<'_, IslandPresence>) -> Presence {
    state.0.lock().map_or(Presence::Shown, |presence| *presence)
}

/// A window being moved or resized, as the poll follows it. It counts once the cursor leaves Windows' drag rectangle
/// around where the move began: a click on a title bar starts a move too, and must leave the island alone.
#[derive(Default)]
struct Move {
    /// Where the cursor was when the move began, while it lasts.
    from: Option<(i32, i32)>,
    /// What the page was last told.
    told: bool,
}

impl Move {
    /// One tick: whether Windows says a move is under way, the cursor, and how far it may go each way before it
    /// drags. Returns what to tell the page when that changes.
    fn step(&mut self, held: bool, cursor: (i32, i32), drag: (i32, i32)) -> Option<bool> {
        let now = match (held, self.from) {
            (false, _) => {
                self.from = None;
                false
            }
            (true, None) => {
                self.from = Some(cursor);
                false
            }
            (true, Some((x, y))) => {
                self.told || (cursor.0 - x).abs() > drag.0 || (cursor.1 - y).abs() > drag.1
            }
        };
        if now == self.told {
            return None;
        }
        self.told = now;
        Some(now)
    }
}

/// How far the cursor goes each way, in pixels, before Windows calls it a drag. A press on the screen capture that
/// goes farther is a box.
#[cfg(windows)]
pub fn drag() -> (i32, i32) {
    use windows_sys::Win32::UI::WindowsAndMessaging::{GetSystemMetrics, SM_CXDRAG, SM_CYDRAG};
    // SAFETY: no pointer and no handle; a failed read returns 0, and any move then counts.
    unsafe { (GetSystemMetrics(SM_CXDRAG), GetSystemMetrics(SM_CYDRAG)) }
}

#[cfg(not(windows))]
pub fn drag() -> (i32, i32) {
    (4, 4)
}

/// How long the cursor rests on the island before it grows: the Windows hover time, within reason.
/// Read on every arrival, so a changed setting applies without a restart.
fn hover_time() -> u32 {
    system_hover_time().clamp(200, 800)
}

#[cfg(windows)]
fn system_hover_time() -> u32 {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        SPI_GETMOUSEHOVERTIME, SystemParametersInfoW,
    };
    let mut ms: u32 = 400;
    unsafe { SystemParametersInfoW(SPI_GETMOUSEHOVERTIME, 0, (&raw mut ms).cast(), 0) };
    ms
}

#[cfg(not(windows))]
fn system_hover_time() -> u32 {
    400
}

/// Mouse buttons and Esc, one bit each, as [`keys`] reads them.
const MOUSE: u8 = 0b0111;
const ESCAPE: u8 = 0b1000;

/// Whether the keys read in two ticks in a row close the panel: Esc pressed anywhere,
/// or a mouse button pressed outside the island. Only a new press counts, not one held down.
pub fn dismisses(before: u8, now: u8, inside: bool) -> bool {
    escaped(before, now) || elsewhere(before, now, inside)
}

/// Whether Esc was just pressed: the batteries panel goes back from a ring's detail before it closes.
pub fn escaped(before: u8, now: u8) -> bool {
    (now & !before) & ESCAPE != 0
}

/// Whether a mouse button was just pressed outside the island.
pub fn elsewhere(before: u8, now: u8, inside: bool) -> bool {
    !inside && (now & !before) & MOUSE != 0
}

/// Whether the island takes the cursor this tick. A button already held when the cursor arrives,
/// as in a tab drag, a text selection or a window drag, passes through until every button is up.
/// A drag that starts on the island, on the progress bar for one, keeps the cursor until it ends.
pub fn takes_cursor(took: bool, inside: bool, held: bool) -> bool {
    (took && held) || (inside && (took || !held))
}

/// Reads the buttons and Esc without taking them: the click or the key still reaches the app underneath.
/// Reads nothing while an elevated app has focus (UIPI), which is why a change of app also closes the panel.
#[cfg(windows)]
fn keys() -> u8 {
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
        GetAsyncKeyState, VK_ESCAPE, VK_LBUTTON, VK_MBUTTON, VK_RBUTTON,
    };
    [VK_LBUTTON, VK_RBUTTON, VK_MBUTTON, VK_ESCAPE]
        .into_iter()
        .enumerate()
        // Non-zero when down now, or pressed since the last read: a tap shorter than a tick still counts.
        .filter(|&(_, key)| unsafe { GetAsyncKeyState(i32::from(key)) } != 0)
        .fold(0, |bits, (i, _)| bits | 1 << i)
}

#[cfg(not(windows))]
fn keys() -> u8 {
    0
}

/// The app in front, which Windows tells even when it is elevated.
#[cfg(windows)]
fn foreground() -> usize {
    unsafe { windows_sys::Win32::UI::WindowsAndMessaging::GetForegroundWindow() as usize }
}

#[cfg(not(windows))]
fn foreground() -> usize {
    0
}

/// The window's rectangle as left, top and width, and the cursor from its top-left corner, in physical pixels. Plain
/// Win32 calls from the poll's thread: Tauri's getters make the same ones, but each after a round trip to the main
/// thread.
#[cfg(windows)]
fn window_and_cursor(window: usize) -> Option<([i32; 3], i32, i32)> {
    use windows_sys::Win32::Foundation::{HWND, POINT, RECT};
    use windows_sys::Win32::UI::WindowsAndMessaging::{GetCursorPos, GetWindowRect};

    let mut cursor = POINT { x: 0, y: 0 };
    let mut rect = RECT {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
    };
    // SAFETY: each call writes only to a local, and a window that went away makes them fail rather than misread.
    let read =
        unsafe { GetCursorPos(&mut cursor) != 0 && GetWindowRect(window as HWND, &mut rect) != 0 };
    read.then_some((
        [rect.left, rect.top, rect.right - rect.left],
        cursor.x - rect.left,
        cursor.y - rect.top,
    ))
}

#[cfg(not(windows))]
fn window_and_cursor(_: usize) -> Option<([i32; 3], i32, i32)> {
    None
}

/// The island's screen, as an `HMONITOR`, and its size in physical pixels: the screen under the window's top center,
/// where the island is, even when a screen narrower than the window leaves most of it on a neighbour.
#[cfg(windows)]
pub fn screen(window: usize) -> (usize, (i32, i32)) {
    use windows_sys::Win32::Foundation::{HWND, POINT, RECT};
    use windows_sys::Win32::Graphics::Gdi::{
        GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromPoint,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::GetWindowRect;
    // SAFETY: each call writes only to a local. A window that went away reads as the main screen's corner, and a
    // screen that went away gives a size of 0.
    unsafe {
        let mut rect: RECT = std::mem::zeroed();
        GetWindowRect(window as HWND, &mut rect);
        let top = POINT {
            x: rect.left + (rect.right - rect.left) / 2,
            y: rect.top,
        };
        let monitor = MonitorFromPoint(top, MONITOR_DEFAULTTONEAREST);
        let mut info = MONITORINFO {
            cbSize: size_of::<MONITORINFO>() as u32,
            ..std::mem::zeroed()
        };
        GetMonitorInfoW(monitor, &mut info);
        let r = info.rcMonitor;
        (monitor as usize, (r.right - r.left, r.bottom - r.top))
    }
}

#[cfg(not(windows))]
pub fn screen(_: usize) -> (usize, (i32, i32)) {
    (0, (0, 0))
}

/// Whether the cursor is on the island's screen.
#[cfg(windows)]
fn cursor_on(window: usize) -> bool {
    use windows_sys::Win32::Foundation::POINT;
    use windows_sys::Win32::Graphics::Gdi::{MONITOR_DEFAULTTONULL, MonitorFromPoint};
    use windows_sys::Win32::UI::WindowsAndMessaging::GetCursorPos;
    let mut cursor = POINT { x: 0, y: 0 };
    // SAFETY: the call writes only to a local.
    unsafe {
        GetCursorPos(&mut cursor) != 0
            && MonitorFromPoint(cursor, MONITOR_DEFAULTTONULL) as usize == screen(window).0
    }
}

#[cfg(not(windows))]
fn cursor_on(_: usize) -> bool {
    true
}

/// Every screen, with the names Windows gives them, in its order. Empty when it can't tell: the island stays put.
#[cfg(windows)]
pub fn screens() -> Vec<Screen> {
    use windows_sys::Win32::Devices::Display::{
        DISPLAYCONFIG_DEVICE_INFO_GET_SOURCE_NAME, DISPLAYCONFIG_DEVICE_INFO_GET_TARGET_NAME,
        DISPLAYCONFIG_MODE_INFO, DISPLAYCONFIG_PATH_INFO, DISPLAYCONFIG_SOURCE_DEVICE_NAME,
        DISPLAYCONFIG_TARGET_DEVICE_NAME, DisplayConfigGetDeviceInfo, GetDisplayConfigBufferSizes,
        QDC_ONLY_ACTIVE_PATHS, QueryDisplayConfig,
    };
    use windows_sys::Win32::Foundation::{LPARAM, RECT};
    use windows_sys::Win32::Graphics::Gdi::{
        EnumDisplayMonitors, GetMonitorInfoW, HDC, HMONITOR, MONITORINFOEXW,
    };
    use windows_sys::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};
    use windows_sys::Win32::UI::WindowsAndMessaging::MONITORINFOF_PRIMARY;
    use windows_sys::core::BOOL;

    fn text(wide: &[u16]) -> String {
        let end = wide.iter().position(|&c| c == 0).unwrap_or(wide.len());
        String::from_utf16_lossy(&wide[..end])
    }

    unsafe extern "system" fn each(monitor: HMONITOR, _: HDC, _: *mut RECT, list: LPARAM) -> BOOL {
        // SAFETY: `list` is the Vec below, which EnumDisplayMonitors lends to this callback on the same thread, one
        // call at a time, and only until it returns.
        unsafe { (*(list as *mut Vec<HMONITOR>)).push(monitor) };
        1
    }

    // Each screen's GDI name, as `\\.\DISPLAY1`, with its path and its own name, from Windows' display paths.
    let mut named = Vec::new();
    let (mut paths, mut modes) = (0u32, 0u32);
    // SAFETY: each call writes only to locals sized from the counts Windows gave, and to the two structs, whose
    // header says their size. A failed call leaves the names out.
    unsafe {
        if GetDisplayConfigBufferSizes(QDC_ONLY_ACTIVE_PATHS, &mut paths, &mut modes) == 0 {
            let mut path: Vec<DISPLAYCONFIG_PATH_INFO> =
                (0..paths).map(|_| std::mem::zeroed()).collect();
            let mut mode: Vec<DISPLAYCONFIG_MODE_INFO> =
                (0..modes).map(|_| std::mem::zeroed()).collect();
            if QueryDisplayConfig(
                QDC_ONLY_ACTIVE_PATHS,
                &mut paths,
                path.as_mut_ptr(),
                &mut modes,
                mode.as_mut_ptr(),
                std::ptr::null_mut(),
            ) == 0
            {
                path.truncate(paths as usize);
                for p in &path {
                    let mut source: DISPLAYCONFIG_SOURCE_DEVICE_NAME = std::mem::zeroed();
                    source.header.r#type = DISPLAYCONFIG_DEVICE_INFO_GET_SOURCE_NAME;
                    source.header.size = size_of::<DISPLAYCONFIG_SOURCE_DEVICE_NAME>() as u32;
                    source.header.adapterId = p.sourceInfo.adapterId;
                    source.header.id = p.sourceInfo.id;
                    let mut target: DISPLAYCONFIG_TARGET_DEVICE_NAME = std::mem::zeroed();
                    target.header.r#type = DISPLAYCONFIG_DEVICE_INFO_GET_TARGET_NAME;
                    target.header.size = size_of::<DISPLAYCONFIG_TARGET_DEVICE_NAME>() as u32;
                    target.header.adapterId = p.targetInfo.adapterId;
                    target.header.id = p.targetInfo.id;
                    if DisplayConfigGetDeviceInfo((&raw mut source).cast()) == 0
                        && DisplayConfigGetDeviceInfo((&raw mut target).cast()) == 0
                    {
                        named.push((
                            text(&source.viewGdiDeviceName),
                            text(&target.monitorDevicePath),
                            text(&target.monitorFriendlyDeviceName),
                        ));
                    }
                }
            }
        }
    }

    let mut monitors: Vec<HMONITOR> = Vec::new();
    // SAFETY: the callback only pushes to `monitors`, which outlives the call.
    unsafe {
        EnumDisplayMonitors(
            std::ptr::null_mut(),
            std::ptr::null(),
            Some(each),
            (&raw mut monitors) as LPARAM,
        )
    };
    let sides = |r: RECT| [r.left, r.top, r.right, r.bottom];
    monitors
        .into_iter()
        .filter_map(|monitor| {
            // SAFETY: each call writes only to a local, whose size it is told; a screen that went away fails.
            unsafe {
                let mut info: MONITORINFOEXW = std::mem::zeroed();
                info.monitorInfo.cbSize = size_of::<MONITORINFOEXW>() as u32;
                let (mut dpi, mut unused) = (0u32, 0u32);
                if GetMonitorInfoW(monitor, (&raw mut info).cast()) == 0
                    || GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut dpi, &mut unused) != 0
                {
                    return None;
                }
                let device = text(&info.szDevice);
                let (id, name) = named
                    .iter()
                    .find(|(gdi, ..)| *gdi == device)
                    .map(|(_, id, name)| (id.clone(), name.clone()))
                    .unwrap_or_default();
                Some(Screen {
                    id,
                    name,
                    main: info.monitorInfo.dwFlags & MONITORINFOF_PRIMARY != 0,
                    bounds: sides(info.monitorInfo.rcMonitor),
                    work: sides(info.monitorInfo.rcWork),
                    dpi,
                    monitor: monitor as usize,
                })
            }
        })
        .collect()
}

#[cfg(not(windows))]
pub fn screens() -> Vec<Screen> {
    Vec::new()
}

/// What `place` reads: the screen's work area and DPI, the window's rectangle and client area, and its DPI.
type Placement = ([i32; 4], u32, [i32; 4], [i32; 4], u32);

/// The same values as `place` reads, but with plain Win32 calls from the poll's thread: each of Tauri's getters waits
/// for the main thread to answer.
#[cfg(windows)]
fn placement(window: usize, screen: &Screen) -> Option<Placement> {
    use windows_sys::Win32::Foundation::{HWND, RECT};
    use windows_sys::Win32::UI::HiDpi::GetDpiForWindow;
    use windows_sys::Win32::UI::WindowsAndMessaging::{GetClientRect, GetWindowRect};

    let sides = |r: RECT| [r.left, r.top, r.right, r.bottom];
    // SAFETY: each call writes only to a local, and a window that went away makes them fail rather than misread.
    unsafe {
        let (mut outer, mut inner): (RECT, RECT) = (std::mem::zeroed(), std::mem::zeroed());
        let read = GetWindowRect(window as HWND, &mut outer) != 0
            && GetClientRect(window as HWND, &mut inner) != 0;
        let dpi = GetDpiForWindow(window as HWND);
        (read && dpi != 0).then(|| (screen.work, screen.dpi, sides(outer), sides(inner), dpi))
    }
}

#[cfg(not(windows))]
fn placement(_: usize, _: &Screen) -> Option<Placement> {
    None
}

/// The wait, after the island comes back, for its screen's size from before the hide: a game's resolution can come
/// back a moment after the game leaves the front.
struct Settle {
    /// Ticks left to wait.
    left: u32,
    /// The screen's size to come back to.
    before: (i32, i32),
}

impl Settle {
    /// One tick while the island shows, with the screen's size `now`: whether the poll moves the window. While
    /// waiting, only once the screen is back. Otherwise once the window `moved` or changed size, as a new scale or a
    /// screen that goes does, and once a second. The size to come back to is taken only when the presence check ran,
    /// and never while waiting: a game that changes the resolution after it comes to the front stays unseen until the
    /// next check.
    fn step(&mut self, now: (i32, i32), checked: bool, moved: bool, second: bool) -> bool {
        if self.left == 0 {
            if checked {
                self.before = now;
            }
            return moved || second;
        }
        if now == self.before {
            self.left = 0;
            return true;
        }
        self.left -= 1;
        false
    }
}

/// Whether nothing needs the cursor: once the window is hidden, or while the screen is off, but not while the island
/// slides up before its window hides.
fn rests(presence: Presence, hiding: bool, dark: bool) -> bool {
    !hiding && (presence == Presence::Hidden || dark)
}

/// Top-left corner that centers a window of `width` on the top edge of an area.
pub fn top_center(area_x: i32, area_y: i32, area_width: u32, width: u32) -> (i32, i32) {
    let offset = (i64::from(area_width) - i64::from(width)) / 2;
    (area_x + offset as i32, area_y)
}

/// Gives the window its size on `screen` and moves it to the top center of that screen's work area, in physical pixels,
/// if it isn't there yet, and says whether it already was. The size comes from the screen's scale, which the window's
/// own takes until Windows moves it over. Callers don't run it while `fullscreen::set_visible` keeps it hidden for a
/// game: during one, the work area is the game's resolution, and the window would come back off center.
pub fn place(window: &WebviewWindow, screen: &Screen) -> tauri::Result<bool> {
    let mut was = true;
    let mut width = window.outer_size()?.width;
    // Windows 10 keeps the old pixel size across a change of scale when windows don't draw while dragged.
    if let Some(config) = window
        .config()
        .app
        .windows
        .iter()
        .find(|w| w.label == window.label())
    {
        let size = LogicalSize::new(config.width, config.height)
            .to_physical::<u32>(f64::from(screen.dpi) / 96.0);
        if window.inner_size()? != size {
            window.set_size(size)?;
            width = size.width;
            was = false;
        }
    }
    let [left, top, right, _] = screen.work;
    let (x, y) = top_center(left, top, (right - left).max(0) as u32, width);
    if window.outer_position()? != PhysicalPosition::new(x, y) {
        window.set_position(PhysicalPosition::new(x, y))?;
        was = false;
    }
    Ok(was)
}

/// Lets clicks and drags through everywhere except over the island, tells the frontend when the cursor
/// enters it, with the hover time to wait, or leaves it, when the open panel should close, when a window is
/// dragged, and of a click elsewhere while the island waits to tuck itself, keeps the window in place when the
/// resolution, the scale or the taskbar changes, moves it to the screen the settings pick, the tray icon's scale
/// with the main screen's, and hides it while something is fullscreen.
// shortcut: polls the cursor 30 times a second, so a press is judged where the cursor is at the next tick, and the
// first touch or pen tap on the island reaches the app underneath. A window region built from the rects would decide
// on the press itself: switch when touch matters or profiling shows a cost.
/// `trigger` and `presence` are what setup found before showing the window.
pub fn follow_cursor(
    app: AppHandle,
    window: WebviewWindow,
    mut trigger: Option<usize>,
    mut presence: Presence,
) {
    std::thread::spawn(move || {
        #[cfg(windows)]
        let hwnd = window.hwnd().map_or(0, |hwnd| hwnd.0 as usize);
        #[cfg(not(windows))]
        let hwnd = 0;
        let mut rect = [0; 3];
        let mut scale = 1.0;
        let mut settle = Settle {
            left: 0,
            before: screen(hwnd).1,
        };
        // The screens last read, and the one the island goes on.
        let mut known = Vec::new();
        let mut target: Option<Screen> = None;
        // What place() last found in place.
        let mut placed = None;
        let mut over = None;
        let mut before = None;
        let mut clicked = None;
        let mut tick: u32 = 0;
        let mut moves = Move::default();
        // Going, the island slides up off the screen and then the window hides. Coming back, the window
        // shows first and then the island drops down.
        let mut hide_at = None;
        // The tick a move to another screen began, while it lasts: the same slide up, then the drop on the new one.
        let mut hop: Option<u32> = None;
        // The command bar brings the island itself to the front: that change of app is not one that closes it.
        let own = hwnd;
        fullscreen::wakes_me();
        loop {
            // The poll rests until the next check, unless a change of app or the screen coming back on wakes it first.
            let resting = rests(
                presence,
                hide_at.is_some() || hop.is_some(),
                fullscreen::dark(),
            );
            if resting {
                std::thread::park_timeout(Duration::from_secs(1));
            } else {
                std::thread::sleep(Duration::from_millis(33));
            }
            tick = tick.wrapping_add(1);
            if hide_at == Some(tick) {
                hide_at = None;
                let _ = fullscreen::set_visible(&window, false);
            }
            if let Some(start) = hop {
                let since = tick.wrapping_sub(start);
                if since >= HIDE_AFTER {
                    if since == HIDE_AFTER {
                        let _ = fullscreen::set_visible(&window, false);
                    }
                    let placed = target
                        .as_ref()
                        .is_none_or(|screen| place(&window, screen).unwrap_or(false));
                    if lands(since, placed) {
                        hop = None;
                        let _ = fullscreen::set_visible(&window, true);
                        let _ = app.emit("island://presence", presence);
                    }
                }
            }
            let second = tick.is_multiple_of(30);
            // F11 and in-page fullscreen keep the same window in front: the once-a-second check catches them.
            let checked = fullscreen::switched() || second || resting;
            if checked {
                let (next, now) = fullscreen::check(hwnd, trigger);
                trigger = next;
                if now != presence {
                    let hides = now == Presence::Hidden;
                    if hides != (presence == Presence::Hidden) {
                        app.state::<IslandExpanded>()
                            .0
                            .store(false, Ordering::Relaxed);
                        over = None;
                        if hides {
                            // The app gets every click from now on, even one where the island was.
                            let _ = window.set_ignore_cursor_events(true);
                            // A move to another screen already slid the island up: its window hides when it would
                            // have, or stays hidden where it is.
                            hide_at = match hop.take() {
                                Some(start) => (tick.wrapping_sub(start) < HIDE_AFTER)
                                    .then(|| start.wrapping_add(HIDE_AFTER)),
                                None => Some(tick.wrapping_add(HIDE_AFTER)),
                            };
                        } else if hide_at.take().is_none() {
                            // Back after the window hid, rather than before. Placed below, once the screen is back.
                            let _ = fullscreen::set_visible(&window, true);
                            settle.left = 30;
                        }
                    }
                    if let Ok(mut current) = app.state::<IslandPresence>().0.lock() {
                        *current = now;
                    }
                    // A move under way tells the page once it lands.
                    if hop.is_none() {
                        let _ = app.emit("island://presence", now);
                    }
                    presence = now;
                }
            }
            if presence == Presence::Hidden || hop.is_some() {
                continue;
            }
            let Some((now_rect, x, y)) = window_and_cursor(hwnd) else {
                continue;
            };
            // Windows resizes the window for a new scale, and moves it off a screen that goes: center it again at
            // once, not at the next second.
            let moved = now_rect != rect;
            if now_rect[2] != rect[2] {
                // shortcut: where Windows keeps the old pixel width on a new scale (Windows 10, no contents while
                // dragging), the hit test uses the old scale until the once-a-second place() resizes the window.
                // Read the scale every second too if that shows.
                scale = window.scale_factor().unwrap_or(scale);
            }
            rect = now_rect;
            let (monitor, size) = screen(hwnd);
            if second || moved || REPICK.swap(false, Ordering::Relaxed) {
                let now = screens();
                if now != known {
                    // The settings window lists them again.
                    let _ = app.emit("island://screens", ());
                    known = now;
                }
                if let Some(main) = known.iter().find(|s| s.main) {
                    tray::rescale(&app, main.dpi);
                }
                target = pick(&known, settings::get(&app).screen.as_deref()).cloned();
                // On another screen, the island slides up, its window moves while hidden, and the island drops.
                if target.as_ref().is_some_and(|s| s.monitor != monitor) {
                    hop = Some(tick);
                    app.state::<IslandExpanded>()
                        .0
                        .store(false, Ordering::Relaxed);
                    over = None;
                    placed = None;
                    let _ = window.set_ignore_cursor_events(true);
                    let _ = app.emit("island://presence", Presence::Hidden);
                    continue;
                }
            }
            if settle.step(size, checked, moved, second)
                && let Some(screen) = target.as_ref().filter(|s| s.monitor == monitor)
            {
                // place() waits on the main thread for each value it reads: it runs only once one of them changed.
                let now = placement(hwnd, screen);
                if now.is_none() || now != placed {
                    let was = place(&window, screen).unwrap_or(false);
                    placed = now.filter(|_| was);
                }
            }
            // A window dragged on another screen leaves the island alone.
            if let Some(moving) =
                moves.step(fullscreen::moving() && cursor_on(hwnd), (x, y), drag())
            {
                let _ = app.emit("island://moving", moving);
            }
            let (x, y) = (f64::from(x) / scale, f64::from(y) / scale);
            let inside = app
                .state::<IslandRects>()
                .0
                .lock()
                .is_ok_and(|rects| rects.iter().any(|r| r.contains(x, y)));
            let keys = keys();
            let takes = takes_cursor(over == Some(true), inside, keys & MOUSE != 0);
            // Once events are ignored the page never hears the cursor leave, so this is the source of truth.
            if over != Some(takes) && window.set_ignore_cursor_events(!takes).is_ok() {
                over = Some(takes);
                let _ = app.emit("island://pointer", takes.then(hover_time));
            }
            let expanded = app.state::<IslandExpanded>();
            if expanded.0.load(Ordering::Relaxed) {
                let now = (keys, foreground());
                let esc = before.is_some_and(|(keys, _)| escaped(keys, now.0));
                if before
                    // A press the island took is on it, even when a quick drag left its edge before this tick.
                    .is_some_and(|(keys, front)| {
                        (front != now.1 && now.1 != own)
                            || dismisses(keys, now.0, inside || over == Some(true))
                    })
                {
                    expanded.0.store(false, Ordering::Relaxed);
                    let _ = app.emit("island://dismiss", esc);
                }
                before = Some(now);
            } else {
                before = None;
            }
            if app.state::<IslandWaiting>().0.load(Ordering::Relaxed) {
                if clicked
                    .is_some_and(|before| elsewhere(before, keys, inside || over == Some(true)))
                {
                    let _ = app.emit("island://elsewhere", ());
                }
                clicked = Some(keys);
            } else {
                clicked = None;
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    const PILL: Rect = Rect {
        x: 234.0,
        y: 8.0,
        width: 132.0,
        height: 34.0,
        radius: 17.0,
    };

    #[test]
    fn contains_points_inside_and_on_the_top_and_left_edges() {
        assert!(PILL.contains(300.0, 20.0));
        assert!(PILL.contains(234.0, 25.0));
        assert!(PILL.contains(300.0, 8.0));
    }

    #[test]
    fn excludes_the_rounded_corners() {
        assert!(!PILL.contains(235.0, 9.0));
        assert!(!PILL.contains(364.0, 40.0));
        assert!(PILL.contains(240.0, 20.0));
    }

    #[test]
    fn excludes_points_outside_and_on_the_bottom_right_edge() {
        assert!(!PILL.contains(233.9, 20.0));
        assert!(!PILL.contains(366.0, 20.0));
        assert!(!PILL.contains(300.0, 42.0));
        assert!(!Rect::default().contains(0.0, 0.0));
    }

    #[test]
    fn esc_closes_wherever_the_cursor_is() {
        assert!(dismisses(0, ESCAPE, true));
        assert!(dismisses(0, ESCAPE, false));
        assert!(escaped(0, ESCAPE));
        assert!(!escaped(0, 0b001) && !escaped(ESCAPE, ESCAPE));
    }

    #[test]
    fn a_click_closes_only_outside_the_island() {
        for button in [0b001, 0b010, 0b100] {
            assert!(dismisses(0, button, false));
            assert!(!dismisses(0, button, true));
        }
    }

    #[test]
    fn a_key_held_down_does_not_close_again() {
        assert!(!dismisses(ESCAPE, ESCAPE, false));
        assert!(!dismisses(MOUSE, MOUSE, false));
        assert!(!dismisses(ESCAPE, 0, false));
    }

    #[test]
    fn a_new_click_outside_is_elsewhere_but_not_esc_or_one_inside() {
        assert!(elsewhere(0, 0b001, false));
        assert!(!elsewhere(0, 0b001, true));
        assert!(!elsewhere(0, ESCAPE, false));
        assert!(!elsewhere(0b001, 0b001, false));
    }

    #[test]
    fn a_second_button_pressed_while_one_is_held_closes() {
        assert!(dismisses(0b001, 0b011, false));
    }

    #[test]
    fn takes_the_cursor_only_over_the_island() {
        assert!(takes_cursor(false, true, false));
        assert!(!takes_cursor(false, false, false));
    }

    #[test]
    fn a_drag_from_elsewhere_crosses_until_every_button_is_up() {
        assert!(!takes_cursor(false, true, true));
        assert!(takes_cursor(false, true, false));
    }

    #[test]
    fn a_press_on_the_island_keeps_it() {
        assert!(takes_cursor(true, true, true));
        // Even out of the island, until the button is up.
        assert!(takes_cursor(true, false, true));
        assert!(!takes_cursor(true, false, false));
    }

    const NATIVE: (i32, i32) = (1920, 1080);
    const GAME: (i32, i32) = (1280, 720);

    #[test]
    fn coming_back_waits_for_the_screen_size_from_before_the_hide() {
        let mut settle = Settle {
            left: 2,
            before: NATIVE,
        };
        // Still the game's resolution, even on a check and a new width: no move, and the size to wait for stays.
        assert!(!settle.step(GAME, true, true, true));
        assert_eq!((settle.left, settle.before), (1, NATIVE));
        // The screen is back: the window moves and the wait ends.
        assert!(settle.step(NATIVE, false, false, false));
        assert_eq!(settle.left, 0);
    }

    #[test]
    fn a_screen_that_doesnt_come_back_ends_the_wait() {
        let mut settle = Settle {
            left: 1,
            before: NATIVE,
        };
        assert!(!settle.step(GAME, false, false, false));
        assert_eq!(settle.left, 0);
        // The next check takes the new size, and the once-a-second move runs.
        assert!(settle.step(GAME, true, false, true));
        assert_eq!(settle.before, GAME);
    }

    #[test]
    fn otherwise_places_on_a_new_width_and_once_a_second() {
        let mut settle = Settle {
            left: 0,
            before: NATIVE,
        };
        assert!(settle.step(NATIVE, false, true, false));
        assert!(settle.step(NATIVE, true, false, true));
        assert!(!settle.step(NATIVE, false, false, false));
        // A game that changes the resolution between two checks doesn't change the size to come back to.
        assert!(!settle.step(GAME, false, false, false));
        assert_eq!(settle.before, NATIVE);
    }

    #[test]
    fn a_click_on_a_title_bar_is_no_move() {
        let mut moves = Move::default();
        assert_eq!(moves.step(true, (100, 100), (4, 4)), None);
        assert_eq!(moves.step(true, (103, 96), (4, 4)), None);
        assert_eq!(moves.step(false, (103, 96), (4, 4)), None);
    }

    #[test]
    fn a_drag_past_the_drag_rectangle_is_a_move_until_it_ends() {
        let mut moves = Move::default();
        assert_eq!(moves.step(true, (100, 100), (4, 4)), None);
        assert_eq!(moves.step(true, (100, 105), (4, 4)), Some(true));
        // Back near where it began, it is still the same move.
        assert_eq!(moves.step(true, (100, 100), (4, 4)), None);
        assert_eq!(moves.step(false, (300, 20), (4, 4)), Some(false));
    }

    #[test]
    fn each_move_starts_from_its_own_press() {
        let mut moves = Move::default();
        moves.step(true, (100, 100), (4, 4));
        moves.step(false, (100, 100), (4, 4));
        assert_eq!(moves.step(true, (500, 500), (4, 4)), None);
        assert_eq!(moves.step(true, (506, 500), (4, 4)), Some(true));
    }

    #[test]
    fn the_poll_rests_once_the_window_is_hidden_or_the_screen_off() {
        assert!(rests(Presence::Hidden, false, false));
        assert!(rests(Presence::Shown, false, true));
        assert!(rests(Presence::Quiet, false, true));
        assert!(!rests(Presence::Shown, false, false));
        assert!(!rests(Presence::Quiet, false, false));
    }

    #[test]
    fn the_poll_keeps_its_pace_while_the_island_slides_up() {
        assert!(!rests(Presence::Hidden, true, false));
        assert!(!rests(Presence::Hidden, true, true));
    }

    const GUID: &str = "{e6f07b5f-ee97-4a90-b076-33f57bf4eaa7}";

    fn shown(model: &str, instance: &str, main: bool) -> Screen {
        Screen {
            id: format!(r"\\?\DISPLAY#{model}#{instance}#{GUID}"),
            main,
            ..Screen::default()
        }
    }

    #[test]
    fn follows_the_main_screen_until_one_is_chosen() {
        let screens = [
            shown("DEL41A8", "5&1&0&UID4352", false),
            shown("BOE0B81", "4&7f7fffe&0&UID8388688", true),
        ];
        assert_eq!(pick(&screens, None), Some(&screens[1]));
        assert_eq!(pick(&screens, Some(&screens[0].id)), Some(&screens[0]));
        assert_eq!(chosen(&screens, None), None);
    }

    #[test]
    fn a_chosen_screen_unplugged_falls_back_to_the_main_one_and_stays_chosen() {
        let screens = [shown("BOE0B81", "4&7f7fffe&0&UID8388688", true)];
        let gone = shown("DEL41A8", "5&1&0&UID4352", false).id;
        assert_eq!(chosen(&screens, Some(&gone)), None);
        assert_eq!(pick(&screens, Some(&gone)), Some(&screens[0]));
    }

    #[test]
    fn the_same_screen_on_another_graphics_card_is_still_the_one_chosen() {
        // This PC's panel has one path on its Intel GPU and another on its NVIDIA one.
        let screens = [
            shown("BOE0B81", "5&441b526&0&UID4357", false),
            shown("DEL41A8", "5&1&0&UID4352", true),
        ];
        let before = shown("BOE0B81", "4&7f7fffe&0&UID8388688", false).id;
        assert_eq!(pick(&screens, Some(&before)), Some(&screens[0]));
    }

    #[test]
    fn two_screens_of_the_same_model_are_told_apart_by_their_path_only() {
        let screens = [
            shown("DEL41A8", "5&1&0&UID4352", true),
            shown("DEL41A8", "5&1&0&UID4353", false),
        ];
        assert_eq!(pick(&screens, Some(&screens[1].id)), Some(&screens[1]));
        let other = shown("DEL41A8", "4&9&0&UID1", false).id;
        assert_eq!(pick(&screens, Some(&other)), Some(&screens[0]));
    }

    #[test]
    fn without_a_main_screen_or_a_path_it_takes_the_first_one() {
        let screens = [shown("DEL41A8", "5&1&0&UID4352", false), Screen::default()];
        assert_eq!(pick(&screens, None), Some(&screens[0]));
        assert_eq!(pick(&screens, Some("garbage")), Some(&screens[0]));
        assert_eq!(pick(&[], None), None);
        assert_eq!(model(""), None);
    }

    #[test]
    fn a_move_to_another_screen_lands_once_the_window_is_in_place() {
        // Sliding up, the window stays.
        assert!(!lands(0, true));
        // It hides and moves, and Windows gives it the new scale before the next tick.
        assert!(!lands(HIDE_AFTER, true));
        assert!(!lands(HIDE_AFTER + 1, false));
        assert!(lands(HIDE_AFTER + 2, true));
        // A screen that never takes it shows it all the same.
        assert!(lands(HIDE_AFTER + LAND, false));
    }

    #[test]
    fn centers_on_the_primary_screen() {
        assert_eq!(top_center(0, 0, 1920, 600), (660, 0));
    }

    #[test]
    fn centers_on_a_screen_left_of_the_primary_one() {
        assert_eq!(top_center(-2560, 0, 2560, 900), (-1730, 0));
    }

    #[test]
    fn respects_a_taskbar_at_the_top() {
        assert_eq!(top_center(0, 48, 1920, 600), (660, 48));
    }

    #[test]
    fn handles_a_window_wider_than_the_area() {
        assert_eq!(top_center(0, 0, 500, 600), (-50, 0));
    }
}
