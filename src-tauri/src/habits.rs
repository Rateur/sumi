//! What the command bar learns from use (src/lib/habits.ts): each line typed, what Enter did with it and the hours of
//! the day it was used, fading with time. Kept only while the settings' « Learn from your habits » is on, sealed with
//! DPAPI in the app's local data folder as the clipboard history is: only this Windows user opens it. Turned off, the
//! file goes. A question sent to an assistant, a sum and big type are never in it, and nothing here goes on the
//! network.

use std::path::Path;

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};

use crate::{clipboard, settings, weather};

/// The sealed habits, in the app's local data folder.
const KEPT: &str = "habits";
/// The next ones, written beside them before they take their place.
const NEXT: &str = "habits.tmp";
/// As many as the page keeps (`KEEP` in habits.ts).
const HABITS: usize = 200;
/// Longer than any line or choice the bar keeps, in bytes.
const TEXT_BYTES: usize = 512;

/// One line and the choice it led to: `t` its last use in ms, `h` its faded uses by hour. Mirrored as `Habit` in
/// src/lib/habits.ts.
#[derive(Debug, Deserialize, PartialEq, Serialize)]
pub struct Habit {
    q: String,
    k: String,
    t: i64,
    h: Vec<f64>,
}

impl Habit {
    /// Some text, an hour for each of the day's 24, and no count below zero.
    fn fits(&self) -> bool {
        [&self.q, &self.k]
            .iter()
            .all(|text| !text.trim().is_empty() && text.len() <= TEXT_BYTES)
            && self.h.len() == 24
            && self.h.iter().all(|c| c.is_finite() && *c >= 0.0)
    }
}

/// What fits, at most `HABITS` of it.
fn checked(habits: Vec<Habit>) -> Vec<Habit> {
    habits
        .into_iter()
        .filter(Habit::fits)
        .take(HABITS)
        .collect()
}

/// The kept habits, or none when the file is missing or no longer opens: another user's, or a damaged one.
fn load(dir: &Path) -> Vec<Habit> {
    std::fs::read(dir.join(KEPT))
        .ok()
        .and_then(|sealed| clipboard::unprotect(&sealed))
        .and_then(|plain| serde_json::from_slice(&plain).ok())
        .map(checked)
        .unwrap_or_default()
}

fn save(dir: &Path, habits: &[Habit]) -> std::io::Result<()> {
    let sealed = serde_json::to_vec(habits)
        .ok()
        .and_then(|plain| clipboard::protect(&plain))
        .ok_or_else(|| std::io::Error::other("DPAPI refused"))?;
    clipboard::replace(dir, KEPT, NEXT, &sealed)
}

/// Deletes the kept habits, and the next ones a crash or a refused rename left beside them.
fn delete(dir: &Path) {
    for name in [KEPT, NEXT] {
        let _ = std::fs::remove_file(dir.join(name));
    }
}

/// `habits` without the weather's, by the name the page gives them (`habitKey` in src/lib/habits.ts).
fn dry(mut habits: Vec<Habit>) -> Vec<Habit> {
    habits.retain(|habit| !habit.k.starts_with("weather"));
    habits
}

/// The habits kept from an earlier start, or none while the settings don't allow them. Up to 0.15.0 the bar learned a
/// city before the weather's yes, and kept it after a forget: without a yes, those go.
#[tauri::command]
pub fn habits_kept(app: AppHandle) -> Vec<Habit> {
    if !settings::get(&app).habits {
        return Vec::new();
    }
    let Ok(dir) = app.path().app_local_data_dir() else {
        return Vec::new();
    };
    let kept = load(&dir);
    if weather::kept(&app) {
        return kept;
    }
    let all = kept.len();
    let left = dry(kept);
    if left.len() < all {
        let _ = save(&dir, &left);
    }
    left
}

/// The habits after an Enter, kept while the settings allow them. Not async, so on the main thread and in order with
/// the settings turning them off.
#[tauri::command]
pub fn habits_keep(app: AppHandle, habits: Vec<Habit>) -> Result<(), String> {
    if !settings::get(&app).habits {
        return Ok(());
    }
    let dir = app.path().app_local_data_dir().map_err(|e| e.to_string())?;
    save(&dir, &checked(habits)).map_err(|e| e.to_string())
}

/// The settings turned them off: the file goes.
pub fn forget(app: &AppHandle) {
    if let Ok(dir) = app.path().app_local_data_dir() {
        delete(&dir);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn spotify() -> Habit {
        let mut h = vec![0.0; 24];
        h[19] = 2.5;
        Habit {
            q: "spot".into(),
            k: "app:Spotify".into(),
            t: 1_797_111_721_886,
            h,
        }
    }

    fn folder(name: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("sumi-habits-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        dir
    }

    #[test]
    fn without_a_yes_the_weather_s_cities_go_alone() {
        let named = |k: &str| Habit {
            k: k.into(),
            ..spotify()
        };
        let left = dry(vec![
            named("weather:paris"),
            named("app:Spotify"),
            named("weather"),
        ]);
        assert_eq!(left.len(), 1);
        assert_eq!(left[0].k, "app:Spotify");
    }

    #[test]
    fn takes_only_what_the_page_keeps() {
        assert!(spotify().fits());
        let long = "a".repeat(TEXT_BYTES + 1);
        let mut wrong = vec![
            Habit {
                q: " ".into(),
                ..spotify()
            },
            Habit {
                k: long,
                ..spotify()
            },
            Habit {
                h: vec![1.0; 23],
                ..spotify()
            },
        ];
        for count in [-1.0, f64::NAN, f64::INFINITY] {
            let mut habit = spotify();
            habit.h[3] = count;
            wrong.push(habit);
        }
        for habit in wrong {
            assert!(!habit.fits(), "{habit:?}");
        }
        let many = (0..HABITS + 5).map(|_| spotify()).collect();
        assert_eq!(checked(many).len(), HABITS);
    }

    #[test]
    fn speaks_the_page_shape() {
        let page = r#"[{"q":"spot","k":"app:Spotify","t":1797111721886,"h":[0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,2.5,0,0,0,0]}]"#;
        let habits: Vec<Habit> = serde_json::from_str(page).expect("the page's shape");
        assert_eq!(habits, vec![spotify()]);
    }

    #[test]
    fn a_missing_or_damaged_file_keeps_nothing() {
        let dir = folder("damaged");
        assert!(load(&dir).is_empty());
        std::fs::create_dir_all(&dir).expect("the temp folder is writable");
        std::fs::write(dir.join(KEPT), b"not sealed").expect("the temp folder is writable");
        assert!(load(&dir).is_empty());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[cfg(windows)]
    #[test]
    fn keeps_them_sealed_across_a_restart_and_forgets_them_all() {
        let dir = folder("kept");
        save(&dir, &[spotify()]).expect("the temp folder is writable");
        assert_eq!(load(&dir), vec![spotify()]);
        // Sealed: the line isn't in the file.
        let sealed = std::fs::read(dir.join(KEPT)).expect("the file is there");
        assert!(!sealed.windows(7).any(|w| w == b"Spotify"));
        // A save cut short before its rename.
        std::fs::copy(dir.join(KEPT), dir.join(NEXT)).expect("the temp folder is writable");
        delete(&dir);
        assert!(!dir.join(KEPT).exists());
        assert!(!dir.join(NEXT).exists());
        assert!(load(&dir).is_empty());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
