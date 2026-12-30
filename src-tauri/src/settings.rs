//! Sumi's settings: one plain JSON file in the app's data folder, with no secret in it. It is read once at start,
//! and a damaged or unknown value falls back to its default rather than stop Sumi. The settings window
//! (src/components/Settings.svelte) changes it, and each change applies at once: the shortcuts here, the rest in the island,
//! which hears settings://changed. The window opens from the tray's menu and the command bar.

use std::io::Read;
use std::path::Path;
use std::sync::Mutex;

use serde::{Deserialize, Serialize};
use tauri::{
    AppHandle, Emitter, Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder, WindowEvent,
};

use crate::{
    apps, bar, clipboard, files, habits, island, power, startup, store, thermal, updates, weather,
};

/// The file, in the app's data folder, and the next one written beside it before it takes its place.
const FILE: &str = "settings.json";
const NEXT: &str = "settings.json.tmp";
/// Far more than the file ever holds: a bigger one is read as damaged.
const FILE_BYTES: u64 = 16 * 1024;
/// The levels the low battery peek may fire at. Above 20 %, a ring wouldn't be red yet as it warned.
const LOWS: [u8; 3] = [10, 15, power::LOW];
/// The temperatures, in °C, the hot warning may fire at instead of each part's own (thermal.rs).
const HOTS: [u8; 3] = [70, 80, 90];

const CODE: &str = "https://github.com/Rateur/sumi";
const BUG: &str = "https://github.com/Rateur/sumi/issues/new?template=bug_report.yml";

/// The island's language: Windows' own, or one picked.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    #[default]
    System,
    En,
    Fr,
}

/// Whether a kind keeps the island out at rest, or lets it tuck itself into the line.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Rest {
    Stays,
    Tucks,
}

/// What each kind does at rest, as `AUTO` in src/lib/tuck.ts has it by default.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
#[serde(default)]
pub struct Tuck {
    music: Rest,
    timer: Rest,
    time: Rest,
}

impl Default for Tuck {
    fn default() -> Self {
        Tuck {
            music: Rest::Stays,
            timer: Rest::Tucks,
            time: Rest::Tucks,
        }
    }
}

/// The shortcut picked for each, as `Win+Alt+S`, or none for the first free one of its defaults (bar.rs).
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(default)]
pub struct Shortcuts {
    pub bar: Option<String>,
    pub clipboard: Option<String>,
    pub capture: Option<String>,
    pub actions: Option<String>,
}

impl Shortcuts {
    /// In bar.rs's order: the command bar, the clipboard history, the capture, the list of actions.
    pub fn each(&self) -> [Option<&str>; 4] {
        [&self.bar, &self.clipboard, &self.capture, &self.actions].map(Option::as_deref)
    }

    fn each_mut(&mut self) -> [&mut Option<String>; 4] {
        [
            &mut self.bar,
            &mut self.clipboard,
            &mut self.capture,
            &mut self.actions,
        ]
    }
}

/// The format a colour clicked in a capture is copied in.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Colour {
    #[default]
    Hex,
    Rgb,
    Hsl,
}

/// What the file holds. Mirrored as `Settings` in src/lib/settings.ts. Start with Windows isn't in it: the `Run` key
/// is its truth, since Task Manager can turn it off (startup.rs).
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(default)]
pub struct Settings {
    pub language: Language,
    pub tuck: Tuck,
    pub shortcuts: Shortcuts,
    pub colour: Colour,
    /// Whether a timer that ends chimes (timers.rs).
    pub chime: bool,
    /// The battery level the low peek fires at, one of `LOWS` (power.rs).
    pub low: u8,
    /// Whether the hot warning is on, and the temperature it fires at, one of `HOTS`, or `None` for each part's own
    /// (thermal.rs).
    pub heat: bool,
    pub hot: Option<u8>,
    /// The screen the island sits on, by Windows' path for it, or `None` to follow the main screen (island.rs).
    pub screen: Option<String>,
    /// Whether the island keeps out of screen shares, recordings and screenshots.
    pub unshared: bool,
    /// Whether the command bar learns from what Enter does, and keeps it (habits.rs). On from the start.
    pub habits: bool,
    /// Whether Sumi asks GitHub for a newer version at launch and as the settings open, once a day at most
    /// (updates.rs). On from the start.
    pub updates: bool,
    /// Whether the command bar finds files and folders by name, from an index held in memory (files.rs). Off from
    /// the start.
    pub files: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            language: Language::default(),
            tuck: Tuck::default(),
            shortcuts: Shortcuts::default(),
            colour: Colour::default(),
            chime: true,
            low: power::LOW,
            heat: true,
            hot: None,
            screen: None,
            unshared: false,
            habits: true,
            updates: true,
            files: false,
        }
    }
}

impl Settings {
    /// The settings in `text`, or the defaults when it isn't Sumi's JSON. A value that doesn't read, such as one from a
    /// later version, goes back to its default alone; the four shortcuts and what tucks go back as a group.
    fn parse(text: &[u8]) -> Self {
        let Ok(mut kept) = serde_json::from_slice::<serde_json::Map<_, _>>(text) else {
            return Self::default();
        };
        kept.retain(|key, value| {
            serde_json::from_value::<Self>(serde_json::json!({ key: value })).is_ok()
        });
        serde_json::from_value(kept.into())
            .map(Settings::checked)
            .unwrap_or_default()
    }

    /// A shortcut that doesn't read as one, or a battery level or a temperature the window doesn't offer, goes back to
    /// its default alone.
    fn checked(mut self) -> Self {
        if !LOWS.contains(&self.low) {
            self.low = power::LOW;
        }
        self.hot = self.hot.filter(|hot| HOTS.contains(hot));
        self.screen = self.screen.filter(|id| !id.is_empty());
        for shortcut in self.shortcuts.each_mut() {
            if shortcut
                .as_deref()
                .is_some_and(|label| bar::parse(label).is_none())
            {
                *shortcut = None;
            }
        }
        self
    }

    /// The kept settings, and whether there were none: Sumi's first start since it has settings.
    fn load(dir: &Path) -> (Self, bool) {
        let file = match std::fs::File::open(dir.join(FILE)) {
            Ok(file) => file,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return (Self::default(), true),
            Err(_) => return (Self::default(), false),
        };
        let mut text = Vec::new();
        // A file cut at the limit no longer reads as JSON, and so gives the defaults.
        if file.take(FILE_BYTES).read_to_end(&mut text).is_err() {
            return (Self::default(), false);
        }
        (Self::parse(&text), false)
    }

    fn save(&self, dir: &Path) -> std::io::Result<()> {
        let text = serde_json::to_vec_pretty(self).map_err(std::io::Error::other)?;
        clipboard::replace(dir, FILE, NEXT, &text)
    }
}

/// The settings in force.
pub struct Kept(Mutex<Settings>);

/// Reads the settings and manages them. On the first start, Sumi starts with Windows from then on, and the file is
/// written so the next start isn't the first.
pub fn start(app: &AppHandle) {
    let dir = app.path().app_data_dir();
    let (settings, first) = dir
        .as_deref()
        .map_or((Settings::default(), false), Settings::load);
    startup::at_start(app, first);
    if first && let Ok(dir) = dir {
        let _ = settings.save(&dir);
    }
    app.manage(Kept(Mutex::new(settings)));
}

/// The settings in force, or the defaults before setup has read them.
pub fn get(app: &AppHandle) -> Settings {
    app.try_state::<Kept>()
        .and_then(|kept| kept.0.lock().ok().map(|settings| settings.clone()))
        .unwrap_or_default()
}

/// What the settings window shows. Mirrored as `View` in src/lib/settings.ts.
#[derive(Serialize)]
pub struct View {
    settings: Settings,
    /// The shortcut each one got, in bar.rs's order: the one picked, a default, or none.
    keys: [Option<String>; 4],
    /// Whether Sumi starts with Windows.
    startup: bool,
    /// Whether the clipboard history is on, and whether one is kept.
    clipboard: (bool, bool),
    /// Whether the weather's yes is kept.
    weather: bool,
    /// The newer version GitHub gave, if any.
    update: Option<String>,
    /// Whether the Microsoft Store installed this Sumi, and updates it.
    store: bool,
    version: &'static str,
    /// Every screen, and the one the settings pick while it is there, by its path now.
    screens: Vec<island::Screen>,
    chosen: Option<String>,
}

fn view(app: &AppHandle) -> View {
    let settings = get(app);
    let screens = island::screens();
    let chosen = island::chosen(&screens, settings.screen.as_deref()).map(|s| s.id.clone());
    View {
        settings,
        keys: bar::held(app),
        startup: startup::is_on(app),
        clipboard: clipboard::state(app),
        weather: weather::kept(app),
        update: updates::found(app),
        store: store::packaged(),
        version: env!("CARGO_PKG_VERSION"),
        screens,
        chosen,
    }
}

#[tauri::command]
pub fn settings_view(app: AppHandle) -> View {
    view(&app)
}

/// Keeps `settings`, applies them and tells the island. A shortcut Windows refuses keeps the one it had: the window
/// sees it didn't take.
#[tauri::command]
pub fn settings_set(app: AppHandle, settings: Settings) -> View {
    let mut settings = settings.checked();
    let kept = get(&app);
    let before = kept.shortcuts;
    if settings.shortcuts != before {
        let took = bar::register(&app, settings.shortcuts.each());
        if took.contains(&false) {
            let old = before.each().map(|label| label.map(String::from));
            for ((shortcut, took), old) in
                settings.shortcuts.each_mut().into_iter().zip(took).zip(old)
            {
                if !took {
                    *shortcut = old;
                }
            }
            bar::register(&app, settings.shortcuts.each());
        }
    }
    if let Some(kept) = app.try_state::<Kept>()
        && let Ok(mut current) = kept.0.lock()
    {
        *current = settings.clone();
    }
    if let Ok(dir) = app.path().app_data_dir() {
        let _ = settings.save(&dir);
    }
    thermal::watch(&app, settings.heat);
    files::watch(&app, settings.files);
    if kept.habits && !settings.habits {
        habits::forget(&app);
    }
    if settings.screen != kept.screen {
        island::repick();
    }
    if settings.unshared != kept.unshared
        && let Some(window) = app.get_webview_window("island")
    {
        island::exclude(&window, false);
    }
    let _ = app.emit("settings://changed", &settings);
    view(&app)
}

/// Start with Windows, turned on or off from the window.
#[tauri::command]
pub fn settings_startup(app: AppHandle, on: bool) -> View {
    startup::set(&app, on);
    view(&app)
}

/// What the window's buttons do besides a setting.
#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Act {
    /// The clipboard history's pause and clear, and the weather's forget, as in the tray's menu.
    Pause,
    Clear,
    Forget,
    /// Sumi's code, and a new bug report, on GitHub.
    Code,
    Bug,
}

/// Not async, so on the main thread, as the tray's menu calls the same.
#[tauri::command]
pub fn settings_act(app: AppHandle, act: Act) -> View {
    match act {
        Act::Pause => clipboard::pause(&app),
        Act::Clear => clipboard::clear(&app),
        Act::Forget => weather::forget(&app),
        // On a thread of its own: a browser can take a moment to answer.
        Act::Code => drop(std::thread::spawn(|| apps::open(CODE))),
        Act::Bug => drop(std::thread::spawn(|| apps::open(BUG))),
    }
    view(&app)
}

/// Lets go of Sumi's shortcuts while the window records a new one, so pressing one of them reaches it.
#[tauri::command]
pub fn settings_record(app: AppHandle, recording: bool) {
    if recording {
        bar::release(&app);
    } else {
        bar::register(&app, get(&app).shortcuts.each());
    }
}

/// Opens the window from the command bar, `Ctrl+,` or the welcome's news, which let the focus go to it, on `page` when
/// one is given, or gives the focus back if it can't open. Async: a window built in a command that isn't deadlocks on
/// Windows.
#[tauri::command]
pub async fn settings_open(window: WebviewWindow, page: Option<String>) {
    bar::let_go(&window);
    if !open(window.app_handle(), page.as_deref()) {
        bar::give_back(&window);
    }
}

/// Shows the window, or builds it from tauri.conf.json, where it isn't created at start. Closed, it is gone: nothing
/// of it stays in memory. False when it can't open. A `page` of lowercase letters is the one it shows: in the URL's
/// fragment when it is built, and through settings://page when it is already open.
pub fn open(app: &AppHandle, page: Option<&str>) -> bool {
    updates::check(app);
    let page = page
        .filter(|p| !p.is_empty() && p.len() <= 16 && p.bytes().all(|b| b.is_ascii_lowercase()));
    if let Some(window) = app.get_webview_window("settings") {
        if let Some(page) = page {
            let _ = window.emit("settings://page", page);
        }
        let _ = window.unminimize();
        return window.set_focus().is_ok();
    }
    let Some(mut config) = app
        .config()
        .app
        .windows
        .iter()
        .find(|w| w.label == "settings")
        .cloned()
    else {
        return false;
    };
    if let (Some(page), WebviewUrl::App(path)) = (page, &config.url) {
        config.url = WebviewUrl::App(format!("{}#{page}", path.display()).into());
    }
    let Ok(window) = WebviewWindowBuilder::from_config(app, &config).and_then(|b| b.build()) else {
        return false;
    };
    // Closed while it recorded a shortcut, the shortcuts come back.
    let app = app.clone();
    window.on_window_event(move |event| {
        if let WindowEvent::Destroyed = event {
            bar::register(&app, get(&app).shortcuts.each());
        }
    });
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    const DEFAULTS: &str = r#"{"language":"system","tuck":{"music":"stays","timer":"tucks","time":"tucks"},"shortcuts":{"bar":null,"clipboard":null,"capture":null,"actions":null},"colour":"hex","chime":true,"low":20,"heat":true,"hot":null,"screen":null,"unshared":false,"habits":true,"updates":true,"files":false}"#;

    fn folder(name: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("sumi-settings-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        dir
    }

    #[test]
    fn defaults_speak_the_page_shape() {
        // The same text is in src/lib/settings.test.ts.
        assert_eq!(
            serde_json::to_string(&Settings::default()).ok().as_deref(),
            Some(DEFAULTS)
        );
        assert_eq!(Settings::parse(DEFAULTS.as_bytes()), Settings::default());
    }

    #[test]
    fn reads_what_the_window_wrote() {
        let text = r#"{"language":"fr","tuck":{"music":"tucks","timer":"stays","time":"stays"},"shortcuts":{"bar":"Ctrl+Alt+K","clipboard":null,"capture":"Win+Shift+X","actions":null},"colour":"hsl","chime":false,"low":10,"heat":false,"hot":80,"screen":"\\\\?\\DISPLAY#DEL41A8#5&1&0&UID4352#{e6f07b5f-ee97-4a90-b076-33f57bf4eaa7}","unshared":true,"habits":false,"updates":false,"files":true}"#;
        let settings = Settings::parse(text.as_bytes());
        assert_eq!(settings.language, Language::Fr);
        assert_eq!(settings.tuck.music, Rest::Tucks);
        assert_eq!(
            settings.shortcuts.each(),
            [Some("Ctrl+Alt+K"), None, Some("Win+Shift+X"), None]
        );
        assert_eq!(settings.colour, Colour::Hsl);
        assert!(!settings.chime);
        assert_eq!(settings.low, 10);
        assert!(!settings.heat);
        assert_eq!(settings.hot, Some(80));
        assert_eq!(
            settings.screen.as_deref(),
            Some(r"\\?\DISPLAY#DEL41A8#5&1&0&UID4352#{e6f07b5f-ee97-4a90-b076-33f57bf4eaa7}")
        );
        assert!(settings.unshared);
        assert!(!settings.habits);
        assert!(!settings.updates);
        assert!(settings.files);
        assert_eq!(serde_json::to_string(&settings).ok().as_deref(), Some(text));
    }

    #[test]
    fn an_empty_screen_follows_the_main_one() {
        for text in [r#"{"screen":""}"#, r#"{"screen":null}"#, "{}"] {
            assert_eq!(Settings::parse(text.as_bytes()).screen, None, "{text}");
        }
        assert_eq!(Settings::parse(br#"{"screen":7}"#), Settings::default());
    }

    #[test]
    fn a_damaged_file_gives_the_defaults() {
        for text in [
            "",
            "not json",
            "[]",
            "null",
            r#"{"language":"de"}"#,
            r#"{"colour":42}"#,
            r#"{"low":-5}"#,
            r#"{"chime":"yes"}"#,
            r#"{"hot":"own"}"#,
            r#"{"heat":1}"#,
            "{\"language\":\"fr\"",
        ] {
            assert_eq!(
                Settings::parse(text.as_bytes()),
                Settings::default(),
                "{text}"
            );
        }
    }

    #[test]
    fn a_value_that_does_not_read_leaves_the_others_alone() {
        let settings = Settings::parse(
            br#"{"language":"de","unshared":true,"habits":false,"updates":false,"colour":42}"#,
        );
        assert!(settings.unshared && !settings.habits && !settings.updates);
        assert_eq!(settings.language, Settings::default().language);
        assert_eq!(settings.colour, Settings::default().colour);
    }

    #[test]
    fn a_missing_value_takes_its_default_and_an_unknown_one_is_ignored() {
        let settings =
            Settings::parse(br#"{"language":"en","tuck":{"music":"tucks"},"theme":"light"}"#);
        assert_eq!(settings.language, Language::En);
        assert_eq!(
            settings.tuck,
            Tuck {
                music: Rest::Tucks,
                ..Tuck::default()
            }
        );
        assert_eq!(settings.colour, Colour::Hex);
    }

    #[test]
    fn a_battery_level_the_window_doesnt_offer_goes_back_to_20() {
        for (low, kept) in [(10, 10), (15, 15), (20, 20), (5, 20), (30, 20), (0, 20)] {
            let text = format!(r#"{{"low":{low}}}"#);
            assert_eq!(Settings::parse(text.as_bytes()).low, kept);
        }
    }

    #[test]
    fn a_temperature_the_window_doesnt_offer_goes_back_to_each_parts_own() {
        for (hot, kept) in [
            ("70", Some(70)),
            ("90", Some(90)),
            ("null", None),
            ("85", None),
            ("0", None),
        ] {
            let text = format!(r#"{{"hot":{hot}}}"#);
            assert_eq!(Settings::parse(text.as_bytes()).hot, kept);
        }
    }

    #[test]
    fn a_shortcut_that_isnt_one_goes_back_to_its_default() {
        let settings = Settings::parse(
            br#"{"shortcuts":{"bar":"S","clipboard":"Shift+V","capture":"Win+Alt+C"}}"#,
        );
        assert_eq!(
            settings.shortcuts.each(),
            [None, None, Some("Win+Alt+C"), None]
        );
    }

    #[test]
    fn the_first_start_is_the_one_without_a_file() {
        let dir = folder("first");
        assert_eq!(Settings::load(&dir), (Settings::default(), true));
        let settings = Settings {
            language: Language::Fr,
            ..Settings::default()
        };
        settings.save(&dir).expect("the temp folder is writable");
        assert_eq!(Settings::load(&dir), (settings, false));
        assert!(!dir.join(NEXT).exists());
        // A damaged file isn't a first start: Start with Windows is left as the user set it.
        std::fs::write(dir.join(FILE), "{").expect("the temp folder is writable");
        assert_eq!(Settings::load(&dir), (Settings::default(), false));
        // Nor is a huge one, read only up to the limit.
        std::fs::write(dir.join(FILE), vec![b' '; FILE_BYTES as usize * 2])
            .expect("the temp folder is writable");
        assert_eq!(Settings::load(&dir), (Settings::default(), false));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
