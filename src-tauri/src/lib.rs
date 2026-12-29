//! Sumi's Windows side. `island` polls the cursor on a thread of its own and emits island://pointer,
//! island://presence, island://dismiss, island://moving, island://elsewhere and island://screens, as the screens
//! change; `fullscreen` hooks the foreground window and window moves on the main thread, hears the screen turn off and
//! on, and only feeds that poll. `tray` draws the tray icon as the page says and emits island://tuck from a left click
//! or the menu's tuck item.
//! `media` emits media://players and media://artwork, and `privacy` privacy://state, each from a thread of its own
//! that sleeps until Windows calls back; media's also wakes to read a late artwork again. `volume` emits volume://level
//! the same way, from a thread that runs only while the music panel is open. `power` emits power://plugged,
//! power://low, power://device, power://device-low, power://device-gone and power://battery the same way, with the
//! levels `fastpair`, `xbox` and `pads` read where Windows doesn't. `apps` reads Start's list once on a thread that
//! then ends, and `bar` hears the command bar's shortcuts through Windows. `clipboard` hears copies from a thread of its
//! own that sleeps in its message loop, once the history is allowed. `capture` runs a thread only from its shortcut
//! until its windows are gone, and emits capture://pixel and capture://box meanwhile. `timers`, `welcome` and `weather`
//! only answer the page: the first plays the timers' chime, the second keeps the welcome's flag, which also says when a release's news are due, the last
//! the weather's yes and city, and emits weather://forget from the tray's forget. `settings` keeps the settings file
//! and opens the settings window, and emits settings://changed as it changes them; `startup` writes the `Run` value
//! that starts Sumi with Windows, or turns the Store package's startup task on and off (`store`). `thermal` reads the temperatures as the page asks, and while the hot warning is on,
//! every minute on a thread of its own, which emits thermal://hot. `usage` samples the PC's usage once as the page
//! asks, and once a second on a thread that runs only while the gauges panel is open, which emits usage://tick.

mod apps;
mod bar;
mod capture;
mod clipboard;
mod fastpair;
mod files;
mod fullscreen;
mod habits;
mod island;
mod media;
mod pads;
mod power;
mod privacy;
mod razer;
mod settings;
mod startup;
mod store;
mod thermal;
mod timers;
mod tray;
mod updates;
mod usage;
mod volume;
mod weather;
mod welcome;
mod xbox;

use std::sync::Mutex;

use tauri::Manager;

pub fn run() {
    // One Sumi at a time: a second copy would draw a second island and a second tray icon. A dev build uses its
    // own name, so it still starts while the installed Sumi runs.
    #[cfg(windows)]
    {
        let name = if cfg!(debug_assertions) {
            r"Local\io.github.rateur.sumi.dev"
        } else {
            r"Local\io.github.rateur.sumi"
        };
        if already_running(name) {
            return;
        }
    }

    // A hang must not draw a frozen "Not responding" copy over the top of the screen.
    #[cfg(windows)]
    unsafe {
        windows_sys::Win32::UI::WindowsAndMessaging::DisableProcessWindowsGhosting();
    }
    // When an update closes Sumi (the Store's MSIX update, or the installer), Windows starts it again. Not after a
    // crash, a hang or a reboot: those would loop, or start a second island next to the one Windows already opens.
    #[cfg(windows)]
    unsafe {
        use windows_sys::Win32::System::Recovery::{
            RESTART_NO_CRASH, RESTART_NO_HANG, RESTART_NO_REBOOT, RegisterApplicationRestart,
        };
        RegisterApplicationRestart(
            std::ptr::null(),
            RESTART_NO_CRASH | RESTART_NO_HANG | RESTART_NO_REBOOT,
        );
    }

    tauri::Builder::default()
        // media::watch, privacy::watch and power::watch manage their own state.
        .manage(island::IslandRects::default())
        .manage(island::IslandExpanded::default())
        .manage(island::IslandWaiting::default())
        .manage(apps::Apps::default())
        .manage(bar::Bar::default())
        .manage(clipboard::Clipboard::default())
        .manage(files::Files::default())
        .manage(capture::Capture::default())
        .manage(volume::Volume::default())
        .manage(thermal::Thermal::default())
        .manage(usage::Usage::default())
        .manage(updates::Updates::default())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .invoke_handler(tauri::generate_handler![
            island::set_island_rects,
            island::set_island_expanded,
            island::island_presence,
            island::set_island_waiting,
            apps::apps_list,
            apps::has_claude,
            apps::app_icon,
            apps::app_launch,
            apps::assistant_open,
            apps::open_meteo,
            apps::place_find,
            apps::place_open,
            apps::site_open,
            apps::app_reveal,
            apps::settings_page,
            files::files_find,
            bar::bar_shortcut,
            bar::bar_focus,
            capture::capture_start,
            capture::capture_key,
            clipboard::clipboard_history,
            clipboard::clipboard_allow,
            clipboard::clipboard_paste,
            clipboard::clipboard_paths,
            clipboard::clipboard_open,
            clipboard::clipboard_hide,
            media::media_control,
            media::media_seek,
            media::media_players,
            power::battery,
            power::battery_ask,
            privacy::privacy_state,
            privacy::privacy_mute,
            privacy::privacy_settings,
            privacy::privacy_show,
            settings::settings_view,
            settings::settings_set,
            settings::settings_startup,
            settings::settings_act,
            settings::settings_record,
            settings::settings_open,
            thermal::temperatures,
            timers::timer_chime,
            tray::set_tray,
            tray::tray_menu,
            usage::usage,
            usage::usage_sample,
            volume::volume,
            weather::weather_kept,
            weather::weather_allow,
            weather::weather_city,
            habits::habits_kept,
            habits::habits_keep,
            updates::updates_check,
            updates::updates_found,
            updates::updates_install,
            welcome::welcome_pending,
            welcome::news_pending,
            welcome::welcome_done
        ])
        .setup(|app| {
            if cfg!(debug_assertions) {
                app.handle().plugin(
                    tauri_plugin_log::Builder::default()
                        .level(log::LevelFilter::Info)
                        .build(),
                )?;
            }

            settings::start(app.handle());
            updates::check(app.handle());
            bar::setup(app.handle(), settings::get(app.handle()).shortcuts.each());
            // Where the shortcut can still be found once the welcome has gone by.
            let tip = bar::bar_shortcut(app.handle().clone())
                .map_or("Sumi".into(), |keys| format!("Sumi · {keys}"));
            // The island has no title bar and no taskbar button: the tray icon is how you quit.
            tray::build(app, tip)?;
            weather::menu(app.handle());

            let window = app
                .get_webview_window("island")
                .ok_or("the island window is missing from tauri.conf.json")?;
            // Up to 0.15.0, WebView2 kept each line typed in the bar for its autofill, off since in tauri.conf.json.
            // What it kept goes: the pages store nothing else there.
            let _ = window.clear_all_browsing_data();
            let screens = island::screens();
            if let Some(screen) =
                island::pick(&screens, settings::get(app.handle()).screen.as_deref())
            {
                // Twice: a screen of another scale resizes the window as it moves there.
                island::place(&window, screen)?;
                island::place(&window, screen)?;
            }
            island::exclude(&window, false);
            window.set_ignore_cursor_events(true)?;
            // Decided before the window shows: a game already fullscreen keeps it hidden, and the page reads it at
            // once to choose between the drop and the welcome. Shown first all the same, so Tauri knows it visible.
            #[cfg(windows)]
            let own = window.hwnd().map_or(0, |hwnd| hwnd.0 as usize);
            #[cfg(not(windows))]
            let own = 0;
            let (trigger, presence) = fullscreen::check(own, None);
            app.manage(island::IslandPresence(Mutex::new(presence)));
            window.show()?;
            if presence == fullscreen::Presence::Hidden {
                fullscreen::set_visible(&window, false)?;
            }
            // Setup runs on the main thread, whose message loop delivers the hook's events.
            fullscreen::watch_foreground();
            fullscreen::watch_display();
            island::follow_cursor(app.handle().clone(), window, trigger, presence);
            media::watch(app.handle());
            privacy::watch(app.handle());
            power::watch(app.handle());
            apps::watch(app.handle());
            clipboard::watch(app.handle());
            thermal::watch(app.handle(), settings::get(app.handle()).heat);
            files::watch(app.handle(), settings::get(app.handle()).files);
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running Sumi");
}

/// Takes the named mutex `name` for the rest of the process, and says whether another process already holds it.
#[cfg(windows)]
fn already_running(name: &str) -> bool {
    use windows_sys::Win32::Foundation::{ERROR_ACCESS_DENIED, ERROR_ALREADY_EXISTS, GetLastError};
    use windows_sys::Win32::System::Threading::CreateMutexW;

    let name: Vec<u16> = name.encode_utf16().chain([0]).collect();
    // SAFETY: `name` is NUL-terminated and outlives the call; null attributes are allowed. The handle is never
    // closed on purpose: Windows frees the mutex when the process ends, and that is what keeps the guard up.
    // GetLastError is read right after, with no Win32 call in between.
    let error = unsafe {
        CreateMutexW(std::ptr::null(), 0, name.as_ptr());
        GetLastError()
    };
    // Access denied means the mutex exists but another copy (say, run as admin) made it.
    error == ERROR_ALREADY_EXISTS || error == ERROR_ACCESS_DENIED
}

#[cfg(all(test, windows))]
mod tests {
    use super::already_running;

    /// WebView2 keeps what is typed, in clear on the disk, in any window that doesn't say no.
    #[test]
    fn no_window_keeps_what_is_typed() {
        let config: serde_json::Value =
            serde_json::from_str(include_str!("../tauri.conf.json")).expect("the config is JSON");
        let windows = config["app"]["windows"].as_array().expect("the windows");
        assert_eq!(windows.len(), 2);
        for window in windows {
            assert_eq!(window["generalAutofillEnabled"], false, "{window}");
        }
    }

    #[test]
    fn a_second_copy_sees_the_first() {
        let name = format!(r"Local\io.github.rateur.sumi.test.{}", std::process::id());
        assert!(!already_running(&name));
        assert!(already_running(&name));
    }
}
