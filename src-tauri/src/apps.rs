//! Start's apps for the command bar, and the hand-off of a question to an assistant. The list takes about 400 ms to
//! read, so it is read at startup on a thread of its own, kept in memory only, and read again in the background when
//! the bar opens if it is more than 10 minutes old. Only an app from that list can be launched, and an assistant's
//! link is built here from a fixed table, as is Open-Meteo's for the weather's credit. A website or a path typed in the
//! bar is checked here as the clipboard history's are: an http or https link, a file or a folder on this PC. A typed
//! file opens only when it's a document, a picture, music, a video or an archive; anything else is only shown. The clipboard history's links, addresses and files come here once `clipboard.rs` has checked them.

use std::collections::HashMap;
use std::fmt::Write;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager, State, WebviewWindow};

use crate::privacy::Icon;
use crate::{bar, clipboard};

/// How old the list may get before the bar opening reads it again, so an app installed since shows up.
const STALE: Duration = Duration::from_secs(10 * 60);
/// Claude's own limit for a prefilled question.
const LONGEST: usize = 14_000;
/// The longest link handed over. Windows passes it on a command line of at most 32,767 characters, and encoding
/// makes an accent 6 characters and an emoji 12.
pub const LONGEST_LINK: usize = 30_000;
/// How long what opens has to come to the front before the island gives focus back.
const SETTLE: Duration = Duration::from_millis(1_500);
/// Sumi's own id in Start: the identifier in tauri.conf.json, which its installer gives its shortcut.
const OWN_ID: &str = "io.github.rateur.sumi";
/// Where the weather comes from, opened by a click on the peek's credit, as its licence (CC BY 4.0) asks.
const OPEN_METEO: &str = "https://open-meteo.com";

/// An entry of Start's list: the name Start shows, and the id Windows opens it by. Mirrored in src/components/Island.svelte.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct App {
    pub name: String,
    pub id: String,
}

#[derive(Default)]
pub struct Apps {
    list: Mutex<Vec<App>>,
    /// When the list was last read. `None` until the first read ends.
    read_at: Mutex<Option<Instant>>,
    reading: AtomicBool,
    /// Whether Windows knows the `claude:` link, read with the list.
    claude: AtomicBool,
    icons: Mutex<HashMap<String, Option<Icon>>>,
}

impl Apps {
    fn knows(&self, id: &str) -> bool {
        self.list
            .lock()
            .is_ok_and(|list| list.iter().any(|app| app.id == id))
    }
}

/// Where a question goes. Mirrored in src/lib/intent.ts (`Target`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Target {
    Claude,
    Chatgpt,
    Gemini,
    Perplexity,
    Search,
}

/// The link a question opens, from a fixed table so a link that breaks is fixed in a patch release. Only Claude has
/// a documented app link, used when Windows knows its scheme; the others open their website, prefilled and never sent.
pub fn link(target: Target, query: &str, claude_app: bool) -> String {
    let base = match target {
        Target::Claude if claude_app => "claude://claude.ai/new?q=",
        Target::Claude => "https://claude.ai/new?q=",
        Target::Chatgpt => "https://chatgpt.com/?q=",
        // Community-observed, may break.
        Target::Gemini => "https://gemini.google.com/app?q=",
        Target::Perplexity => "https://www.perplexity.ai/search?q=",
        Target::Search => "https://www.google.com/search?q=",
    };
    let mut out = base.to_owned();
    let mut buf = [0; 4];
    // Cut between characters, never inside one.
    for c in query.chars().take(LONGEST) {
        let piece = encode(c.encode_utf8(&mut buf));
        if out.len() + piece.len() > LONGEST_LINK {
            break;
        }
        out.push_str(&piece);
    }
    out
}

/// Percent-encodes every byte but the unreserved ones, as `encodeURIComponent` does, so a question can neither add
/// a parameter nor leave the link.
pub fn encode(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for byte in text.bytes() {
        if byte.is_ascii_alphanumeric() || b"-_.~".contains(&byte) {
            out.push(char::from(byte));
        } else {
            let _ = write!(out, "%{byte:02X}");
        }
    }
    out
}

/// Whether an entry of Start's list is an app, rather than an uninstaller, a manual, a link to a website, or Sumi
/// itself: a bare `sumi` never offers to open Sumi.
pub fn is_app(name: &str, id: &str) -> bool {
    let (name, id) = (name.to_lowercase(), id.to_lowercase());
    let file = id.rsplit(['\\', '/']).next().unwrap_or(&id);
    let document = [
        ".url", ".txt", ".chm", ".pdf", ".html", ".htm", ".rtf", ".md",
    ]
    .iter()
    .any(|ext| id.ends_with(ext));
    let website = id.contains("://");
    let uninstaller = file.starts_with("unins")
        || ["uninstall", "désinstall", "desinstall"]
            .iter()
            .any(|word| name.starts_with(word));
    let manual = ["documentation", "readme", "release notes"]
        .iter()
        .any(|word| name.contains(word));
    !(document || website || uninstaller || manual || id == OWN_ID)
}

/// Reads the list at startup.
pub fn watch(app: &AppHandle) {
    read(app.clone());
}

/// Reads the list and Claude's link on a thread of its own, unless a read is already running. The thread ends with it.
fn read(app: AppHandle) {
    if app.state::<Apps>().reading.swap(true, Ordering::Relaxed) {
        return;
    }
    std::thread::spawn(move || {
        let apps = app.state::<Apps>();
        if let (Some(list), Ok(mut current)) = (os::list(), apps.list.lock()) {
            *current = list
                .into_iter()
                .filter(|app| is_app(&app.name, &app.id))
                .collect();
        }
        apps.claude.store(os::has_claude(), Ordering::Relaxed);
        // Set even when the read failed, so a failing one is tried again in 10 minutes, not on every opening.
        if let Ok(mut at) = apps.read_at.lock() {
            *at = Some(Instant::now());
        }
        apps.reading.store(false, Ordering::Relaxed);
    });
}

/// Start's apps, for the bar that just opened. A list more than 10 minutes old is read again for the next opening.
#[tauri::command]
pub fn apps_list(app: AppHandle, apps: State<'_, Apps>) -> Vec<App> {
    if apps
        .read_at
        .lock()
        .is_ok_and(|at| at.is_some_and(|at| at.elapsed() > STALE))
    {
        read(app);
    }
    apps.list
        .lock()
        .map(|list| list.clone())
        .unwrap_or_default()
}

/// Whether a question for Claude opens in its app.
#[tauri::command]
pub fn has_claude(apps: State<'_, Apps>) -> bool {
    apps.claude.load(Ordering::Relaxed)
}

/// An app's icon, read once and kept by id. The page shows a monogram until it arrives.
#[tauri::command]
pub async fn app_icon(app: AppHandle, id: String) -> Option<Icon> {
    let apps = app.state::<Apps>();
    if !apps.knows(&id) {
        return None;
    }
    if let Some(icon) = apps.icons.lock().ok()?.get(&id) {
        return icon.clone();
    }
    let read = {
        let id = id.clone();
        tauri::async_runtime::spawn_blocking(move || os::icon(&id))
            .await
            .ok()
            .flatten()
    };
    apps.icons.lock().ok()?.insert(id, read.clone());
    read
}

/// Opens an app from Start's list, and only one from it.
#[tauri::command]
pub async fn app_launch(window: WebviewWindow, id: String) -> bool {
    // The list may have been read again since the bar showed it.
    if !window.state::<Apps>().knows(&id) {
        bar::give_back(&window);
        return false;
    }
    let target = format!("shell:AppsFolder\\{id}");
    hand_off(&window, move || os::open(&target)).await
}

/// Shows the file an app from Start's list runs, selected in File Explorer: Ctrl+Enter in the bar. An app from the
/// Microsoft Store has no folder to show.
#[tauri::command]
pub async fn app_reveal(window: WebviewWindow, id: String) -> bool {
    let path = if window.state::<Apps>().knows(&id) {
        tauri::async_runtime::spawn_blocking(move || {
            os::target(&id).filter(|path| clipboard::path(path).is_some_and(clipboard::on_this_pc))
        })
        .await
        .ok()
        .flatten()
    } else {
        None
    };
    match path {
        Some(path) => reveal(&window, path).await,
        None => {
            bar::give_back(&window);
            false
        }
    }
}

/// An id Start writes as a known folder's GUID and a path under it: `{6D809377-…}\VideoLAN\VLC\vlc.exe`. The GUID
/// comes without its braces.
fn under_known(id: &str) -> Option<(&str, &str)> {
    let rest = id.strip_prefix('{')?;
    let (guid, path) = rest.split_once("}\\")?;
    (guid.len() == 36 && !path.is_empty()).then_some((guid, path))
}

/// Windows' Settings pages the bar opens by name, by their `ms-settings:` link. The page passes only the name; the
/// words that find each one are in src/lib/intent.ts (`PAGES`).
const PAGES: &[(&str, &str)] = &[
    ("sound", "ms-settings:sound"),
    ("mixer", "ms-settings:apps-volume"),
    ("display", "ms-settings:display"),
    ("nightlight", "ms-settings:nightlight"),
    ("bluetooth", "ms-settings:bluetooth"),
    ("wifi", "ms-settings:network-wifi"),
    ("network", "ms-settings:network-status"),
    ("vpn", "ms-settings:network-vpn"),
    ("hotspot", "ms-settings:network-mobilehotspot"),
    ("airplane", "ms-settings:network-airplanemode"),
    ("notifications", "ms-settings:notifications"),
    ("power", "ms-settings:powersleep"),
    ("saver", "ms-settings:batterysaver"),
    ("storage", "ms-settings:storagesense"),
    ("multitasking", "ms-settings:multitasking"),
    ("about", "ms-settings:about"),
    ("background", "ms-settings:personalization-background"),
    ("colors", "ms-settings:colors"),
    ("themes", "ms-settings:themes"),
    ("lockscreen", "ms-settings:lockscreen"),
    ("start", "ms-settings:personalization-start"),
    ("taskbar", "ms-settings:taskbar"),
    ("mouse", "ms-settings:mousetouchpad"),
    ("touchpad", "ms-settings:devices-touchpad"),
    ("keyboard", "ms-settings:typing"),
    ("printers", "ms-settings:printers"),
    ("apps", "ms-settings:appsfeatures"),
    ("defaultapps", "ms-settings:defaultapps"),
    ("startup", "ms-settings:startupapps"),
    ("accounts", "ms-settings:yourinfo"),
    ("signin", "ms-settings:signinoptions"),
    ("backup", "ms-settings:backup"),
    ("datetime", "ms-settings:dateandtime"),
    ("language", "ms-settings:regionlanguage"),
    ("gamemode", "ms-settings:gaming-gamemode"),
    ("accessibility", "ms-settings:easeofaccess"),
    ("privacy", "ms-settings:privacy"),
    ("microphone", "ms-settings:privacy-microphone"),
    ("camera", "ms-settings:privacy-webcam"),
    ("location", "ms-settings:privacy-location"),
    ("update", "ms-settings:windowsupdate"),
    ("recovery", "ms-settings:recovery"),
    ("activation", "ms-settings:activation"),
    ("troubleshoot", "ms-settings:troubleshoot"),
];

/// Opens one of Windows' Settings pages by its name in `PAGES`.
#[tauri::command]
pub async fn settings_page(window: WebviewWindow, page: String) -> bool {
    match PAGES.iter().find(|(name, _)| *name == page) {
        Some((_, link)) => hand_off(&window, move || os::open(link)).await,
        None => {
            bar::give_back(&window);
            false
        }
    }
}

/// Opens a question in an assistant or the search engine: Claude's app when Windows knows its link, else the browser.
#[tauri::command]
pub async fn assistant_open(window: WebviewWindow, target: Target, query: String) -> bool {
    let claude_app = window.state::<Apps>().claude.load(Ordering::Relaxed);
    let link = link(target, &query, claude_app);
    hand_off(&window, move || os::open(&link)).await
}

/// Opens Open-Meteo's site, from the weather peek's credit.
#[tauri::command]
pub async fn open_meteo(window: WebviewWindow) -> bool {
    hand_off(&window, || os::open(OPEN_METEO)).await
}

/// A file or a folder a line typed in the bar names on this PC. Mirrored in src/lib/intent.ts (`Place`).
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Place {
    /// The line read, as typed, so the page drops an answer for a line it no longer shows.
    pub line: String,
    pub path: String,
    /// File Explorer's name for one of your own folders or a drive, « Téléchargements », else its own name.
    pub name: String,
    pub folder: bool,
    /// A file Enter only shows in File Explorer: anything but a document, a picture, music, a video or an archive.
    pub shows: bool,
}

/// The kinds of files Enter opens in their app: documents, pictures, music, videos and archives. Any other file, a
/// program, a script, a shortcut or a type Sumi doesn't know, is only shown in its folder.
const OPENS: &[&str] = &[
    "pdf", "txt", "md", "csv", "rtf", "log", "epub", "doc", "docx", "xls", "xlsx", "ppt", "pptx",
    "odt", "ods", "odp", "png", "jpg", "jpeg", "gif", "webp", "bmp", "tif", "tiff", "heic", "avif",
    "ico", "mp3", "wav", "flac", "ogg", "m4a", "aac", "opus", "wma", "mp4", "mkv", "mov", "avi",
    "webm", "wmv", "m4v", "zip", "7z", "rar",
];

/// Whether Enter opens this file in its app, rather than showing it: a kind in `OPENS`, which Windows doesn't count as
/// one that runs code either.
fn opens(path: &str) -> bool {
    let ext = std::path::Path::new(path)
        .extension()
        .and_then(|ext| ext.to_str())
        .map(str::to_ascii_lowercase);
    ext.is_some_and(|ext| OPENS.contains(&ext.as_str())) && !os::dangerous(path)
}

/// A folder's path as the Shell must get it, ending in `\`. Without it, the Shell runs a program or a script of the same
/// name beside the folder: `setup.exe` for `setup`. In Windows' usual form only: with a `/` in it, it still does.
fn folder(path: &str) -> String {
    format!(r"{}\", path.trim_end_matches('\\'))
}

/// The file or the folder a typed path names: `C:\…`, `~\Downloads` or `%APPDATA%`. Off the main thread, as a
/// sleeping disk may take seconds to answer; a mapped network drive is never asked.
#[tauri::command]
pub async fn place_find(line: String) -> Option<Place> {
    tauri::async_runtime::spawn_blocking(move || find(&line))
        .await
        .ok()
        .flatten()
}

fn find(line: &str) -> Option<Place> {
    let home = std::env::var("USERPROFILE").ok();
    let expanded = expand(line, home.as_deref(), |name| std::env::var(name).ok())?;
    // A `:` past the drive's names a file's hidden stream, which nobody types to open.
    if expanded.get(2..).is_some_and(|rest| rest.contains(':')) {
        return None;
    }
    // One of your own folders typed as Windows names it, « ~\Téléchargements », is where it is on the disk.
    let expanded = os::shown_as(&expanded).unwrap_or(expanded);
    let path = clipboard::path(&expanded).filter(|path| clipboard::on_this_pc(path))?;
    // The Shell finds a path only in its usual form: `C:\a`, not `C:/a` or `C:\b\..\a`.
    place(line, &std::path::absolute(path).ok()?)
}

/// A file or a folder found on this PC, as the bar shows it for `line`: a typed path, or a match of the file search.
pub fn place(line: &str, path: &std::path::Path) -> Option<Place> {
    let folder = path.is_dir();
    let text = path.to_str()?.to_owned();
    let own = path
        .file_name()
        .and_then(|name| name.to_str())
        .map(str::to_owned);
    // Windows' name only for one of your own folders or a drive: another folder's desktop.ini could send the Shell
    // to another machine for it.
    let name = if folder {
        os::known(&text).or(own)
    } else {
        own
    }
    .unwrap_or_else(|| text.clone());
    Some(Place {
        line: line.to_owned(),
        shows: !folder && !opens(&text),
        path: text,
        name,
        folder,
    })
}

/// What follows `folder` in `path`, capitals aside, when `path` is that folder or a path under it: `\\a.pdf`, or `""`.
fn strip_folder<'a>(path: &'a str, folder: &str) -> Option<&'a str> {
    let head = path.get(..folder.len())?;
    let rest = &path[folder.len()..];
    (head.to_lowercase() == folder.to_lowercase()
        && (rest.is_empty() || rest.starts_with(['\\', '/'])))
    .then_some(rest)
}

/// A typed path with `~` and `%NAME%` replaced, quotes taken off, as Win+R reads one. A name Windows doesn't know
/// gives nothing.
fn expand(line: &str, home: Option<&str>, var: impl Fn(&str) -> Option<String>) -> Option<String> {
    let line = line.trim();
    let line = line
        .strip_prefix('"')
        .and_then(|inner| inner.strip_suffix('"'))
        .unwrap_or(line);
    let line = match line.strip_prefix('~') {
        Some(rest) if rest.is_empty() || rest.starts_with(['\\', '/']) => {
            format!("{}{rest}", home?)
        }
        _ => line.to_owned(),
    };
    let mut out = String::new();
    let mut rest = line.as_str();
    while let Some(start) = rest.find('%') {
        // A lone `%` is part of a name.
        let Some(len) = rest[start + 1..].find('%') else {
            break;
        };
        let end = start + 1 + len;
        out.push_str(&rest[..start]);
        out.push_str(&var(&rest[start + 1..end])?);
        rest = &rest[end + 1..];
    }
    out.push_str(rest);
    Some(out)
}

/// Opens a file or a folder a typed path named, once checked again: a folder in File Explorer, a document, a picture,
/// music, a video or an archive in the app Windows picks for it. Any other file is only shown selected, as is
/// anything `reveal` asks for: Ctrl+Enter in the bar.
#[tauri::command]
pub async fn place_open(window: WebviewWindow, path: String, reveal: bool) -> bool {
    let checked = path.clone();
    let opening = tauri::async_runtime::spawn_blocking(move || {
        // A file's hidden stream (`a.txt:b`) is no place, as for a typed path.
        if checked.get(2..).is_some_and(|rest| rest.contains(':')) {
            return None;
        }
        let path = clipboard::path(&checked).filter(|path| clipboard::on_this_pc(path))?;
        let path = std::path::absolute(path).ok()?;
        let text = path.to_str()?;
        Some(if reveal {
            None
        } else if path.is_dir() {
            Some(folder(text))
        } else {
            opens(text).then(|| text.to_owned())
        })
    })
    .await
    .ok()
    .flatten();
    match opening {
        Some(Some(target)) => hand_off(&window, move || os::open(&target)).await,
        Some(None) => self::reveal(&window, path).await,
        None => {
            bar::give_back(&window);
            false
        }
    }
}

/// Opens a website typed in the bar in the default browser: an http or https link only.
#[tauri::command]
pub async fn site_open(window: WebviewWindow, url: String) -> bool {
    match clipboard::link(&url) {
        Some(link) => open_checked(&window, link).await,
        None => {
            bar::give_back(&window);
            false
        }
    }
}

/// Opens one of Sumi's own pages, from the settings window: it needs no focus handed back.
pub fn open(url: &str) -> bool {
    os::open(url)
}

/// Opens a link or a `mailto:` that `clipboard.rs` checked, in the app Windows picks for it.
pub async fn open_checked(window: &WebviewWindow, target: String) -> bool {
    hand_off(window, move || os::open(&target)).await
}

/// Shows a file or a folder that `clipboard.rs` checked, selected in File Explorer. It is never run or opened.
pub async fn reveal(window: &WebviewWindow, path: String) -> bool {
    hand_off(window, move || os::reveal(&path)).await
}

/// Lets what opens come to the front, opens it off the main thread since an app can take seconds to start, and
/// gives focus back to where it was if nothing opened, or if what opened never came to the front, as an app already
/// running in the tray may not.
async fn hand_off(window: &WebviewWindow, open: impl FnOnce() -> bool + Send + 'static) -> bool {
    bar::let_go(window);
    let opened = tauri::async_runtime::spawn_blocking(open)
        .await
        .unwrap_or(false);
    if opened {
        let window = window.clone();
        // On a thread of its own, so the peek plays meanwhile. give_back only acts while the island is still in front.
        std::thread::spawn(move || {
            std::thread::sleep(SETTLE);
            if !bar::is_open(&window) {
                bar::give_back(&window);
            }
        });
    } else {
        bar::give_back(window);
    }
    opened
}

#[cfg(windows)]
mod os {
    use super::App;
    use crate::privacy::Icon;
    use windows::Win32::Foundation::SIZE;
    use windows::Win32::System::Com::{
        COINIT_APARTMENTTHREADED, COINIT_DISABLE_OLE1DDE, CoInitializeEx, CoTaskMemFree,
        CoUninitialize,
    };
    use windows::Win32::UI::Shell::{
        ASSOCF_IS_PROTOCOL, ASSOCSTR_FRIENDLYAPPNAME, AssocQueryStringW, BHID_EnumItems,
        FOLDERID_AppsFolder, IEnumShellItems, ILCreateFromPathW, ILFree, IShellItem,
        IShellItemImageFactory, KF_FLAG_DEFAULT, SHCreateItemFromParsingName, SHGetKnownFolderItem,
        SHOpenFolderAndSelectItems, SIGDN, SIGDN_DESKTOPABSOLUTEPARSING, SIGDN_NORMALDISPLAY,
        SIIGBF_ICONONLY,
    };
    use windows::core::{PCWSTR, PWSTR, w};

    /// Twice the 16 px slot, for screens at 200 %.
    const SIDE: i32 = 32;

    /// Runs `f` with COM set up on this thread, as the Shell's objects and ShellExecute need.
    fn with_com<T>(f: impl FnOnce() -> T) -> T {
        // SAFETY: balanced by CoUninitialize below on this same thread. A thread already set up in another mode
        // fails here and is left as it is.
        let init =
            unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE) }
                .is_ok();
        let out = f();
        if init {
            // SAFETY: matches the successful CoInitializeEx above.
            unsafe { CoUninitialize() };
        }
        out
    }

    fn name(item: &IShellItem, kind: SIGDN) -> Option<String> {
        // SAFETY: GetDisplayName hands over a string Sumi owns: it is copied, then freed once.
        unsafe {
            let raw = item.GetDisplayName(kind).ok()?;
            let text = raw.to_string().ok();
            CoTaskMemFree(Some(raw.0 as _));
            text
        }
    }

    /// Start's own list, the one its "All apps" shows, with the names it shows.
    pub fn list() -> Option<Vec<App>> {
        with_com(|| {
            // SAFETY: COM is set up on this thread, and every object stays on it.
            unsafe {
                let folder: IShellItem =
                    SHGetKnownFolderItem(&FOLDERID_AppsFolder, KF_FLAG_DEFAULT, None).ok()?;
                let items: IEnumShellItems = folder.BindToHandler(None, &BHID_EnumItems).ok()?;
                let mut list = Vec::new();
                loop {
                    let mut one = [None];
                    let mut fetched = 0;
                    // S_FALSE with nothing fetched marks the end.
                    if items.Next(&mut one, Some(&mut fetched)).is_err() || fetched == 0 {
                        break;
                    }
                    let Some(item) = one[0].take() else { break };
                    if let (Some(name), Some(id)) = (
                        name(&item, SIGDN_NORMALDISPLAY),
                        name(&item, SIGDN_DESKTOPABSOLUTEPARSING),
                    ) {
                        list.push(App { name, id });
                    }
                }
                Some(list)
            }
        })
    }

    /// Whether Windows knows the `claude:` link. The exe lookup fails for a Store app's link, its name doesn't.
    /// Asked inside COM: resolving a Store app's link goes through it.
    pub fn has_claude() -> bool {
        with_com(|| {
            let mut out = [0u16; 260];
            let mut len = out.len() as u32;
            // SAFETY: `out` holds `len` characters and outlives the call.
            unsafe {
                AssocQueryStringW(
                    ASSOCF_IS_PROTOCOL,
                    ASSOCSTR_FRIENDLYAPPNAME,
                    w!("claude"),
                    PCWSTR::null(),
                    Some(PWSTR(out.as_mut_ptr())),
                    &mut len,
                )
            }
            .is_ok()
        })
    }

    /// Opens an app or a link the way Start does. Windows shows no error box: the island says it couldn't.
    pub fn open(target: &str) -> bool {
        use windows_sys::Win32::UI::Shell::{
            SEE_MASK_FLAG_NO_UI, SEE_MASK_NOASYNC, SHELLEXECUTEINFOW, ShellExecuteExW,
        };
        use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
        use windows_sys::w;

        let file: Vec<u16> = target.encode_utf16().chain([0]).collect();
        with_com(|| {
            // SAFETY: the info is zeroed but for its size, its flags and a NUL-terminated file that outlives the call.
            unsafe {
                let mut info: SHELLEXECUTEINFOW = std::mem::zeroed();
                info.cbSize = size_of::<SHELLEXECUTEINFOW>() as u32;
                info.fMask = SEE_MASK_FLAG_NO_UI | SEE_MASK_NOASYNC;
                info.lpFile = file.as_ptr();
                // A folder is only ever opened: a disc's own default may be to run what its autorun.inf names.
                if target.ends_with('\\') {
                    info.lpVerb = w!("open");
                }
                info.nShow = SW_SHOWNORMAL;
                ShellExecuteExW(&mut info) != 0
            }
        })
    }

    /// Opens the folder that holds `path` in File Explorer, with it selected. Explorer runs nothing.
    pub fn reveal(path: &str) -> bool {
        let wide: Vec<u16> = path.encode_utf16().chain([0]).collect();
        with_com(|| {
            // SAFETY: COM is set up on this thread, `wide` is NUL-terminated and outlives the calls, and the item
            // list Windows allocates is freed once, after Explorer has read it.
            unsafe {
                let item = ILCreateFromPathW(PCWSTR(wide.as_ptr()));
                if item.is_null() {
                    return false;
                }
                let shown = SHOpenFolderAndSelectItems(item, None, 0).is_ok();
                ILFree(Some(item));
                shown
            }
        })
    }

    /// The app's icon as Start draws it, read as 32-bit pixels.
    pub fn icon(id: &str) -> Option<Icon> {
        image(&format!("shell:AppsFolder\\{id}"))
    }

    /// The file an app from Start's list runs: its own path, a path under a known folder, or the target Start keeps
    /// for an app that names itself, as Discord or Chrome do. A Store app has none.
    pub fn target(id: &str) -> Option<String> {
        use windows::Win32::Foundation::PROPERTYKEY;
        use windows::Win32::UI::Shell::{IShellItem2, SHGetKnownFolderPath};
        use windows::core::GUID;

        // PKEY_Link_TargetParsingPath, written here rather than turning on EnhancedStorage for one value.
        const TARGET: PROPERTYKEY = PROPERTYKEY {
            fmtid: GUID::from_u128(0xb9b4b3fc_2b51_4a42_b5d8_324146afcf25),
            pid: 2,
        };
        let taken = |raw: PWSTR| {
            // SAFETY: the Shell hands over a string Sumi owns: it is copied, then freed once.
            unsafe {
                let text = raw.to_string().ok();
                CoTaskMemFree(Some(raw.0 as _));
                text
            }
        };
        if crate::clipboard::path(id).is_some() {
            return Some(id.to_owned());
        }
        if let Some((guid, rest)) = super::under_known(id) {
            let guid = GUID::try_from(guid).ok()?;
            // SAFETY: `guid` outlives the call, and the folder's path is taken and freed once.
            let folder = unsafe { SHGetKnownFolderPath(&guid, KF_FLAG_DEFAULT, None) }
                .ok()
                .and_then(taken)?;
            return Some(format!("{folder}\\{rest}"));
        }
        let parsing: Vec<u16> = format!("shell:AppsFolder\\{id}")
            .encode_utf16()
            .chain([0])
            .collect();
        with_com(|| {
            // SAFETY: COM is set up on this thread, `parsing` is NUL-terminated and outlives the call, and the target
            // is taken and freed once.
            unsafe {
                let item: IShellItem2 =
                    SHCreateItemFromParsingName(PCWSTR(parsing.as_ptr()), None).ok()?;
                item.GetString(&TARGET).ok().and_then(taken)
            }
        })
    }

    /// File Explorer's name for one of your own folders, « Téléchargements » for Downloads, or for a drive of this
    /// PC with its label, « Système (C:) ». Any other folder gets none here.
    pub fn known(path: &str) -> Option<String> {
        use windows::Win32::UI::Shell::{
            FOLDERID_Desktop, FOLDERID_Documents, FOLDERID_Downloads, FOLDERID_Music,
            FOLDERID_Pictures, FOLDERID_Profile, FOLDERID_Videos, SHGetKnownFolderPath,
        };

        let path = path.trim_end_matches('\\');
        if let [drive, b':'] = path.as_bytes() {
            return Some(drive_name(char::from(*drive)));
        }
        for id in [
            &FOLDERID_Profile,
            &FOLDERID_Desktop,
            &FOLDERID_Documents,
            &FOLDERID_Downloads,
            &FOLDERID_Pictures,
            &FOLDERID_Music,
            &FOLDERID_Videos,
        ] {
            // SAFETY: `id` is a static GUID; the path Windows allocates is copied, then freed once.
            let found = unsafe {
                let Ok(raw) = SHGetKnownFolderPath(id, KF_FLAG_DEFAULT, None) else {
                    continue;
                };
                let text = raw.to_string().ok();
                CoTaskMemFree(Some(raw.0 as _));
                text
            };
            if found.is_some_and(|found| found.eq_ignore_ascii_case(path)) {
                return with_com(|| {
                    // SAFETY: COM is set up on this thread, and `id` is a static GUID.
                    let item: IShellItem =
                        unsafe { SHGetKnownFolderItem(id, KF_FLAG_DEFAULT, None) }.ok()?;
                    name(&item, SIGDN_NORMALDISPLAY)
                });
            }
        }
        None
    }

    /// A path that starts with one of your own folders written as Windows names it, « C:\Users\x\Téléchargements\a »,
    /// with that folder's path on the disk instead: `C:\Users\x\Downloads\a`. `None` when it starts with none.
    pub fn shown_as(path: &str) -> Option<String> {
        use windows::Win32::UI::Shell::{
            FOLDERID_Desktop, FOLDERID_Documents, FOLDERID_Downloads, FOLDERID_Music,
            FOLDERID_Pictures, FOLDERID_Videos, SHGetKnownFolderPath,
        };

        for id in [
            &FOLDERID_Desktop,
            &FOLDERID_Documents,
            &FOLDERID_Downloads,
            &FOLDERID_Pictures,
            &FOLDERID_Music,
            &FOLDERID_Videos,
        ] {
            // SAFETY: `id` is a static GUID; the path Windows allocates is copied, then freed once.
            let real = unsafe {
                let Ok(raw) = SHGetKnownFolderPath(id, KF_FLAG_DEFAULT, None) else {
                    continue;
                };
                let text = raw.to_string().ok();
                CoTaskMemFree(Some(raw.0 as _));
                text
            };
            let Some(real) = real else { continue };
            let Some(name) = known(&real) else { continue };
            let Some((parent, _)) = real.rsplit_once('\\') else {
                continue;
            };
            let shown = format!("{parent}\\{name}");
            if let Some(rest) = super::strip_folder(path, &shown) {
                return Some(format!("{real}{rest}"));
            }
        }
        None
    }

    /// A drive's name as File Explorer writes it: its label and letter for a fixed drive, the letter alone for the
    /// others, which aren't asked, so an empty card reader never waits.
    fn drive_name(drive: char) -> String {
        use windows_sys::Win32::Storage::FileSystem::{GetDriveTypeW, GetVolumeInformationW};

        // In windows-sys's WindowsProgramming, which Sumi doesn't turn on for one value.
        const DRIVE_FIXED: u32 = 3;
        let letter = drive.to_ascii_uppercase();
        let root: Vec<u16> = format!("{letter}:\\").encode_utf16().chain([0]).collect();
        let mut label = [0u16; 261];
        // SAFETY: `root` is NUL-terminated and `label` holds its length; the other outputs aren't asked for.
        let read = unsafe {
            GetDriveTypeW(root.as_ptr()) == DRIVE_FIXED
                && GetVolumeInformationW(
                    root.as_ptr(),
                    label.as_mut_ptr(),
                    label.len() as u32,
                    std::ptr::null_mut(),
                    std::ptr::null_mut(),
                    std::ptr::null_mut(),
                    std::ptr::null_mut(),
                    0,
                ) != 0
        };
        let end = label.iter().position(|&c| c == 0).unwrap_or(label.len());
        let label = String::from_utf16_lossy(&label[..end]);
        if read && !label.is_empty() {
            format!("{label} ({letter}:)")
        } else {
            format!("{letter}:")
        }
    }

    /// Whether Windows counts a file's type as one that can run code: a program, a script, a shortcut.
    pub fn dangerous(path: &str) -> bool {
        use windows_sys::Win32::UI::Shell::AssocIsDangerous;

        let ext = std::path::Path::new(path)
            .extension()
            .and_then(|ext| ext.to_str())
            .unwrap_or_default();
        let wide: Vec<u16> = format!(".{ext}").encode_utf16().chain([0]).collect();
        // SAFETY: `wide` is NUL-terminated and outlives the call.
        ext.is_empty() || unsafe { AssocIsDangerous(wide.as_ptr()) } != 0
    }

    /// The icon the Shell draws for an item it can parse, read as 32-bit pixels.
    pub fn image(parsing: &str) -> Option<Icon> {
        use windows_sys::Win32::Graphics::Gdi::DeleteObject;

        let path: Vec<u16> = parsing.encode_utf16().chain([0]).collect();
        with_com(|| {
            // SAFETY: COM is set up on this thread, `path` is NUL-terminated, and the bitmap is deleted once read.
            unsafe {
                let factory: IShellItemImageFactory =
                    SHCreateItemFromParsingName(PCWSTR(path.as_ptr()), None).ok()?;
                let bitmap = factory
                    .GetImage(SIZE { cx: SIDE, cy: SIDE }, SIIGBF_ICONONLY)
                    .ok()?;
                let icon = pixels(bitmap.0);
                DeleteObject(bitmap.0);
                icon
            }
        })
    }

    /// A square bitmap's pixels, top row first, as straight RGBA. One without any alpha is opaque.
    fn pixels(bitmap: *mut std::ffi::c_void) -> Option<Icon> {
        use base64::{Engine, engine::general_purpose::STANDARD};
        use windows_sys::Win32::Graphics::Gdi::{
            BI_RGB, BITMAPINFO, BITMAPINFOHEADER, CreateCompatibleDC, DIB_RGB_COLORS, DeleteDC,
            GetDIBits,
        };

        let mut bmi = BITMAPINFO::default();
        bmi.bmiHeader.biSize = u32::try_from(size_of::<BITMAPINFOHEADER>()).unwrap_or(0);
        // SAFETY: `bitmap` is a live bitmap, the DC is deleted before returning, and `pixels` holds the rows read.
        let (read, side, mut pixels) = unsafe {
            let dc = CreateCompatibleDC(std::ptr::null_mut());
            // A first call with no buffer fills in the bitmap's size.
            let sized = GetDIBits(
                dc,
                bitmap,
                0,
                0,
                std::ptr::null_mut(),
                &mut bmi,
                DIB_RGB_COLORS,
            );
            let width = bmi.bmiHeader.biWidth;
            if sized == 0 || width <= 0 || width > 256 || bmi.bmiHeader.biHeight.abs() != width {
                DeleteDC(dc);
                return None;
            }
            bmi.bmiHeader.biBitCount = 32;
            bmi.bmiHeader.biCompression = BI_RGB;
            bmi.bmiHeader.biHeight = -width;
            let side = width.unsigned_abs();
            let mut pixels = vec![0u8; (side * side * 4) as usize];
            let read = GetDIBits(
                dc,
                bitmap,
                0,
                side,
                pixels.as_mut_ptr().cast(),
                &mut bmi,
                DIB_RGB_COLORS,
            );
            DeleteDC(dc);
            (read, side, pixels)
        };
        if read != side as i32 {
            return None;
        }
        let opaque = pixels.chunks(4).all(|p| p[3] == 0);
        for pixel in pixels.chunks_mut(4) {
            pixel.swap(0, 2);
            if opaque {
                pixel[3] = 255;
            }
        }
        Some(Icon {
            side,
            rgba: STANDARD.encode(&pixels),
        })
    }
}

#[cfg(not(windows))]
mod os {
    use super::App;
    use crate::privacy::Icon;

    pub fn list() -> Option<Vec<App>> {
        None
    }

    pub fn has_claude() -> bool {
        false
    }

    pub fn open(_: &str) -> bool {
        false
    }

    pub fn reveal(_: &str) -> bool {
        false
    }

    pub fn icon(_: &str) -> Option<Icon> {
        None
    }

    pub fn known(_: &str) -> Option<String> {
        None
    }

    pub fn shown_as(_: &str) -> Option<String> {
        None
    }

    pub fn target(_: &str) -> Option<String> {
        None
    }

    pub fn dangerous(_: &str) -> bool {
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_like_encode_uri_component_but_stricter() {
        assert_eq!(encode("Quoi ?"), "Quoi%20%3F");
        assert_eq!(encode("a-b_c.d~e"), "a-b_c.d~e");
        assert_eq!(encode("é"), "%C3%A9");
        assert_eq!(encode("a&q=b#c/d"), "a%26q%3Db%23c%2Fd");
    }

    #[test]
    fn claude_opens_in_its_app_only_when_windows_knows_the_link() {
        assert_eq!(
            link(Target::Claude, "qui a écrit Candide", true),
            "claude://claude.ai/new?q=qui%20a%20%C3%A9crit%20Candide"
        );
        assert_eq!(
            link(Target::Claude, "hi", false),
            "https://claude.ai/new?q=hi"
        );
    }

    #[test]
    fn every_other_target_opens_its_website() {
        for (target, url) in [
            (Target::Chatgpt, "https://chatgpt.com/?q=hello"),
            (Target::Gemini, "https://gemini.google.com/app?q=hello"),
            (
                Target::Perplexity,
                "https://www.perplexity.ai/search?q=hello",
            ),
            (Target::Search, "https://www.google.com/search?q=hello"),
        ] {
            assert_eq!(link(target, "hello", true), url);
        }
    }

    #[test]
    fn a_long_question_is_cut_at_14000_characters() {
        let url = link(Target::Claude, &"a".repeat(20_000), true);
        assert_eq!(url.len(), "claude://claude.ai/new?q=".len() + 14_000);
    }

    #[test]
    fn a_long_link_fits_a_command_line_and_keeps_whole_characters() {
        let base = "https://www.google.com/search?q=";
        for (one, encoded) in [("é", "%C3%A9"), ("😀", "%F0%9F%98%80")] {
            let url = link(Target::Search, &one.repeat(14_001), false);
            assert!(url.len() <= 32_000);
            assert!(url.len() > 29_000);
            assert!(url.ends_with(encoded));
            assert_eq!((url.len() - base.len()) % encoded.len(), 0);
        }
    }

    #[test]
    fn the_target_comes_from_its_lowercase_name() {
        let parse = |name: &str| serde_json::from_str::<Target>(&format!("\"{name}\"")).ok();
        assert_eq!(parse("chatgpt"), Some(Target::Chatgpt));
        assert_eq!(parse("search"), Some(Target::Search));
        assert_eq!(parse("https://example.com"), None);
    }

    #[test]
    fn a_typed_path_reads_as_win_r_reads_it() {
        let var =
            |name: &str| (name == "APPDATA").then(|| r"C:\Users\x\AppData\Roaming".to_owned());
        let read = |line: &str| expand(line, Some(r"C:\Users\x"), var);
        assert_eq!(read("~").as_deref(), Some(r"C:\Users\x"));
        assert_eq!(
            read(r"~\Downloads").as_deref(),
            Some(r"C:\Users\x\Downloads")
        );
        assert_eq!(
            read("~/Downloads").as_deref(),
            Some(r"C:\Users\x/Downloads")
        );
        assert_eq!(
            read(r"%APPDATA%\Code").as_deref(),
            Some(r"C:\Users\x\AppData\Roaming\Code")
        );
        assert_eq!(
            read(r#""C:\Program Files""#).as_deref(),
            Some(r"C:\Program Files")
        );
        assert_eq!(read(r"C:\100%\a").as_deref(), Some(r"C:\100%\a"));
        // `~name` is someone else's folder on Unix, nothing here; an unknown variable is nothing too.
        assert_eq!(read("~bob").as_deref(), Some("~bob"));
        assert_eq!(read(r"%NOPE%\a"), None);
        assert_eq!(expand("~", None, var), None);
    }

    #[test]
    fn a_folder_reaches_the_shell_as_a_folder_never_as_the_program_beside_it() {
        assert_eq!(folder(r"C:\x\setup"), r"C:\x\setup\");
        assert_eq!(folder(r"C:\x\setup\"), r"C:\x\setup\");
        assert_eq!(folder(r"C:\"), r"C:\");
    }

    #[cfg(windows)]
    #[test]
    fn a_typed_file_opens_only_as_a_document_a_picture_music_a_video_or_an_archive() {
        for path in [r"C:\x\a.pdf", r"C:\x\A.JPG", r"C:\x\b.docx", r"C:\x\c.zip"] {
            assert!(opens(path), "{path}");
        }
        for path in [
            r"C:\x\calc.exe",
            r"C:\x\tool.py",
            r"C:\x\tool.pyw",
            r"C:\x\setup.application",
            r"C:\x\run.bat",
            r"C:\x\link.lnk",
            r"C:\x\page.html",
            r"C:\x\macro.docm",
            r"C:\x\noext",
        ] {
            assert!(!opens(path), "{path}");
        }
    }

    #[test]
    fn an_id_under_a_known_folder_splits_into_its_guid_and_path() {
        assert_eq!(
            under_known(r"{6D809377-6AF0-444B-8957-A3773F02200E}\VideoLAN\VLC\vlc.exe"),
            Some((
                "6D809377-6AF0-444B-8957-A3773F02200E",
                r"VideoLAN\VLC\vlc.exe"
            ))
        );
        assert_eq!(under_known("com.squirrel.Discord.Discord"), None);
        assert_eq!(
            under_known("Microsoft.WindowsCalculator_8wekyb3d8bbwe!App"),
            None
        );
        assert_eq!(
            under_known(r"{6D809377-6AF0-444B-8957-A3773F02200E}\"),
            None
        );
    }

    #[test]
    fn each_settings_page_has_one_name_and_one_settings_link() {
        let names: std::collections::HashSet<_> = PAGES.iter().map(|(name, _)| name).collect();
        assert_eq!(names.len(), PAGES.len());
        assert!(
            PAGES
                .iter()
                .all(|(_, link)| link.starts_with("ms-settings:"))
        );
        let page = include_str!("../../src/lib/intent.ts");
        for (name, _) in PAGES {
            assert!(
                page.contains(&format!("'{name}'")),
                "{name} has no words in intent.ts"
            );
        }
    }

    #[test]
    fn a_folder_typed_as_windows_names_it_leads_to_its_path() {
        let shown = r"C:\Users\x\Téléchargements";
        assert_eq!(
            strip_folder(r"C:\Users\x\téléchargements\a.pdf", shown),
            Some(r"\a.pdf")
        );
        assert_eq!(strip_folder(r"C:\Users\x\Téléchargements", shown), Some(""));
        assert_eq!(strip_folder(r"C:\Users\x\Téléchargements2", shown), None);
        assert_eq!(strip_folder(r"C:\Users", shown), None);
    }

    #[test]
    fn apps_stay() {
        assert!(is_app("Discord", "com.squirrel.Discord.Discord"));
        assert!(is_app(
            "Calculatrice",
            "Microsoft.WindowsCalculator_8wekyb3d8bbwe!App"
        ));
        assert!(is_app(
            "Display Driver Uninstaller",
            r"{7C5A40EF-A0FB-4BFC-874A-C0F2E0B9FA8E}\Display Driver Uninstaller\Display Driver Uninstaller.exe"
        ));
    }

    #[test]
    fn uninstallers_go() {
        assert!(!is_app(
            "Uninstall",
            r"C:\Users\x\AppData\Local\DBeaver\Uninstall.exe"
        ));
        assert!(!is_app(
            "Uninstall Node.js",
            "Microsoft.AutoGenerated.{FB2B63A0-57F0-C0DE-03DD-1ADF0AC5B075}"
        ));
        assert!(!is_app("Désinstaller Foo", r"C:\Foo\unins000.exe"));
    }

    #[test]
    fn sumi_leaves_itself_out() {
        assert!(!is_app("Sumi", "io.github.rateur.sumi"));
        let config = include_str!("../tauri.conf.json");
        assert!(config.contains(&format!("\"identifier\": \"{OWN_ID}\"")));
    }

    #[test]
    fn manuals_and_websites_go() {
        assert!(!is_app("Support", "http://forum.pj64-emu.com"));
        assert!(!is_app("Node.js website", "https://nodejs.org/"));
        assert!(!is_app(
            "Documentation",
            r"{6D809377-6AF0-444B-8957-A3773F02200E}\VideoLAN\VLC\Documentation.url"
        ));
        assert!(!is_app(
            "HWiNFO Manual",
            r"{6D809377-6AF0-444B-8957-A3773F02200E}\HWiNFO64\HWiNFO Manual.pdf"
        ));
        assert!(!is_app(
            "Python 3.13 Manuals (64-bit)",
            r"C:\Python313\Doc\html\index.html"
        ));
        assert!(!is_app(
            "Release Notes",
            r"{6D809377-6AF0-444B-8957-A3773F02200E}\VideoLAN\VLC\NEWS.txt"
        ));
    }
}
