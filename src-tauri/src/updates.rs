//! Sumi's updates, through Tauri's updater. GitHub's latest release says its version in `latest.json`, and an
//! update's installer is checked against the public key built into Sumi (tauri.conf.json) before it runs, whatever
//! the download went through. Asked at launch, and as the settings open a day or more after the last ask, while the
//! settings' « Check every day » is on, which it is from the start; and whenever the user asks, from the settings or the
//! command bar. GitHub sees the address the request comes from. Nothing runs between two asks. Installing runs the
//! installer quietly, for this Windows user only, and Sumi starts again. The Microsoft Store's Sumi asks
//! GitHub nothing: the Store updates it.

use std::sync::Mutex;
use std::time::{Duration, Instant};

use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_updater::{Update, UpdaterExt};

use crate::{settings, store};

/// The asks on their own come at most this often.
const DAY: Duration = Duration::from_secs(24 * 60 * 60);
/// A GitHub that doesn't answer by then is no answer.
const TIMEOUT: Duration = Duration::from_secs(15);
/// The answer of the Store's Sumi to any ask. Mirrored in src/components/Island.svelte.
const STORE: &str = "store";

#[derive(Default)]
pub struct Updates {
    /// When Sumi last asked GitHub, and the newer version it found.
    asked: Mutex<Option<Instant>>,
    found: Mutex<Option<String>>,
}

/// The latest release, when it is newer than this Sumi.
async fn latest(app: &AppHandle) -> Result<Option<Update>, String> {
    if store::packaged() {
        return Err(STORE.into());
    }
    let updater = app
        .updater_builder()
        .timeout(TIMEOUT)
        .build()
        .map_err(|e| e.to_string())?;
    match updater.check().await {
        // A latest release without latest.json comes from before 0.14: nothing newer to install.
        Err(tauri_plugin_updater::Error::ReleaseNotFound) => Ok(None),
        checked => checked.map_err(|e| e.to_string()),
    }
}

/// Keeps what GitHub said, and tells the page and the settings window of a newer version.
fn heard(app: &AppHandle, version: Option<String>) {
    let state = app.state::<Updates>();
    if let Ok(mut asked) = state.asked.lock() {
        *asked = Some(Instant::now());
    }
    if let Ok(mut found) = state.found.lock() {
        found.clone_from(&version);
    }
    if let Some(version) = version {
        let _ = app.emit("updates://found", version);
    }
}

/// At launch and as the settings open: asks GitHub, unless the settings say not to or it asked within a day. A failed
/// ask says nothing, and the next one comes a day later.
pub fn check(app: &AppHandle) {
    let state = app.state::<Updates>();
    let recent = state
        .asked
        .lock()
        .map(|asked| asked.is_some_and(|at| at.elapsed() < DAY))
        .unwrap_or(true);
    if recent || !settings::get(app).updates {
        return;
    }
    if let Ok(mut asked) = state.asked.lock() {
        *asked = Some(Instant::now());
    }
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        if let Ok(update) = latest(&app).await {
            heard(&app, update.map(|u| u.version));
        }
    });
}

/// The newer version found earlier, for the page as it starts and the settings window.
pub fn found(app: &AppHandle) -> Option<String> {
    app.state::<Updates>()
        .found
        .lock()
        .ok()
        .and_then(|found| found.clone())
}

/// Asked from the settings or the command bar: the newer version, none when Sumi is up to date, or why GitHub
/// couldn't say.
#[tauri::command]
pub async fn updates_check(app: AppHandle) -> Result<Option<String>, String> {
    let version = latest(&app).await?.map(|u| u.version);
    heard(&app, version.clone());
    Ok(version)
}

#[tauri::command]
pub fn updates_found(app: AppHandle) -> Option<String> {
    found(&app)
}

/// Downloads the newer version, says how far it got in percent, checks its signature, then runs its installer and
/// quits: the installer starts Sumi again. An error leaves Sumi as it was.
#[tauri::command]
pub async fn updates_install(app: AppHandle) -> Result<(), String> {
    let update = latest(&app).await?.ok_or("Sumi is up to date")?;
    let mut got = 0;
    let mut said = None;
    update
        .download_and_install(
            |chunk, total| {
                got += chunk;
                let percent = total
                    .filter(|t| *t > 0)
                    .map(|t| (got as u64 * 100 / t).min(100) as u8);
                if percent.is_some() && percent != said {
                    said = percent;
                    let _ = app.emit("updates://progress", percent);
                }
            },
            || {},
        )
        .await
        .map_err(|e| e.to_string())
}
