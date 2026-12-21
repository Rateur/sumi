//! The command bar's file search (`f report`, `folder Projects`): Sumi's own index of the names in the user's own
//! folders, Desktop, Documents, Downloads, Pictures, Music and Videos, while the settings' « Search my files » is on.
//! It is held in memory only: never written to a file, never logged. A thread of its own builds it at a low priority,
//! then sleeps until Windows says a folder changed (`ReadDirectoryChangesW`) and lists that folder again. Nothing runs
//! at rest. Turned off, the thread ends and the index is dropped.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use tauri::{AppHandle, Manager};

use crate::apps::{self, Place};
use crate::clipboard;

/// Past this many names the index stops growing, so a folder of millions can't take the memory: about 50 MB, at
/// about 100 bytes a name.
const MOST: usize = 500_000;
/// How many matches the bar gets: the chip's and four a Tab away.
const SHOWN: usize = 5;

/// Folders whose insides nobody looks for by name: a package manager's, a repository's, the recycle bin.
const SKIPPED: &[&str] = &[
    "node_modules",
    "__pycache__",
    "bower_components",
    "$recycle.bin",
    "system volume information",
];

/// A file or a folder in a folder of the index.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct Entry {
    name: Box<str>,
    folder: bool,
}

/// Each folder indexed, with what it holds.
#[derive(Default)]
struct Index {
    folders: HashMap<PathBuf, Vec<Entry>>,
    count: usize,
}

/// The index and its thread's stop while the setting is on. Turned off, both go: a thread still walking fills an
/// index nobody reads, dropped as it ends.
#[derive(Default)]
pub struct Files(Mutex<Option<Running>>);

struct Running {
    stop: os::Stop,
    index: Arc<Mutex<Index>>,
}

/// Starts the index with the setting on, and stops it and drops it with the setting off. Called at launch and on each
/// change of the settings.
pub fn watch(app: &AppHandle, on: bool) {
    let Some(files) = app.try_state::<Files>() else {
        return;
    };
    let Ok(mut running) = files.0.lock() else {
        return;
    };
    if !on {
        if let Some(running) = running.take() {
            running.stop.raise();
        }
        return;
    }
    if running.is_none() {
        let Some(stop) = os::Stop::new() else {
            return;
        };
        let index = Arc::new(Mutex::new(Index::default()));
        *running = Some(Running {
            stop: stop.clone(),
            index: index.clone(),
        });
        std::thread::spawn(move || run(&stop, &index));
    }
}

/// Builds the index, then keeps it up as Windows reports changes, until the setting goes off.
fn run(stop: &os::Stop, index: &Mutex<Index>) {
    os::background();
    // Found here, off the island's thread, and kept only on this PC: a folder moved to a server (`\\server\…`) or on a
    // mapped drive is never read.
    let roots: Vec<PathBuf> = os::roots()
        .into_iter()
        .filter(|root| {
            root.to_str()
                .and_then(clipboard::path)
                .is_some_and(clipboard::on_this_pc)
        })
        .collect();
    // Listening starts before the walk, so a change made meanwhile isn't missed.
    let Some(mut changes) = os::Changes::new(&roots, stop) else {
        return;
    };
    let stopped = || stop.raised();
    for root in changes.roots() {
        let built = walk(&root, room(index, None), &stopped);
        if stopped() {
            return;
        }
        if let Ok(mut index) = index.lock() {
            index.merge(built);
        }
    }
    while let Some(heard) = changes.next() {
        match heard {
            // Walked again first, then swapped in at once, so a search meanwhile still finds what was there.
            os::Heard::Lost(root) => {
                let built = walk(&root, room(index, Some(&root)), &stopped);
                if stopped() {
                    return;
                }
                if let Ok(mut index) = index.lock() {
                    index.drop_tree(&root);
                    index.merge(built);
                }
            }
            os::Heard::Gone(root) => {
                if let Ok(mut index) = index.lock() {
                    index.drop_tree(&root);
                }
            }
            os::Heard::Changed(paths) => {
                let dirty: HashSet<PathBuf> = paths
                    .iter()
                    .filter_map(|path| path.parent().map(Path::to_path_buf))
                    .collect();
                for dir in dirty {
                    refresh(index, &dir, &stopped);
                }
            }
        }
    }
}

/// How many names may still come, the ones under `replaced` counting as gone.
fn room(index: &Mutex<Index>, replaced: Option<&Path>) -> usize {
    index.lock().map_or(0, |index| {
        let leaving = replaced.map_or(0, |dir| index.under(dir));
        MOST.saturating_sub(index.count.saturating_sub(leaving))
    })
}

/// Lists a folder the index holds again: what's gone goes, with what it held, and a new folder is walked. A change
/// in a folder the index left out, hidden or `SKIPPED`, is no folder it holds. The disk is read before the index is
/// locked, so a search never waits on it.
fn refresh(index: &Mutex<Index>, dir: &Path, stopped: &dyn Fn() -> bool) {
    let Some(held) = index
        .lock()
        .ok()
        .and_then(|index| index.folders.get(dir).cloned())
    else {
        return;
    };
    let now = list(dir);
    let Ok(mut locked) = index.lock() else {
        return;
    };
    let Some(now) = now else {
        locked.drop_tree(dir);
        return;
    };
    // The cap holds after the first walk too.
    if locked.count + now.len() > MOST + held.len() {
        return;
    }
    // Compared through sets, and every folder gone dropped in one pass: a folder of thousands stays quick.
    let (was, is): (HashSet<&Entry>, HashSet<&Entry>) =
        (held.iter().collect(), now.iter().collect());
    let gone: HashSet<PathBuf> = held
        .iter()
        .filter(|entry| entry.folder && !is.contains(entry))
        .map(|entry| dir.join(&*entry.name))
        .collect();
    let new: Vec<PathBuf> = now
        .iter()
        .filter(|entry| entry.folder && !was.contains(entry))
        .map(|entry| dir.join(&*entry.name))
        .collect();
    locked.drop_trees(&gone);
    locked.count = (locked.count + now.len()).saturating_sub(held.len());
    locked.folders.insert(dir.to_path_buf(), now);
    drop(locked);
    for folder in new {
        let built = walk(&folder, room(index, None), stopped);
        if let Ok(mut index) = index.lock() {
            index.merge(built);
        }
    }
}

impl Index {
    fn merge(&mut self, built: Index) {
        for (dir, entries) in built.folders {
            let before = self.folders.insert(dir, entries).map_or(0, |old| old.len());
            self.count = self.count.saturating_sub(before);
        }
        self.count += built.count;
    }

    /// How many names a folder and everything under it hold.
    fn under(&self, dir: &Path) -> usize {
        self.folders
            .iter()
            .filter(|(key, _)| key.starts_with(dir))
            .map(|(_, entries)| entries.len())
            .sum()
    }

    /// Drops folders and everything under them, in one pass over the index.
    fn drop_trees(&mut self, dirs: &HashSet<PathBuf>) {
        for dir in dirs {
            self.drop_tree(dir);
        }
    }

    /// Drops a folder and everything under it, followed through what each folder holds: the cost is the tree's, not
    /// the whole index's.
    fn drop_tree(&mut self, dir: &Path) {
        let mut todo = vec![dir.to_path_buf()];
        while let Some(folder) = todo.pop() {
            let Some(entries) = self.folders.remove(&folder) else {
                continue;
            };
            self.count = self.count.saturating_sub(entries.len());
            todo.extend(
                entries
                    .iter()
                    .filter(|entry| entry.folder)
                    .map(|entry| folder.join(&*entry.name)),
            );
        }
    }

    /// The best matches for `words`, files or folders, best first. Only the best five are kept as it goes, and only
    /// theirs become paths, so a one-letter search stays quick.
    fn find(&self, words: &[String], folders: bool) -> Vec<PathBuf> {
        type Hit<'a> = (u8, usize, &'a Path, &'a str);
        let mut best: Vec<Hit> = Vec::with_capacity(SHOWN + 1);
        let mut folded = String::new();
        for (dir, entries) in &self.folders {
            for entry in entries.iter().filter(|entry| entry.folder == folders) {
                fold_into(&entry.name, &mut folded);
                let Some(rank) = rank(&folded, words) else {
                    continue;
                };
                let hit: Hit = (rank, entry.name.len(), dir.as_path(), &entry.name);
                if best.len() == SHOWN && best.last().is_some_and(|worst| *worst <= hit) {
                    continue;
                }
                let at = best.partition_point(|kept| *kept <= hit);
                best.insert(at, hit);
                best.truncate(SHOWN);
            }
        }
        best.into_iter()
            .map(|(_, _, dir, name)| dir.join(name))
            .collect()
    }
}

/// Walks a folder and what it holds, up to `room` names, skipping what nobody looks for, until `stopped`.
fn walk(root: &Path, room: usize, stopped: &dyn Fn() -> bool) -> Index {
    let mut index = Index::default();
    let mut todo = vec![root.to_path_buf()];
    while let Some(dir) = todo.pop() {
        if stopped() {
            break;
        }
        let Some(entries) = list(&dir) else {
            continue;
        };
        if index.count + entries.len() > room {
            break;
        }
        todo.extend(
            entries
                .iter()
                .filter(|entry| entry.folder)
                .map(|entry| dir.join(&*entry.name)),
        );
        index.count += entries.len();
        index.folders.insert(dir, entries);
    }
    index
}

/// What a folder holds, without hidden or system items, links or what `SKIPPED` names. `None` if it can't be read.
fn list(dir: &Path) -> Option<Vec<Entry>> {
    let entries = std::fs::read_dir(dir).ok()?;
    Some(
        entries
            .filter_map(Result::ok)
            .filter_map(|entry| {
                let name = entry.file_name().into_string().ok()?;
                let meta = entry.metadata().ok()?;
                if !shown(&name, os::attributes(&meta)) {
                    return None;
                }
                Some(Entry {
                    name: name.into_boxed_str(),
                    folder: meta.is_dir(),
                })
            })
            .collect(),
    )
}

/// Whether a name is one to index: no hidden, system or linked item, no `.name` or Office's `~$name`, nothing
/// `SKIPPED` names.
fn shown(name: &str, attributes: u32) -> bool {
    // FILE_ATTRIBUTE_HIDDEN, FILE_ATTRIBUTE_SYSTEM and FILE_ATTRIBUTE_REPARSE_POINT.
    const HIDDEN: u32 = 0x2 | 0x4 | 0x400;
    attributes & HIDDEN == 0
        && !name.starts_with('.')
        && !name.starts_with("~$")
        && !SKIPPED.contains(&name.to_lowercase().as_str())
}

/// Lowercase, the accents of Latin letters taken off, `œ` and `æ` as two letters and `’` as `'`, as the bar folds a
/// line (`fold` in src/lib/intent.ts): « Cœur » is found by `coeur`, « Dvořák » by `dvorak`.
fn fold_into(text: &str, out: &mut String) {
    out.clear();
    for c in text.chars().flat_map(char::to_lowercase) {
        // A name written decomposed, as a Mac saves « é », carries its accent as a mark of its own.
        if ('\u{300}'..='\u{36f}').contains(&c) {
            continue;
        }
        match c {
            'œ' => out.push_str("oe"),
            'æ' => out.push_str("ae"),
            'ß' => out.push_str("ss"),
            _ => out.push(plain(c)),
        }
    }
}

/// A Latin letter without its accent.
fn plain(c: char) -> char {
    match c {
        'à' | 'á' | 'â' | 'ã' | 'ä' | 'å' | 'ā' | 'ă' | 'ą' => 'a',
        'ç' | 'ć' | 'č' => 'c',
        'ď' | 'đ' => 'd',
        'è' | 'é' | 'ê' | 'ë' | 'ē' | 'ė' | 'ę' | 'ě' => 'e',
        'ğ' => 'g',
        'ì' | 'í' | 'î' | 'ï' | 'ī' | 'į' | 'ı' => 'i',
        'ł' | 'ľ' => 'l',
        'ñ' | 'ń' | 'ň' => 'n',
        'ò' | 'ó' | 'ô' | 'õ' | 'ö' | 'ø' | 'ō' | 'ő' => 'o',
        'ř' => 'r',
        'ś' | 'š' | 'ş' | 'ș' => 's',
        'ť' | 'ţ' | 'ț' => 't',
        'ù' | 'ú' | 'û' | 'ü' | 'ū' | 'ů' | 'ű' | 'ų' => 'u',
        'ý' | 'ÿ' => 'y',
        'ź' | 'ż' | 'ž' => 'z',
        '’' | '‘' => '\'',
        other => other,
    }
}

/// The words of a query, folded.
fn words(query: &str) -> Vec<String> {
    let mut folded = String::new();
    fold_into(query, &mut folded);
    folded.split_whitespace().map(str::to_owned).collect()
}

/// How well a folded name matches every word, lower first: the name itself, then a name that starts with the first
/// word, then one where each word starts a part of the name, then one that holds them anywhere. `None` if a word is
/// missing.
fn rank(name: &str, words: &[String]) -> Option<u8> {
    if words.is_empty() || !words.iter().all(|word| name.contains(word.as_str())) {
        return None;
    }
    let stem = name.rsplit_once('.').map_or(name, |(stem, _)| stem);
    if stem == words.join(" ") {
        return Some(0);
    }
    if name.starts_with(words[0].as_str()) {
        return Some(1);
    }
    let starts = |word: &String| {
        name.match_indices(word.as_str()).any(|(at, _)| {
            at == 0
                || !name[..at]
                    .chars()
                    .next_back()
                    .is_some_and(char::is_alphanumeric)
        })
    };
    Some(if words.iter().all(starts) { 2 } else { 3 })
}

/// The files, or the folders, whose names hold every word typed after `f`, `file`, `fichier`, `folder` or `dossier`:
/// at most five, best first, each as the bar shows a path. Nothing while the setting is off.
#[tauri::command]
pub async fn files_find(app: AppHandle, line: String, query: String, folders: bool) -> Vec<Place> {
    let Some(index) = app.try_state::<Files>().and_then(|files| {
        let running = files.0.lock().ok()?;
        running.as_ref().map(|running| running.index.clone())
    }) else {
        return Vec::new();
    };
    tauri::async_runtime::spawn_blocking(move || {
        let words = words(&query);
        let paths = index
            .lock()
            .map(|index| index.find(&words, folders))
            .unwrap_or_default();
        paths
            .into_iter()
            .filter_map(|path| apps::place(&line, &path))
            .collect()
    })
    .await
    .unwrap_or_default()
}

#[cfg(windows)]
mod os {
    use std::os::windows::fs::MetadataExt;
    use std::path::PathBuf;
    use std::sync::Arc;

    use windows::Win32::System::Com::CoTaskMemFree;
    use windows::Win32::UI::Shell::{
        FOLDERID_Desktop, FOLDERID_Documents, FOLDERID_Downloads, FOLDERID_Music,
        FOLDERID_Pictures, FOLDERID_Videos, KF_FLAG_DEFAULT, SHGetKnownFolderPath,
    };
    use windows_sys::Win32::Foundation::{
        CloseHandle, HANDLE, INVALID_HANDLE_VALUE, WAIT_OBJECT_0,
    };
    use windows_sys::Win32::Storage::FileSystem::{
        CreateFileW, FILE_FLAG_BACKUP_SEMANTICS, FILE_FLAG_OVERLAPPED, FILE_LIST_DIRECTORY,
        FILE_NOTIFY_CHANGE_DIR_NAME, FILE_NOTIFY_CHANGE_FILE_NAME, FILE_SHARE_DELETE,
        FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING, ReadDirectoryChangesW,
    };
    use windows_sys::Win32::System::IO::{CancelIoEx, GetOverlappedResult, OVERLAPPED};
    use windows_sys::Win32::System::Threading::{
        CreateEventW, GetCurrentThread, INFINITE, ResetEvent, SetEvent, SetThreadPriority,
        THREAD_MODE_BACKGROUND_BEGIN, WaitForMultipleObjects, WaitForSingleObject,
    };

    pub fn attributes(meta: &std::fs::Metadata) -> u32 {
        meta.file_attributes()
    }

    /// The user's own folders, where Windows keeps them for this account.
    pub fn roots() -> Vec<PathBuf> {
        let mut roots: Vec<PathBuf> = Vec::new();
        for id in [
            &FOLDERID_Desktop,
            &FOLDERID_Documents,
            &FOLDERID_Downloads,
            &FOLDERID_Pictures,
            &FOLDERID_Music,
            &FOLDERID_Videos,
        ] {
            // SAFETY: `id` is a static GUID; the path Windows allocates is copied, then freed once.
            let path = unsafe {
                let Ok(raw) = SHGetKnownFolderPath(id, KF_FLAG_DEFAULT, None) else {
                    continue;
                };
                let text = raw.to_string().ok();
                CoTaskMemFree(Some(raw.0 as _));
                text
            };
            if let Some(path) = path.map(PathBuf::from) {
                // One folder inside another, as Documents moved under OneDrive with Desktop, is walked once, from
                // the outer one.
                if roots.iter().any(|root| path.starts_with(root)) {
                    continue;
                }
                roots.retain(|root| !root.starts_with(&path));
                roots.push(path);
            }
        }
        roots
    }

    /// Windows' background mode for this thread: low priority for the processor and the disk.
    pub fn background() {
        // SAFETY: a plain call on the current thread's pseudo-handle.
        unsafe { SetThreadPriority(GetCurrentThread(), THREAD_MODE_BACKGROUND_BEGIN) };
    }

    /// An event that ends the thread, raised when the setting goes off.
    #[derive(Clone)]
    pub struct Stop(Arc<Event>);

    struct Event(HANDLE);

    // SAFETY: an event handle may be waited on and set from any thread.
    unsafe impl Send for Event {}
    // SAFETY: as above; SetEvent and waits are safe to call concurrently.
    unsafe impl Sync for Event {}

    impl Drop for Event {
        fn drop(&mut self) {
            // SAFETY: the handle is ours and closed once, when the last clone goes.
            unsafe { CloseHandle(self.0) };
        }
    }

    impl Stop {
        pub fn new() -> Option<Self> {
            // SAFETY: a manual-reset event, not set, with no name or attributes.
            let event = unsafe { CreateEventW(std::ptr::null(), 1, 0, std::ptr::null()) };
            (!event.is_null()).then(|| Stop(Arc::new(Event(event))))
        }

        pub fn raise(&self) {
            // SAFETY: the event lives as long as this clone.
            unsafe { SetEvent(self.0.0) };
        }

        /// Whether the setting went off, asked without waiting.
        pub fn raised(&self) -> bool {
            // SAFETY: the event lives as long as this clone; a zero timeout only reads its state.
            unsafe { WaitForSingleObject(self.0.0, 0) == WAIT_OBJECT_0 }
        }
    }

    /// What a wait brought.
    pub enum Heard {
        /// Files or folders created, deleted or renamed, by their full paths.
        Changed(Vec<PathBuf>),
        /// More changed than Windows could tell: this folder must be walked again.
        Lost(PathBuf),
        /// This folder can't be followed any more, as when it was deleted: what it held goes.
        Gone(PathBuf),
    }

    struct Watched {
        root: PathBuf,
        handle: HANDLE,
        event: HANDLE,
        overlapped: Box<OVERLAPPED>,
        buffer: Box<[u32; 16 * 1024]>,
        /// Whether a read is in flight, which must end before the buffer and the OVERLAPPED go.
        pending: bool,
    }

    /// One read of changes pending on each root, and the stop.
    pub struct Changes {
        watched: Vec<Watched>,
        stop: Stop,
    }

    impl Changes {
        pub fn new(roots: &[PathBuf], stop: &Stop) -> Option<Self> {
            let mut watched = Vec::new();
            for root in roots {
                let wide: Vec<u16> = root.as_os_str().encode_wide_nul();
                // SAFETY: `wide` is NUL-terminated and outlives the call; the handle is closed in Drop.
                let handle = unsafe {
                    CreateFileW(
                        wide.as_ptr(),
                        FILE_LIST_DIRECTORY,
                        FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE,
                        std::ptr::null(),
                        OPEN_EXISTING,
                        FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OVERLAPPED,
                        std::ptr::null_mut(),
                    )
                };
                if handle == INVALID_HANDLE_VALUE {
                    continue;
                }
                // SAFETY: a manual-reset event, not set; closed in Drop.
                let event = unsafe { CreateEventW(std::ptr::null(), 1, 0, std::ptr::null()) };
                if event.is_null() {
                    // SAFETY: the handle just opened is closed once.
                    unsafe { CloseHandle(handle) };
                    continue;
                }
                // SAFETY: OVERLAPPED is plain data; zeroed is its documented start.
                let mut overlapped: Box<OVERLAPPED> = Box::new(unsafe { std::mem::zeroed() });
                overlapped.hEvent = event;
                let mut one = Watched {
                    root: root.clone(),
                    handle,
                    event,
                    overlapped,
                    buffer: Box::new([0; 16 * 1024]),
                    pending: false,
                };
                if one.ask() {
                    watched.push(one);
                }
            }
            (!watched.is_empty()).then(|| Changes {
                watched,
                stop: stop.clone(),
            })
        }

        /// The folders followed: the ones Windows agreed to report on.
        pub fn roots(&self) -> Vec<PathBuf> {
            self.watched.iter().map(|one| one.root.clone()).collect()
        }

        /// Sleeps until a root changes or the stop is raised: `None` then.
        pub fn next(&mut self) -> Option<Heard> {
            let mut events = vec![self.stop.0.0];
            events.extend(self.watched.iter().map(|one| one.event));
            // SAFETY: every handle in `events` stays open for the wait; at most 7, under MAXIMUM_WAIT_OBJECTS.
            let woke = unsafe {
                WaitForMultipleObjects(events.len() as u32, events.as_ptr(), 0, INFINITE)
            };
            let at = woke.checked_sub(WAIT_OBJECT_0)? as usize;
            if at == 0 || at > self.watched.len() {
                return None;
            }
            let one = &mut self.watched[at - 1];
            let mut bytes = 0;
            // SAFETY: the read on this handle was started with this OVERLAPPED, which stays boxed in place. Its event
            // is set, so it has ended.
            let done =
                unsafe { GetOverlappedResult(one.handle, &*one.overlapped, &mut bytes, 0) } != 0;
            one.pending = false;
            // SAFETY: the event is ours and open.
            unsafe { ResetEvent(one.event) };
            let heard = if done && bytes > 0 {
                let all: Vec<u8> = one
                    .buffer
                    .iter()
                    .flat_map(|word| word.to_le_bytes())
                    .collect();
                Heard::Changed(super::changed(
                    &one.root,
                    &all[..(bytes as usize).min(all.len())],
                ))
            } else {
                Heard::Lost(one.root.clone())
            };
            // A folder Windows won't report on any more, as one deleted, goes alone: the others are still followed.
            if !one.ask() {
                let gone = self.watched.remove(at - 1);
                return Some(Heard::Gone(gone.root.clone()));
            }
            Some(heard)
        }
    }

    impl Watched {
        /// Starts the next read of the changes under this root, every name and folder in it.
        fn ask(&mut self) -> bool {
            // SAFETY: the buffer and the OVERLAPPED are boxed, so they stay in place until the read ends or is
            // cancelled in Drop; the buffer's size is passed in bytes and it is DWORD-aligned, as Windows asks.
            self.pending = unsafe {
                ReadDirectoryChangesW(
                    self.handle,
                    self.buffer.as_mut_ptr().cast(),
                    (self.buffer.len() * 4) as u32,
                    1,
                    FILE_NOTIFY_CHANGE_FILE_NAME | FILE_NOTIFY_CHANGE_DIR_NAME,
                    std::ptr::null_mut(),
                    &mut *self.overlapped,
                    None,
                ) != 0
            };
            self.pending
        }
    }

    impl Drop for Watched {
        fn drop(&mut self) {
            let mut bytes = 0;
            // SAFETY: a read in flight is cancelled and waited for before its buffer and OVERLAPPED go; one that
            // never started is never waited for, as nothing would end it. Then the handles are closed once.
            unsafe {
                if self.pending {
                    CancelIoEx(self.handle, &*self.overlapped);
                    GetOverlappedResult(self.handle, &*self.overlapped, &mut bytes, 1);
                }
                CloseHandle(self.handle);
                CloseHandle(self.event);
            }
        }
    }

    trait Wide {
        fn encode_wide_nul(&self) -> Vec<u16>;
    }

    impl Wide for std::ffi::OsStr {
        fn encode_wide_nul(&self) -> Vec<u16> {
            use std::os::windows::ffi::OsStrExt;
            self.encode_wide().chain([0]).collect()
        }
    }
}

#[cfg(not(windows))]
mod os {
    use std::path::PathBuf;

    pub fn attributes(_: &std::fs::Metadata) -> u32 {
        0
    }

    pub fn roots() -> Vec<PathBuf> {
        Vec::new()
    }

    pub fn background() {}

    #[derive(Clone)]
    pub struct Stop;

    impl Stop {
        pub fn new() -> Option<Self> {
            None
        }

        pub fn raise(&self) {}

        pub fn raised(&self) -> bool {
            true
        }
    }

    pub enum Heard {
        Changed(Vec<PathBuf>),
        Lost(PathBuf),
        Gone(PathBuf),
    }

    pub struct Changes;

    impl Changes {
        pub fn new(_: &[PathBuf], _: &Stop) -> Option<Self> {
            None
        }

        pub fn roots(&self) -> Vec<PathBuf> {
            Vec::new()
        }

        pub fn next(&mut self) -> Option<Heard> {
            None
        }
    }
}

/// The full paths a buffer of `FILE_NOTIFY_INFORMATION` names, under `root`. Read from the bytes, field by field.
fn changed(root: &Path, bytes: &[u8]) -> Vec<PathBuf> {
    let word = |at: usize| -> Option<u32> {
        Some(u32::from_le_bytes(bytes.get(at..at + 4)?.try_into().ok()?))
    };
    let mut paths = Vec::new();
    let mut at = 0;
    while let (Some(next), Some(length)) = (word(at), word(at + 8)) {
        let start = at + 12;
        let Some(name) = bytes.get(start..start + length as usize) else {
            break;
        };
        let units: Vec<u16> = name
            .as_chunks::<2>()
            .0
            .iter()
            .map(|pair| u16::from_le_bytes(*pair))
            .collect();
        paths.push(root.join(String::from_utf16_lossy(&units)));
        if next == 0 {
            break;
        }
        at += next as usize;
    }
    paths
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folded(text: &str) -> String {
        let mut out = String::new();
        fold_into(text, &mut out);
        out
    }

    #[test]
    fn names_fold_as_the_bar_folds_a_line() {
        assert_eq!(folded("Rapport Été.PDF"), "rapport ete.pdf");
        assert_eq!(folded("e\u{301}te\u{301}.pdf"), "ete.pdf");
        assert_eq!(folded("Cœur d’Œuvres.png"), "coeur d'oeuvres.png");
        assert_eq!(folded("Dvořák Šťastný.mp3"), "dvorak stastny.mp3");
        assert_eq!(words("  Ça  va "), vec!["ca", "va"]);
    }

    #[test]
    fn the_name_itself_comes_first_then_its_start_then_its_words() {
        let w = |q: &str| words(q);
        assert_eq!(rank("rapport.pdf", &w("rapport")), Some(0));
        assert_eq!(rank("rapport 2026.pdf", &w("rapport")), Some(1));
        assert_eq!(rank("mon rapport.pdf", &w("rapport")), Some(2));
        assert_eq!(rank("monrapport.pdf", &w("rapport")), Some(3));
        assert_eq!(rank("budget 2026 v2.xlsx", &w("2026 budget")), Some(2));
        assert_eq!(rank("budget.xlsx", &w("budget 2026")), None);
        assert_eq!(rank("anything", &[]), None);
    }

    #[test]
    fn hidden_system_and_tool_folders_stay_out() {
        assert!(shown("Rapport.pdf", 0x20));
        assert!(!shown("desktop.ini", 0x2 | 0x4));
        assert!(!shown("OneDrive link", 0x400));
        assert!(!shown(".git", 0x10));
        assert!(!shown("~$rapport.docx", 0x20));
        assert!(!shown("node_modules", 0x10));
        assert!(!shown("$RECYCLE.BIN", 0x10));
    }

    #[test]
    fn a_change_buffer_names_full_paths() {
        let mut bytes = Vec::new();
        for (i, name) in ["a.txt", r"sub\b.pdf"].iter().enumerate() {
            let units: Vec<u8> = name.encode_utf16().flat_map(u16::to_le_bytes).collect();
            let size = (12 + units.len()).next_multiple_of(4);
            let next = if i == 0 { size as u32 } else { 0 };
            bytes.extend(next.to_le_bytes());
            bytes.extend(1u32.to_le_bytes());
            bytes.extend((units.len() as u32).to_le_bytes());
            bytes.extend(&units);
            bytes.resize(bytes.len().next_multiple_of(4), 0);
        }
        let root = Path::new(r"C:\Users\x\Documents");
        assert_eq!(
            changed(root, &bytes),
            vec![root.join("a.txt"), root.join(r"sub\b.pdf")]
        );
        assert!(changed(root, &[1, 2, 3]).is_empty());
    }

    #[test]
    fn a_folder_listed_again_keeps_the_index_in_step_with_the_disk() {
        let root = std::env::temp_dir().join(format!("sumi-files-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("old")).ok();
        std::fs::write(root.join("old").join("budget.xlsx"), b"").ok();
        std::fs::write(root.join("notes.txt"), b"").ok();
        let index = Mutex::new(walk(&root, MOST, &|| false));
        let find = |q: &str| {
            index
                .lock()
                .map(|i| i.find(&words(q), false))
                .unwrap_or_default()
        };
        assert_eq!(find("budget"), vec![root.join("old").join("budget.xlsx")]);

        // A folder goes with what it held; a new one is walked; a new file comes in.
        std::fs::remove_dir_all(root.join("old")).ok();
        std::fs::create_dir_all(root.join("new")).ok();
        std::fs::write(root.join("new").join("rapport.pdf"), b"").ok();
        std::fs::write(root.join("todo.md"), b"").ok();
        refresh(&index, &root, &|| false);
        assert_eq!(find("budget"), Vec::<PathBuf>::new());
        assert_eq!(find("rapport"), vec![root.join("new").join("rapport.pdf")]);
        assert_eq!(find("todo"), vec![root.join("todo.md")]);
        assert_eq!(index.lock().map(|i| i.count).unwrap_or(0), 4);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[cfg(windows)]
    #[test]
    fn a_followed_folder_deleted_goes_alone_and_nothing_hangs() {
        let base = std::env::temp_dir().join(format!("sumi-watch-{}", std::process::id()));
        let (kept, deleted) = (base.join("kept"), base.join("deleted"));
        std::fs::create_dir_all(&kept).ok();
        std::fs::create_dir_all(&deleted).ok();
        let Some(stop) = os::Stop::new() else {
            return;
        };
        let (tx, rx) = std::sync::mpsc::channel();
        let roots = vec![kept.clone(), deleted.clone()];
        let thread_stop = stop.clone();
        std::thread::spawn(move || {
            let Some(mut changes) = os::Changes::new(&roots, &thread_stop) else {
                return;
            };
            let _ = tx.send(changes.roots().len());
            while let Some(heard) = changes.next() {
                if let os::Heard::Gone(root) = heard {
                    let _ = tx.send(usize::from(root.ends_with("deleted")) * 100);
                }
            }
            // Dropping the follower of a folder that went must not wait forever.
            drop(changes);
            let _ = tx.send(7);
        });
        let wait = std::time::Duration::from_secs(10);
        assert_eq!(rx.recv_timeout(wait).ok(), Some(2));
        std::fs::remove_dir_all(&deleted).ok();
        assert_eq!(rx.recv_timeout(wait).ok(), Some(100));
        stop.raise();
        assert_eq!(rx.recv_timeout(wait).ok(), Some(7));
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn the_best_five_come_best_first_then_shortest_then_by_folder() {
        let mut index = Index::default();
        for (n, dir) in ["C:\\b", "C:\\a", "C:\\c"].iter().enumerate() {
            let entries = (0..4)
                .map(|i| Entry {
                    name: format!("rapport{}{}.pdf", "x".repeat(i), n).into(),
                    folder: false,
                })
                .collect();
            index.folders.insert(PathBuf::from(dir), entries);
        }
        let found = index.find(&words("rapport"), false);
        assert_eq!(found.len(), SHOWN);
        assert_eq!(
            found,
            vec![
                PathBuf::from(r"C:\a\rapport1.pdf"),
                PathBuf::from(r"C:\b\rapport0.pdf"),
                PathBuf::from(r"C:\c\rapport2.pdf"),
                PathBuf::from(r"C:\a\rapportx1.pdf"),
                PathBuf::from(r"C:\b\rapportx0.pdf"),
            ]
        );
    }

    #[test]
    fn the_index_finds_best_first_and_forgets_a_folder_with_what_it_held() {
        let mut index = Index::default();
        let dir = PathBuf::from(r"C:\Users\x\Documents");
        let sub = dir.join("Projets");
        index.folders.insert(
            dir.clone(),
            vec![
                Entry {
                    name: "mon rapport.pdf".into(),
                    folder: false,
                },
                Entry {
                    name: "rapport.pdf".into(),
                    folder: false,
                },
                Entry {
                    name: "Projets".into(),
                    folder: true,
                },
            ],
        );
        index.folders.insert(
            sub.clone(),
            vec![Entry {
                name: "rapport 2026.pdf".into(),
                folder: false,
            }],
        );
        index.count = 4;
        assert_eq!(
            index.find(&words("rapport"), false),
            vec![
                dir.join("rapport.pdf"),
                sub.join("rapport 2026.pdf"),
                dir.join("mon rapport.pdf")
            ]
        );
        assert_eq!(index.find(&words("proj"), true), vec![sub.clone()]);
        assert_eq!(index.under(&dir), 4);
        index.drop_tree(&sub);
        assert_eq!(index.count, 3);
        assert_eq!(index.find(&words("2026"), false), Vec::<PathBuf>::new());
    }
}
