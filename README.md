<div align="center">
  <img src=".github/assets/logo.svg" width="112" height="112" alt="">
  <h1>Sumi</h1>
  <p>A free, open-source island for the top of your Windows screen.</p>
  <p>
    <a href="https://github.com/Rateur/sumi/releases/latest"><img alt="Latest release" src="https://img.shields.io/github/v/release/Rateur/sumi?style=flat-square&color=0B0B0F"></a>
    <a href="https://github.com/Rateur/sumi/actions/workflows/ci.yml"><img alt="CI" src="https://img.shields.io/github/actions/workflow/status/Rateur/sumi/ci.yml?branch=dev&style=flat-square&label=CI"></a>
    <img alt="Windows 10 and 11" src="https://img.shields.io/badge/Windows-10%20%7C%2011-0078D4?style=flat-square">
    <a href="LICENSE"><img alt="MIT license" src="https://img.shields.io/github/license/Rateur/sumi?style=flat-square&color=8B5CF6"></a>
  </p>
  <p><b>English</b> · <a href="docs/readme/README.fr.md">Français</a></p>
</div>

![Sumi at the top of the screen: the time, the date under the cursor, a song and its player with the volume, the paused song in the bubble and a click that plays it, the microphone's disc and its card, the command bar starting a timer, the island swiped up into a line and brought back, the batteries panel and then the temperatures and usage panel from the command bar, the clipboard history with a color turned to RGB with Tab and pasted, 12*7 typed in the command bar and its answer copied, 84 in big type, the settings from the command bar, github.com and then Bluetooth's Settings page opened from it, Win+Alt+A listing every action, then a new version offered on the island and installed with a click](.github/assets/demo.gif)

Sumi puts a small black pill at the top of your screen. It shows the time, then changes when something happens: a song starts, an app turns on your microphone, a timer runs out. Click it for controls.

> [!NOTE]
> Version 1.0.0 shows the time, adds the date when you rest the cursor on it, opens into a panel when you click it, hides while a game or video is fullscreen, shows your music with its controls and the volume, puts a dot beside the island while an app uses your microphone or camera, opens a command bar for a timer, a calculation, a unit conversion, an app, a website, a folder or a file, a page of Windows' Settings, the weather or a question, which learns your habits, finds your files by name and lists every action with `Win+Alt+A`, tucks into a line at the top when you swipe it away or leave it at rest, shows the batteries of your PC and your devices, even ones Windows doesn't show, gives your PC's usage and temperatures, with a warning when a part runs too hot, opens your clipboard history in the command bar, and copies a color, text or a QR code from the screen. In its settings, drawn in Sumi's ink, you pick the screen it sits on, the language, the shortcuts and what tucks itself away, keep it out of screen sharing, and see what's new after each update. It updates itself: the island says when a new version is out, and a click installs it.

## Download

[**Get Sumi from the Microsoft Store**](https://apps.microsoft.com/detail/9P4NNPQ8RQT4), where it is called Sumi Island (Windows 10 and 11, 64-bit). Microsoft signs it, so Windows gives no warning, and the Store updates it.

Or [download Sumi-setup.exe](https://github.com/Rateur/sumi/releases/latest/download/Sumi-setup.exe), or pick a version on the [releases page](https://github.com/Rateur/sumi/releases).

`Sumi-setup.exe` isn't signed yet. Your browser may hold it as rarely downloaded: keep it from its downloads list. Windows then warns about an unknown publisher: click **More info**, then **Run anyway**. See the [code signing policy](https://sumi-island.com/docs/code-signing/).

Sumi starts with Windows. Right-click the island or its tray icon to open its [settings](https://sumi-island.com/docs/settings/) or quit it.

## Roadmap

Each step ships as its own version. 1.1 is under way. Steps further out don't have a number yet. Version 1.0 came before every box was checked: what's left comes after it.

- [x] The island at the top of the screen, with the time (0.1.0)
- [x] Spring animations: rest the cursor on the island and it widens, click it and it opens (0.2.0)
- [x] Hides itself while a game or video is fullscreen (0.3.0)
- [x] Music from any app Windows can control (Spotify, browsers, VLC…): artwork, previous, play/pause, next, progress; the time moves to a bubble beside it (0.4.0)
- [x] An orange or green dot when an app uses your microphone or camera, with the app and a mute under the cursor (0.5.0)
- [x] A command bar (`Win+Alt+S`): a timer, an app, a question for Claude, ChatGPT, Gemini, Perplexity or a search engine; timers on the island, from `25m` (0.6.0)
- [x] Tuck the island into a thin line at the top with a swipe, or by itself at rest; a live tray icon with the microphone, camera and music that tucks it or brings it back (0.7.0)
- [x] The weather from the command bar, through [Open-Meteo](https://open-meteo.com); the batteries of the PC and its Bluetooth devices, including ones Windows doesn't show, with a peek as you plug in, run low or connect one (0.8.0)
- [x] Your clipboard history in the command bar (`Win+Alt+V`), each item pasted where you were, with its action on Tab; a capture (`Win+Alt+C`) that copies a color, text or a QR code from the screen (0.9.0)
- [x] Settings (language, shortcuts, start with Windows, what tucks itself away, the timer's chime, the battery warning) (0.10.0)
- [x] Your PC's usage, live, and its temperatures, from the command bar (`cpu`, `temp`), with a warning when a part runs too hot; the battery of Razer mice on their USB receiver (0.11.0)
- [x] Choose the screen the island sits on, and keep it out of screen sharing (0.12.0)
- [x] Settings in Sumi's ink: a pill of pages, and the island shows what each page changes; what's new after each update (0.13.0)
- [x] Calculations and unit conversions in the command bar: `12*7`, `5 km in mi`; `large` shows any answer in big type (0.13.0)
- [x] The command bar learns from your choices, with no AI: what you pick comes first, and the empty bar offers what you use at this hour; `Win+Alt+A`, or `?` in the bar, lists every action it understands; Sumi updates itself from the island (0.14.0)
- [x] Websites, folders and files from the command bar: `github.com`, `~\Downloads`; Windows' Settings pages by name: `bluetooth`, `sound settings`; Ctrl+Enter shows where an app or a file lives; files and folders by name, from an index Sumi keeps in memory: `f report` (0.15.0)
- [x] The [Microsoft Store](https://apps.microsoft.com/detail/9P4NNPQ8RQT4), with no warning from Windows (1.0.0)
- [ ] Windows from the command bar: `volume 30`, `mute`, `brightness 60`, Bluetooth, Wi-Fi, dark mode; the volume shows on the island (1.1)
- [ ] Hide the island while an app you pick is in front: a contributor is building it, and it comes in the version under way when it's ready ([#133](https://github.com/Rateur/sumi/issues/133))
- [ ] Lock, sleep, restart or shut down from the command bar, and Windows' own tools by name: `emoji`, `dictation`, `screenshot`
- [ ] Images in the clipboard history: paste them anywhere, copy their text or save them ([#146](https://github.com/Rateur/sumi/issues/146))
- [ ] An open app comes back instead of opening twice, and the command bar opens on the text you selected
- [ ] Your own keywords: `yt lofi` searches YouTube, `proj` opens a folder; choose the default assistant
- [ ] Reminders at a time: `tomorrow 9am dentist`
- [ ] In an Open or Save dialog, name a folder in the command bar to go there
- [ ] A shelf: drop files on the island, drag them out or share them later
- [ ] More batteries: keyboards and mice on a Logitech receiver, and JBL speakers on the newer protocol, such as the Go 5 and the Xtreme 5

## How it's built

<p>
  <img alt="Rust" src="https://img.shields.io/badge/Rust-000000?style=flat-square&logo=rust&logoColor=white">
  <img alt="Tauri 2" src="https://img.shields.io/badge/Tauri_2-24C8DB?style=flat-square&logo=tauri&logoColor=white">
  <img alt="Svelte 5" src="https://img.shields.io/badge/Svelte_5-FF3E00?style=flat-square&logo=svelte&logoColor=white">
  <img alt="TypeScript" src="https://img.shields.io/badge/TypeScript-3178C6?style=flat-square&logo=typescript&logoColor=white">
  <img alt="Vite" src="https://img.shields.io/badge/Vite-646CFF?style=flat-square&logo=vite&logoColor=white">
</p>

Sumi is a [Tauri 2](https://v2.tauri.app) app. A Rust core talks to Windows: it places the window, lets clicks through, reads media, microphone/camera state, batteries and the clipboard, and freezes the screen for a capture. A [Svelte 5](https://svelte.dev) and TypeScript interface draws the island inside WebView2, the browser engine already built into Windows, so Sumi doesn't ship a browser of its own and the installer stays small.

## Privacy

Sumi collects nothing: no account, no telemetry. It goes online for two things. Updates, on from the start: when it starts, or when you open its settings, it asks GitHub for its latest version, and GitHub sees your IP address. Turn off **Check every day** in its settings to stop it. And the weather, only after you allow it in the command bar: each time you ask, [Open-Meteo](https://open-meteo.com) gets the city you typed and your IP address, which it keeps in its logs for up to 90 days ([terms](https://open-meteo.com/en/terms)). Your yes and the city you last asked for stay on this PC, encrypted for your Windows account, until you pick **Forget the weather** in Sumi's tray menu or its settings. The clipboard history, once you allow it, stays on this PC, encrypted for your Windows account, and is never sent anywhere. So does what the command bar learns from your habits, until you turn that off. A capture's frozen screen stays in memory and is freed as soon as it ends, and its text is read on this PC by Windows. Your settings are a plain file on this PC that holds only your choices.

## Contributing

Code lands on the `dev` branch first. Read [the contributing guide](.github/CONTRIBUTING.md) before opening a pull request: it lists what a review checks, from naming to the docs in both languages. [docs/design.md](docs/design.md) covers how the island behaves, and coding agents start with [AGENTS.md](AGENTS.md). Questions and feedback are welcome in [Discussions](https://github.com/Rateur/sumi/discussions).

## License

[MIT](LICENSE). Weather data by [Open-Meteo](https://open-meteo.com), under [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/).
