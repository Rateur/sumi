//! The command bar's shortcuts, the clipboard history's, the screen capture's and the list of actions', as the
//! settings pick them, and focus. The island never takes focus, except while the bar or its right-click menu is open or a capture runs: a
//! shortcut or a click lets Sumi come to the front, and the window it came from gets focus back on Esc or when the
//! bar closes.

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use tauri::{AppHandle, Emitter, Manager, WebviewWindow, Wry};
use tauri_plugin_global_shortcut::{GlobalShortcut, Modifiers, Shortcut, ShortcutState};

/// Sumi's four shortcuts, in this order everywhere: the command bar's, the clipboard history's, which opens the bar
/// on its list, the screen capture's, and the list of what the bar does'. Each press tells the page to open or close
/// its own.
const EVENTS: [&str; SHORTCUTS] = [
    "bar://toggle",
    "clipboard://toggle",
    "capture://toggle",
    "actions://toggle",
];
const SHORTCUTS: usize = 4;

/// Each one's defaults, tried in order when the settings pick none, and the first one Windows gives Sumi is kept.
/// Ctrl+Alt+S would take a letter from keyboards that type one with AltGr+S, and Ctrl+Shift+S is Save As. Win+V is
/// Windows' own clipboard history, Win+Shift+C PowerToys' colour picker, and Win+Alt+K Windows' microphone mute in
/// calls.
const DEFAULTS: [[&str; 2]; SHORTCUTS] = [
    ["Win+Alt+S", "Alt+Shift+S"],
    ["Win+Alt+V", "Alt+Shift+V"],
    ["Win+Alt+C", "Alt+Shift+C"],
    ["Win+Alt+A", "Alt+Shift+A"],
];

/// A label longer than any shortcut Sumi writes isn't one.
const LABEL_BYTES: usize = 32;

#[derive(Default)]
pub struct Bar {
    /// The shortcut each of the four got and its label, which every hint shows. None when other apps hold them all.
    held: Mutex<[Option<(String, Shortcut)>; SHORTCUTS]>,
    /// The window that had focus when the bar opened.
    previous: AtomicUsize,
    focusable: AtomicBool,
}

/// A shortcut as Sumi writes it, `Win+Alt+S`: any of Win, Ctrl, Alt and Shift, then a key. It needs Win, Ctrl or Alt,
/// so typing never sets one off.
pub fn parse(label: &str) -> Option<Shortcut> {
    if label.len() > LABEL_BYTES {
        return None;
    }
    let plugin: Vec<&str> = label
        .split('+')
        .map(|key| if key == "Win" { "Super" } else { key })
        .collect();
    let shortcut: Shortcut = plugin.join("+").parse().ok()?;
    shortcut
        .mods
        .intersects(Modifiers::SUPER | Modifiers::CONTROL | Modifiers::ALT)
        .then_some(shortcut)
}

/// Hears Windows' hotkeys, then takes the shortcuts the settings pick. If they can't be set up at all, nothing has
/// a shortcut. While the island is hidden in fullscreen, the page ignores a press.
pub fn setup(app: &AppHandle, chosen: [Option<&str>; SHORTCUTS]) {
    let plugin = app.plugin(
        tauri_plugin_global_shortcut::Builder::new()
            .with_handler(|app, shortcut, event| {
                if event.state != ShortcutState::Pressed {
                    return;
                }
                let which = app.state::<Bar>().held.lock().ok().and_then(|held| {
                    held.iter()
                        .position(|h| h.as_ref().is_some_and(|(_, s)| s == shortcut))
                });
                if let Some(which) = which {
                    let _ = app.emit(EVENTS[which], ());
                }
            })
            .build(),
    );
    if plugin.is_ok() {
        register(app, chosen);
    }
}

/// Takes each one's shortcut again: the one `chosen` in the settings, or else the first free one of its defaults.
/// Returns, for each, whether the chosen one took; true when none was chosen.
pub fn register(app: &AppHandle, chosen: [Option<&str>; SHORTCUTS]) -> [bool; SHORTCUTS] {
    let mut took = [true; SHORTCUTS];
    let Some(plugin) = app.try_state::<GlobalShortcut<Wry>>() else {
        return took;
    };
    let _ = plugin.unregister_all();
    // The plugin reports every refusal as text, so any refusal moves on: that combination isn't Sumi's to take.
    let free = |label: &str| {
        parse(label)
            .filter(|shortcut| plugin.register(*shortcut).is_ok())
            .map(|shortcut| (label.to_string(), shortcut))
    };
    let mut held: [Option<(String, Shortcut)>; SHORTCUTS] = Default::default();
    for (i, slot) in held.iter_mut().enumerate() {
        if let Some(label) = chosen[i] {
            *slot = free(label);
            took[i] = slot.is_some();
        }
        if slot.is_none() {
            *slot = DEFAULTS[i].into_iter().find_map(free);
        }
    }
    if let Ok(mut current) = app.state::<Bar>().held.lock() {
        *current = held;
    }
    took
}

/// Lets go of every shortcut, while the settings window records a new one.
pub fn release(app: &AppHandle) {
    if let Some(plugin) = app.try_state::<GlobalShortcut<Wry>>() {
        let _ = plugin.unregister_all();
    }
    if let Ok(mut held) = app.state::<Bar>().held.lock() {
        *held = Default::default();
    }
}

/// The label of each one's shortcut, as `Win+Alt+S`, or none.
pub fn held(app: &AppHandle) -> [Option<String>; SHORTCUTS] {
    app.state::<Bar>()
        .held
        .lock()
        .map(|held| held.clone().map(|h| h.map(|(label, _)| label)))
        .unwrap_or_default()
}

/// The shortcut that opens the bar, as `Win+Alt+S`, or nothing.
#[tauri::command]
pub fn bar_shortcut(app: AppHandle) -> Option<String> {
    let [bar, ..] = held(&app);
    bar
}

/// Takes focus as the bar opens, and gives it back as it closes.
#[tauri::command]
pub fn bar_focus(window: WebviewWindow, open: bool) {
    if open {
        take(&window);
    } else {
        give_back(&window);
    }
}

/// Remembers the window in front and comes in front of it. The shortcut was the last input, so Windows allows it;
/// Tauri has its own way around it otherwise. The screen capture takes it the same way, for its keys.
pub fn take(window: &WebviewWindow) {
    let bar = window.state::<Bar>();
    let front = foreground();
    if Some(front) != own(window) {
        bar.previous.store(front, Ordering::Relaxed);
    }
    if !bar.focusable.swap(true, Ordering::Relaxed) {
        let _ = window.set_focusable(true);
    }
    let _ = window.set_focus();
}

/// Stops taking focus, and lets whatever opens next come to the front, even an app that was already running.
pub fn let_go(window: &WebviewWindow) {
    if window
        .state::<Bar>()
        .focusable
        .swap(false, Ordering::Relaxed)
    {
        let _ = window.set_focusable(false);
    }
    allow_any_to_the_front();
}

/// Stops taking focus, and brings back the window that had it, unless the user already went somewhere else. Returns
/// the window brought back, or 0.
pub fn give_back(window: &WebviewWindow) -> usize {
    if window
        .state::<Bar>()
        .focusable
        .swap(false, Ordering::Relaxed)
    {
        let _ = window.set_focusable(false);
    }
    let previous = window.state::<Bar>().previous.swap(0, Ordering::Relaxed);
    if previous != 0 && own(window) == Some(foreground()) {
        bring_forward(previous);
        return previous;
    }
    0
}

/// Whether the bar holds focus, which it does only while open.
pub fn is_open(window: &WebviewWindow) -> bool {
    window.state::<Bar>().focusable.load(Ordering::Relaxed)
}

fn own(window: &WebviewWindow) -> Option<usize> {
    window.hwnd().ok().map(|hwnd| hwnd.0 as usize)
}

#[cfg(windows)]
fn foreground() -> usize {
    // SAFETY: takes no arguments and only reads.
    unsafe { windows_sys::Win32::UI::WindowsAndMessaging::GetForegroundWindow() as usize }
}

#[cfg(not(windows))]
fn foreground() -> usize {
    0
}

#[cfg(windows)]
fn bring_forward(window: usize) {
    use windows_sys::Win32::UI::WindowsAndMessaging::{IsWindow, SetForegroundWindow};
    // SAFETY: IsWindow accepts any value, and a window closed since then is skipped.
    unsafe {
        if IsWindow(window as _) != 0 {
            SetForegroundWindow(window as _);
        }
    }
}

#[cfg(not(windows))]
fn bring_forward(_: usize) {}

#[cfg(windows)]
fn allow_any_to_the_front() {
    use windows_sys::Win32::UI::WindowsAndMessaging::{ASFW_ANY, AllowSetForegroundWindow};
    // SAFETY: takes a plain value. It only works while Sumi is in front, which is when it matters.
    unsafe { AllowSetForegroundWindow(ASFW_ANY) };
}

#[cfg(not(windows))]
fn allow_any_to_the_front() {}

#[cfg(test)]
mod tests {
    use super::*;
    use tauri_plugin_global_shortcut::Code;

    #[test]
    fn reads_sumis_labels() {
        let shortcut = parse("Win+Alt+S").expect("a shortcut");
        assert_eq!(shortcut.mods, Modifiers::SUPER | Modifiers::ALT);
        assert_eq!(shortcut.key, Code::KeyS);
        assert_eq!(parse("Ctrl+Shift+1").map(|s| s.key), Some(Code::Digit1));
        assert_eq!(parse("Alt+F9").map(|s| s.key), Some(Code::F9));
        assert_eq!(parse("Ctrl+Alt+Space").map(|s| s.key), Some(Code::Space));
    }

    #[test]
    fn every_default_is_one() {
        for label in DEFAULTS.iter().flatten() {
            assert!(parse(label).is_some(), "{label}");
        }
    }

    #[test]
    fn needs_win_ctrl_or_alt_and_one_key() {
        for label in [
            "S",
            "Shift+S",
            "Win+Alt",
            "Win+Alt+S+D",
            "",
            "win+alt+s",
            "Win+Alt+Nope",
            &"A".repeat(40),
        ] {
            assert!(parse(label).is_none(), "{label}");
        }
    }
}
