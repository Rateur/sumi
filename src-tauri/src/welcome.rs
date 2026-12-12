//! The first-launch welcome's flag: a file in the app's data folder holding the version that last said hello. A
//! missing file means the welcome is due, which also covers an upgrade from 0.5, which stored nothing. One from an
//! earlier release means its news are due: the welcome then says what's new instead. Only the page writes it, once
//! the welcome has shown its first line or a click skipped it.

use std::path::Path;

use tauri::{AppHandle, Manager};

const FLAG: &str = "last_version";

/// Whether the welcome is due. A doubt reads as no: a welcome missed beats one replayed at every start.
fn pending(dir: &Path) -> bool {
    dir.join(FLAG).try_exists().is_ok_and(|exists| !exists)
}

/// A version's release, its major and minor numbers: `0.13` of `0.13.2`.
fn release(version: &str) -> String {
    version
        .trim()
        .split('.')
        .take(2)
        .collect::<Vec<_>>()
        .join(".")
}

/// Whether the news are due: the welcome last played in another release. A doubt reads as no.
fn news(dir: &Path) -> bool {
    std::fs::read_to_string(dir.join(FLAG))
        .is_ok_and(|last| release(&last) != release(env!("CARGO_PKG_VERSION")))
}

fn done(dir: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(dir)?;
    std::fs::write(dir.join(FLAG), env!("CARGO_PKG_VERSION"))
}

#[tauri::command]
pub fn welcome_pending(app: AppHandle) -> bool {
    app.path().app_data_dir().is_ok_and(|dir| pending(&dir))
}

#[tauri::command]
pub fn news_pending(app: AppHandle) -> bool {
    app.path().app_data_dir().is_ok_and(|dir| news(&dir))
}

#[tauri::command]
pub fn welcome_done(app: AppHandle) -> Result<(), String> {
    let dir = app.path().app_data_dir().map_err(|e| e.to_string())?;
    done(&dir).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn is_due_until_done() {
        let dir = std::env::temp_dir().join(format!("sumi-welcome-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        assert!(pending(&dir));
        done(&dir).expect("the temp folder is writable");
        assert!(!pending(&dir));
        assert_eq!(
            std::fs::read_to_string(dir.join(FLAG)).ok().as_deref(),
            Some(env!("CARGO_PKG_VERSION"))
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn news_are_due_once_per_release() {
        let dir = std::env::temp_dir().join(format!("sumi-news-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        assert!(!news(&dir));
        std::fs::create_dir_all(&dir).expect("the temp folder is writable");
        std::fs::write(dir.join(FLAG), "0.5.9\n").expect("the temp folder is writable");
        assert!(news(&dir));
        let patch = format!("{}.99", release(env!("CARGO_PKG_VERSION")));
        std::fs::write(dir.join(FLAG), patch).expect("the temp folder is writable");
        assert!(!news(&dir));
        done(&dir).expect("the temp folder is writable");
        assert!(!news(&dir));
        assert_eq!(release("0.13.2"), "0.13");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
