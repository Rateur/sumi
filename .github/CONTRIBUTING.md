# Contributing

<!-- The French version is site/src/content/docs/fr/docs/contribute.mdx: update both. -->

Thanks for helping. Sumi has one maintainer, so here is what gets merged.

## Before you start

- Typos, broken links and small bug fixes can go straight to a pull request.
- Anything bigger needs an issue first, and a yes on it. When an issue is open for a pull request, it gets the `help wanted` label. A large pull request without one will be closed.
- Until 1.0, Sumi builds what's on the [roadmap](https://github.com/Rateur/sumi#roadmap). Ideas outside it are welcome in an issue, and decided case by case.
- How the island looks and moves is set in the [design page](https://github.com/Rateur/sumi/blob/dev/docs/design.md). A change to a size, a colour, a spring or a timing needs my OK in an issue first.
- To take an issue, say so in a comment and I'll assign it to you. One person per issue.
- One change per pull request, with no reformatting or renames on the side.

## Branches

`main` is what users get. It only changes when `dev` is merged for a release.

`dev` is where work lands. Open your pull request against `dev`, from a branch named after what it does: `feat/media-module`, `fix/click-through-win10`, `docs/shortcuts`, `refactor/rust-cleanups`, `chore/release-0.5.0`.

Pull requests into `dev` are squash-merged, so the PR title becomes the commit message. Write it as a [Conventional Commit](https://www.conventionalcommits.org): `feat: show album art in the island`, `fix: keep focus on the game when a timer ends`.

## Setup

You need Windows 10 or 11 with Node.js 24, Rust and the Microsoft C++ Build Tools. From a terminal:

```bash
winget install OpenJS.NodeJS.LTS --version 24.22.1
winget install Rustlang.Rustup
winget install Microsoft.VisualStudio.BuildTools --override "--passive --wait --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"
```

The exact Rust and Node versions are pinned in `rust-toolchain.toml` and `.node-version`; Rust installs the right one on the first build. Windows 10 may also need [WebView2](https://developer.microsoft.com/microsoft-edge/webview2/).

Then, in the repository:

```bash
npm install
npm run tauri dev
```

The island appears at the top of your primary screen. Quit it from the tray icon. Changes to the frontend reload instantly; changes to Rust restart the app.

## How the code is laid out

Where a file goes: the page's components in `src/components/`, its logic without the DOM in `src/lib/`, each file with its test beside it, and the Rust in `src-tauri/src/`. A module that has both sides keeps one name: `src/lib/weather.ts` and `src-tauri/src/weather.rs`. A Rust module that grows gets a folder beside it, as `power.rs` and `power/` do. The README in another language goes in `docs/readme/`, and the docs for contributors in `docs/`.

- `src-tauri/src/lib.rs` starts the app, one copy at a time: the tray icon, the list of commands the page can call, and each module's watcher.
- `src-tauri/src/main.rs` is the entry point: it just calls `lib.rs`'s `run()`.
- `src-tauri/src/tray.rs` draws the tray icon at the taskbar's size with the corner the page asks for (the microphone or camera dot, or the music), sets its tooltip and its menu's words, tucks the island on a left click, and offers the settings window first, the clipboard history's pause and clear while there is one, and the weather's forget while its yes is kept. A right-click on the island opens the same menu at the cursor.
- `src-tauri/src/island.rs` keeps the window at the top of the screen the settings pick, the main one by default, and moves it to another while hidden. It lets clicks through everywhere but the island, closes the panel, tells the page when a window is dragged on its screen and of a click elsewhere while the island waits to tuck itself, and keeps the island out of screen captures while the settings, the clipboard history's list or the capture ask.
- `src-tauri/src/fullscreen.rs` hides the island while a game, a video or a slideshow fills its screen, hears a window start and end a move or a resize, and the screen turn off and on, so the cursor's poll rests while the island is hidden or the screen off.
- `src-tauri/src/media.rs` reads the players Windows' media controls can see, and plays, pauses, skips and seeks.
- `src-tauri/src/volume.rs` reads and sets Windows' volume and its mute for the open music panel, on a thread that runs only while the panel is open.
- `src-tauri/src/privacy.rs` finds the apps using the microphone or the camera, and mutes the microphone.
- `src-tauri/src/power.rs` reads the laptop's battery and the level Bluetooth devices report, and tells the page when you plug in, when the battery runs low, at the level the settings pick, and when a device with a battery connects, runs low or leaves.
- `src-tauri/src/power/jbl.rs` asks a JBL speaker for the level Windows doesn't have: one short Bluetooth LE connection, one request, its reply's battery.
- `src-tauri/src/fastpair.rs` reads earbuds' levels from Google's Fast Pair stream, `src-tauri/src/xbox.rs` Xbox controllers' on the Xbox Wireless Adapter from Windows' game input, `src-tauri/src/pads.rs` the Switch Pro Controller's and PlayStation controllers' from their HID reports, and Razer mice's on their receiver with `src-tauri/src/razer.rs`, which holds the receivers and their question. Each hands `power.rs` the levels Windows doesn't read.
- `src-tauri/src/thermal.rs` reads the temperatures of the graphics cards Windows has awake, through D3DKMT, and of the NVMe drives, as the page asks. While the overheating warning is on, it reads them once a minute on a thread of its own, the one thing Sumi runs at rest by choice, and tells the page when a part runs hot.
- `src-tauri/src/usage.rs` samples the PC's usage, as Task Manager shows it: the processor and the memory through two plain calls, the busiest graphics engine, drive and network link through Windows' performance counters, by their English names. Once when a line in the command bar asks for it, and once a second on a thread that runs only while the gauges panel is open.
- `src-tauri/src/apps.rs` reads Start's apps, opens the one picked in the command bar, opens a question in an assistant or the search engine, finds and opens a website or a path typed in the bar, never running a program, shows an app's file in its folder, opens a page of Windows' Settings from a fixed table, opens Open-Meteo's site from the weather peek's credit, and opens what the clipboard history checked: a link, a `mailto:`, or a file shown in File Explorer.
- `src-tauri/src/bar.rs` registers the command bar's shortcut, the clipboard history's and the capture's, as the settings pick them or else the first free one of each's defaults, and gives focus to the bar and back.
- `src-tauri/src/clipboard.rs` keeps the clipboard history once the user allows it in the bar: a message-only window listens to the clipboard and skips what is marked private, and the history is sealed with DPAPI in the app's local data folder, with a seal and a safe write that `weather.rs` uses too. It pastes an item into the window the bar came from, or a colour in another format or a link without its trackers, and puts what the capture copies on top. It finds the items that name a file or a folder, reads an item again before Tab opens it, and keeps the island out of screen captures while the list shows.
- `src-tauri/src/capture.rs` runs the capture from its shortcut until its windows are gone: one BitBlt freezes every monitor into RAM, a window per monitor shows that frame, and a layered window draws the loupe. It copies a colour, or a box's QR code or its text through Windows' OCR, and frees the frame as the capture ends.
- `src-tauri/src/timers.rs` plays the timers' chime, unless the settings turn it off. The timers themselves live in the page's memory only.
- `src-tauri/src/welcome.rs` keeps the welcome's flag, a file holding the version that said hello, which says when the welcome is due and when a release's news are.
- `src-tauri/src/weather.rs` keeps the weather's yes and the city last found, sealed with DPAPI in the app's local data folder, until the tray's forget deletes them.
- `src-tauri/src/updates.rs` asks GitHub for a newer Sumi through Tauri's updater, at launch, and as the settings open a day or more after the last ask, and installs it on a click: the installer is checked against the public key in `tauri.conf.json` before it runs quietly and starts Sumi again.
- `src-tauri/src/habits.rs` keeps what the command bar learns from use while the settings allow it, sealed with DPAPI in the app's local data folder, and deletes it when the setting goes off.
- `src-tauri/src/files.rs` keeps the names in the user's own folders in memory while the settings' file search is on, for the command bar's `f report`: a thread walks them at a low priority, then sleeps until Windows says a folder changed (`ReadDirectoryChangesW`) and lists that folder again. Nothing is written or logged; turned off, the thread ends and the names are dropped.
- `src-tauri/src/settings.rs` keeps the settings in a plain JSON file in the app's data folder, falling back to the defaults when it is damaged. It opens the settings window from the tray's menu, the command bar, `Ctrl+,` and the welcome's news, on a page when asked, applies each change and tells the island.
- `src-tauri/src/startup.rs` starts Sumi with Windows: a value in the user's `Run` key, named after the app's identifier, which Task Manager can turn off. `src-tauri/windows/hooks.nsh` adds to Tauri's installer: uninstalling deletes that value.
- `src-tauri/src/store.rs` knows whether the Microsoft Store installed this Sumi. If so, Windows starts it through the package's startup task instead of the `Run` key, and `updates.rs` asks GitHub nothing: the Store updates it. `src-tauri/store/` holds the package: its manifest, its icons, and `pack.ps1`, which builds the `.msix`.
- `src-tauri/capabilities/default.json` holds the island's permissions, and `settings.json` the settings window's: its own title bar moves it, minimizes it and closes it.
- `src/components/Island.svelte` draws the island, and asks Open-Meteo for the weather after the bar's yes: the page's only network request. Rust's other one is the updates' (`updates.rs`). `src/components/Batteries.svelte` draws the batteries panel's rings and moves them, and `src/components/Ring.svelte` one ring and the devices' and parts' glyphs, which the battery peeks use too. `src/components/Gauges.svelte` draws the gauges panel: a column of rows for the usage and one for the temperatures, side by side, each row a reading with its ring. `src/components/CommandBar.svelte` draws the command bar's content: the field you type in, and the chip that says what Enter does, its mark for each choice, the small springs it moves on, Tab's turn through the alternatives, and the weather's consent line. The bar's shape stays in `Island.svelte`. `src/components/ClipboardHistory.svelte` draws the clipboard history's list under the bar and moves it, and `src/components/Actions.svelte` the list of what the bar does, opened by `?` or Win+Alt+A. `src/components/Mark.svelte` draws a choice's mark, on the chip and in that list. The capture's pill and its ink bead are in `Island.svelte`. `src/components/PrivacyCard.svelte` draws the microphone and camera card and calls the `privacy_mute`, `privacy_settings` and `privacy_show` commands. Only `Island.svelte`, `PrivacyCard.svelte` and `Settings.svelte` talk to Rust; `src/main.ts` and `src/components/App.svelte` just mount the island. `src/app.css` holds the page's base: the font, the white ink, and the transparent window the island is drawn on.
- `src/components/Settings.svelte` draws the settings window, which `settings.html` and `src/settings.ts` mount: the pages' pill, the island opened onto what each page changes, and the settings. It calls the `settings_*` commands; in a browser, it keeps the choices in the page, which is how the site's home page shows it live (`npm run showcase`). `src/assets/logo.svg` is Sumi's logo, the site's favicon, which its title bar and About page show.
- `src/lib/*.ts` is the logic without the DOM: who gets the island, sizes, springs, music, privacy, timers (`timers.ts`), the welcome and its line after an update (`welcome.ts`), the tuck and what tucks itself (`tuck.ts`), what the tray icon shows and says (`tray.ts`), the battery's words (`power.ts`), the temperatures' words and the gauges panel's rows and size (`thermal.ts`), the usage's words and rows (`usage.ts`), the weather's links, glyphs and words (`weather.ts`), the clipboard history's words, list, types and actions (`clipboard.ts`), the capture's words and results (`capture.ts`), what the command bar's line and keys mean (`intent.ts`), its sums and unit conversions (`calc.ts`), what it learns from use and offers on an empty line (`habits.ts`), what it lists for `?` and Win+Alt+A (`actions.ts`), the clock's words (`clock.ts`), the artwork's dominant colour (`color.ts`), the springs and beats every move runs on (`motion.ts`), the island's motion as CSS for the site (`curves.ts`), the docs search's rows and keys (`docsearch.ts`), the settings the island reads too (`settings.ts`), the settings window's words, the shortcut a key press records, and how the Screen setting names the screens and draws their map (`settings.window.ts`), and the settings window's ink, whose edges are springs that lead and trail (`ink.ts`), which only that window loads. Each file has its Vitest tests beside it (`*.test.ts`).
- `src/lib/demo.ts` plays every state from the keyboard, in a browser without Rust, and runs the site's live examples (`npm run showcase`).
- `site/` is the website, in Astro and Starlight. Its English contributing page imports this file. `site/src/components/Mark.astro` draws the logo, whose drop falls under the cursor, and keeps the header's island from the home page to the docs, `site/src/assets/paper.svg` is the home page's sheet of washi, `site/src/scripts/fluid.ts` moves its ink water, `site/src/pages/licences.txt.ts` serves `THIRD_PARTY_NOTICES.md`, `site/src/scripts/bloom.ts` spreads ink in the Download buttons from where they are pressed, `site/src/components/docs/Search.astro` opens the header's island into the command bar to search the docs, with the rows and keys of `src/lib/docsearch.ts`, and `site/src/content/i18n/` holds the words the site changes in Starlight's, such as the Copy button's "Copied".
- `scripts/notices.mjs` writes the licences of the crates linked into Sumi at the end of `THIRD_PARTY_NOTICES.md` (`npm run notices`). The rest of that file is written by hand: add what you port or copy.
- `docs/` holds what contributors and the maintainer read besides this guide, listed in `docs/README.md`: the design page, how a release ships, how contributions are handled, the name and logo, and the README in other languages (`docs/readme/`).

The page calls Rust with `invoke()` and listens to its events with `listen()`. Each Rust type has a TypeScript twin: change both together. TypeScript types without a file are written inline in `src/components/Island.svelte`.

| Name | Direction | Rust | TypeScript |
|---|---|---|---|
| `set_island_rects` | page → Rust | `rects: Vec<Rect>` (`island.rs`) | `{ x, y, width, height, radius }[]` |
| `set_island_expanded` | page → Rust | `expanded: bool` | `boolean` |
| `island_presence` | page → Rust | returns `Presence` (`fullscreen.rs`), as last decided | `Presence` (`src/lib/activities.ts`) |
| `set_tray` | page → Rust | `tray: Tray` (`tray.rs`): the icon's corner, its tooltip and its menu's words | `Tray` (`src/lib/tray.ts`) |
| `tray_menu` | page → Rust | nothing: a right-click on the island opens the tray icon's menu at the cursor (`tray.rs`) | nothing |
| `set_island_waiting` | page → Rust | `waiting: bool`, while the island waits to tuck itself | `boolean` |
| `media_control` | page → Rust | `id: String`, `action: Action` (`media.rs`) | `'play'`, `'pause'`, `'next'` or `'previous'` |
| `media_seek` | page → Rust | `id: String`, `ms: i64` | `number` |
| `media_players` | page → Rust | returns `Snapshot` (`media.rs`) | `{ players: Player[]; artwork: Record<string, string> }` |
| `volume` | page → Rust | `open: bool`, `level: Option<f32>`, `muted: Option<bool>` (`volume.rs`): listens while the music panel is open, sets the level, from 0 to 1, and mutes or unmutes | `boolean`, `number` or nothing, `boolean` or nothing |
| `privacy_state` | page → Rust | returns `Privacy` (`privacy.rs`) | `Privacy` (`src/lib/privacy.ts`) |
| `privacy_mute` | page → Rust | `muted: bool` | `boolean` |
| `privacy_settings` | page → Rust | `camera: bool` | `boolean` |
| `privacy_show` | page → Rust | `name: String`, returns `bool` | `boolean` |
| `apps_list` | page → Rust | returns `Vec<App>` (`apps.rs`) | `{ name: string; id: string }[]` |
| `has_claude` | page → Rust | returns `bool` | `boolean` |
| `app_icon` | page → Rust | `id: String`, returns `Option<Icon>` (`privacy.rs`) | `{ side, rgba }` or `null` |
| `app_launch` | page → Rust | `id: String`, returns `bool` | `boolean` |
| `assistant_open` | page → Rust | `target: Target` (`apps.rs`), `query: String`, returns `bool` | `Target` (`src/lib/intent.ts`), `string` |
| `open_meteo` | page → Rust | returns `bool` (`apps.rs`): opens https://open-meteo.com | `boolean` |
| `place_find` | page → Rust | `line: String`, returns `Option<Place>` (`apps.rs`): the file or the folder a typed path names on this PC, never on a network drive | `string`; `Place` (`src/lib/intent.ts`) or `null` |
| `place_open` | page → Rust | `path: String`, `reveal: bool`, returns `bool`: opens a folder in File Explorer, or a document, a picture, music, a video or an archive in its app, and shows any other file selected, as anything for Ctrl+Enter | `string`, `boolean`; `boolean` |
| `site_open` | page → Rust | `url: String`, returns `bool`: opens an http or https link in the browser | `string`; `boolean` |
| `app_reveal` | page → Rust | `id: String`, returns `bool`: shows the file an app from Start's list runs, selected in File Explorer | `string`; `boolean` |
| `settings_page` | page → Rust | `page: String`, returns `bool`: opens a page of Windows' Settings by its name in a fixed table (`PAGES` in `apps.rs`) | `string`; `boolean` |
| `bar_shortcut` | page → Rust | returns `Option<String>` (`bar.rs`) | `string` or `null` |
| `bar_focus` | page → Rust | `open: bool` | `boolean` |
| `clipboard_history` | page → Rust | returns `Option<Vec<String>>` (`clipboard.rs`): the items, newest first, or nothing before the yes | `string[]` or `null` |
| `clipboard_allow` | page → Rust | returns `Result<Vec<String>, String>`: keeps the yes, then gives the items | `string[]`, or an error |
| `clipboard_paste` | page → Rust | `text: String`, `plain: bool`, `form: Option<String>`: a colour in another format or the link without its trackers, pasted in its place; returns `Landed` (`clipboard.rs`) | `Landed` (`src/lib/clipboard.ts`) |
| `clipboard_paths` | page → Rust | returns `Vec<String>`: the items that name a file or a folder on this PC | `string[]` |
| `clipboard_open` | page → Rust | `text: String`, returns `bool`: opens the item's link, writes to its address, or shows its file in File Explorer | `boolean` |
| `clipboard_hide` | page → Rust | `hidden: bool`: keeps the island out of screen captures while the list shows | `boolean` |
| `capture_start` | page → Rust | `reduced: bool`, returns `Captured` (`capture.rs`) once the capture has a result | `Captured` (`src/lib/capture.ts`) |
| `capture_key` | page → Rust | `key: Key` (`capture.rs`), `down: bool`: Esc, an arrow or Shift, which the island hears while the capture runs | `CaptureKey` (`src/lib/capture.ts`), `boolean` |
| `timer_chime` | page → Rust | nothing | nothing |
| `battery` | page → Rust | returns `Battery` (`power.rs`) | `Battery` (`src/lib/power.ts`) |
| `battery_ask` | page → Rust | nothing: the batteries panel opened, so a JBL speaker is asked for its level, which comes on `power://battery` | nothing |
| `temperatures` | page → Rust | returns `Vec<Part>` (`thermal.rs`): the graphics cards awake and the NVMe drives, read once as the bar or the gauges panel opens | `Part[]` (`src/lib/thermal.ts`) |
| `usage_sample` | page → Rust | returns `Load` (`usage.rs`): one sample over half a second, once a line asks for it | `Load` (`src/lib/usage.ts`) |
| `usage` | page → Rust | `open: bool` (`usage.rs`): samples once a second while the gauges panel is open, and stops as it closes | `boolean` |
| `welcome_pending` | page → Rust | returns `bool` (`welcome.rs`) | `boolean` |
| `news_pending` | page → Rust | returns `bool`: the welcome last played in another release, so it says what's new (`welcome.rs`) | `boolean` |
| `welcome_done` | page → Rust | returns `Result<(), String>` | nothing, or an error |
| `weather_kept` | page → Rust | returns `Kept` (`weather.rs`): the yes and the city kept from an earlier start, or no yes and no city | `Kept` (`src/lib/weather.ts`) |
| `weather_allow` | page → Rust | `city: Option<City>`, returns `Result<(), String>`: keeps the yes, with the city found so far | `City` (`src/lib/weather.ts`) or `null`; nothing, or an error |
| `weather_city` | page → Rust | `city: City`, returns `Result<(), String>`: keeps a new city, only while the yes is kept | `City`; nothing, or an error |
| `habits_kept` | page → Rust | returns `Vec<Habit>` (`habits.rs`): the habits kept from an earlier start, or none while the setting is off | `Habit[]` (`src/lib/habits.ts`) |
| `habits_keep` | page → Rust | `habits: Vec<Habit>`, returns `Result<(), String>`: keeps the habits after an Enter, only while the setting is on | `Habit[]`; nothing, or an error |
| `files_find` | page → Rust | `line: String`, `query: String`, `folders: bool`, returns `Vec<Place>` (`files.rs`): at most five files, or folders, whose names hold every word, best first; none while the setting is off | `string`, `string`, `boolean`; `Place[]` (`src/lib/intent.ts`) |
| `updates_check` | page → Rust | returns `Result<Option<String>, String>` (`updates.rs`): asks GitHub now, and gives the newer version, none when Sumi is up to date, or why GitHub couldn't say; `"store"` when the Microsoft Store updates this Sumi | the version, `null`, or an error |
| `updates_found` | page → Rust | returns `Option<String>`: the newer version found earlier | the version or `null` |
| `updates_install` | page → Rust | returns `Result<(), String>`: downloads, checks and installs the newer version, then quits; the installer starts Sumi again | nothing, or an error |
| `settings_view` | page → Rust | returns `View` (`settings.rs`): the settings, the shortcut each one got, whether Sumi starts with Windows, the clipboard history's and the weather's state, the newer version GitHub gave, the version, the screens and the one picked | `View` (`src/lib/settings.ts`) |
| `settings_set` | page → Rust | `settings: Settings`, returns `View`: keeps them, applies them and tells the island; a shortcut Windows refuses keeps the one it had | `Settings` (`src/lib/settings.ts`), `View` |
| `settings_startup` | page → Rust | `on: bool`, returns `View`: writes or deletes the `Run` value (`startup.rs`) | `boolean`, `View` |
| `settings_act` | page → Rust | `act: Act`, returns `View`: the clipboard history's pause or clear, the weather's forget, or Sumi's code or a new bug report on GitHub | `'pause'`, `'clear'`, `'forget'`, `'code'` or `'bug'`; `View` |
| `settings_record` | page → Rust | `recording: bool`: lets go of Sumi's shortcuts while the window records one, then takes them again | `boolean` |
| `settings_open` | page → Rust | `page: Option<String>`: the command bar, `Ctrl+,` or the welcome's news opens the settings window, on that page when given, `files` being the Command bar page with the file search's switch in sight | a page's name, or nothing |
| `island://presence` | Rust → page | `Presence` (`fullscreen.rs`) | `Presence` (`src/lib/activities.ts`) |
| `island://pointer` | Rust → page | `Option<u32>`: the hover time in ms, `None` when the cursor leaves | `number` or `null` |
| `island://dismiss` | Rust → page | `bool`: whether Esc closed it, rather than a click elsewhere or another app | `boolean` |
| `island://tuck` | Rust → page | nothing: a left click on the tray icon or its menu's tuck item, which tucks or brings back | nothing |
| `island://moving` | Rust → page | `bool`: `true` once a window is dragged, `false` when the move ends | `boolean` |
| `island://elsewhere` | Rust → page | nothing: a click outside the island while it waits to tuck itself | nothing |
| `island://screens` | Rust → page | nothing: a screen was plugged in, unplugged or changed, so the settings window lists them again | nothing |
| `bar://toggle` | Rust → page | nothing | nothing |
| `clipboard://toggle` | Rust → page | nothing: the clipboard history's shortcut | nothing |
| `capture://toggle` | Rust → page | nothing: the capture's shortcut | nothing |
| `actions://toggle` | Rust → page | nothing: the shortcut of the list of every action | nothing |
| `capture://pixel` | Rust → page | `String`: the HEX under the loupe, when it changes | `string` |
| `capture://box` | Rust → page | nothing: the press became a box | nothing |
| `media://players` | Rust → page | `Vec<Player>` (`media.rs`) | `Player[]` (`src/lib/music.ts`) |
| `media://artwork` | Rust → page | `json!({ id, url })`, with `url: Option<String>` | `{ id, url }`, with `url` a `data:` URL or `null` |
| `volume://level` | Rust → page | `Option<Level>` (`volume.rs`): Windows' volume from 0 to 1 and its mute, as the panel opens and when they change, `None` when it can't be read | `Level` (`src/lib/music.ts`) or `null` |
| `privacy://state` | Rust → page | `Privacy` (`privacy.rs`) | `Privacy` (`src/lib/privacy.ts`) |
| `power://plugged` | Rust → page | `u8`: the level, as the PC is plugged in | `number` |
| `power://low` | Rust → page | `Low` (`power.rs`), once per discharge | `Low` (`src/lib/power.ts`) |
| `power://device` | Rust → page | `Device` (`power.rs`), as it connects, its level `None` when Windows gives none, but a mouse or a keyboard only when low | `Device` (`src/lib/power.ts`) |
| `power://device-low` | Rust → page | `Device`, once per discharge | `Device` |
| `power://device-gone` | Rust → page | `Device`, as a headset, a speaker or a controller disconnects, but not around sleep | `Device` |
| `power://battery` | Rust → page | `Battery` (`power.rs`), when what the batteries panel shows changed | `Battery` (`src/lib/power.ts`) |
| `thermal://hot` | Rust → page | `Part` (`thermal.rs`), once a part is at or past its line two reads in a row, and again only after it cooled 5 °C under it | `Part` (`src/lib/thermal.ts`) |
| `usage://tick` | Rust → page | `Load` (`usage.rs`), once a second while the gauges panel is open | `Load` (`src/lib/usage.ts`) |
| `updates://found` | Rust → page | `String`: a newer version GitHub gave | `string` |
| `updates://progress` | Rust → page | `u8`: how much of the download came, in percent | `number` |
| `weather://forget` | Rust → page | nothing: the tray's forget deleted the yes and the city, so the bar asks for the yes again | nothing |
| `settings://changed` | Rust → page | `Settings` (`settings.rs`), after each change in the settings window | `Settings` (`src/lib/settings.ts`) |
| `settings://page` | Rust → page | the page to show, when the settings window is opened on one while already open (`settings.rs`) | `string` |

## Before you push

Run what CI runs:

```bash
npm run lint && npm run check && npm test
npm run build
cd src-tauri && cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test
```

TypeScript and Svelte have no formatter: match the surrounding style (single quotes, no semicolons, 2 spaces) and don't run Prettier.

To try your change as users will get it, build the installer with `npm run tauri build`.

On your first pull request, CI starts once I approve it. Leave **Allow edits by maintainers** on, so I can bring your branch up to date.

## What I look at in review

- It does one thing, with tests for the logic.
- It fails quietly. If a Windows API call fails, the module hides and the app keeps running. No `unwrap()` on Windows calls.
- It costs nothing at rest: no timer or animation running when nothing changes. The one exception is the overheating warning's read once a minute (`thermal.rs`), as no event says a part runs hot; turned off, it stops.
- It keeps your PC private. Nothing the island shows is written to a log. Only the clipboard history and the weather's yes and city, after the user's yes, and what the command bar learns, until the user turns it off, go to a file, sealed with DPAPI for their Windows account (`clipboard.rs`, `weather.rs`, `habits.rs`). The settings file holds the user's choices and nothing else (`settings.rs`). The capture's frame stays in RAM and is freed as it ends (`capture.rs`). Nothing leaves the PC unless the user turns that feature on, except the check for updates, which they can turn off. No telemetry, analytics or crash reports.
- It adds no dependency, network request or Tauri permission (`src-tauri/capabilities/`) unless the issue agreed on it. Every package is code that each user runs.
- The UI works with reduced motion and keeps AA contrast.
- It reads like the code around it, so the next person, or an AI, can pick it up. Rust: `snake_case` for functions and modules, `CamelCase` for types, `UPPER_CASE` for constants. TypeScript: `camelCase`, `PascalCase` for types, `UPPER_CASE` for shared constants. Svelte components: `PascalCase.svelte`. Comments are short and say why, not what.
- It leaves no debt behind: no dead code and no `TODO`. A known limit gets a `// shortcut: <the limit>, <when to upgrade>` comment.
- A new file, command or event gets its line in [How the code is laid out](#how-the-code-is-laid-out), and a new Rust file opens with a `//!` comment that says what it does.
- Rust: `unsafe` stays small. A block that relies on something the compiler can't check (a raw pointer it reads, `from_raw`, a transmute, a callback's `lparam`) says why it's sound in a `// SAFETY:` comment. A plain Windows call needs none. `windows` is for COM, WinRT and a Win32 call that takes or returns a `windows` type in that code (`HANDLE`, `PCWSTR`, `PWSTR`); `windows-sys` for every other Win32 call, even in the same file.
- A change users can see updates its page in the site's docs, and the README when what users can do changes, in English and French. If you don't write French, say so and I'll add it.
- Its words are plain and short: code comments, commit messages, the PR description, and the docs and README in both languages.

## AI tools

Use them if they help. You answer for every line: you ran it on Windows, you understand it and you can explain it in review. Pull requests and issues that look generated and untested are closed without review. Coding agents get their rules from [AGENTS.md](https://github.com/Rateur/sumi/blob/dev/AGENTS.md).

## Translations

Sumi's README and site are in English and French. Please don't open a pull request for another language yet: I can't review text I can't read, and every release would need it updated. Open a discussion if you'd like one.

## Licence

By sending a pull request, you agree that your work is released under the MIT licence, like the rest of Sumi, and that you have the right to share it. Don't paste code from other projects unless their licence allows it.

New to pull requests? [First Contributions](https://github.com/firstcontributions/first-contributions) walks you through your first one.
