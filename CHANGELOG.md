# Changelog

What changed in each release, in plain words. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow [Semantic Versioning](https://semver.org).

## [Unreleased]

## [1.0.0] - 2026-12-30

The first full release, ready for the Microsoft Store, where it is called Sumi Island.

### Added

- **A Microsoft Store package.** Once Microsoft has certified it, Sumi Island installs from the Store with no warning from the browser or from Windows, starts with Windows as this one does, and leaves updates to the Store. Until then, use `Sumi-setup.exe`: the `.msix` file below is for the Store, and Windows won't open it.

## [0.15.2] - 2026-12-22

The island tells you about a new version more reliably, and stays away from a fullscreen video.

### Fixed

- With two screens, a click on the desktop of the other one no longer brings the island back over a fullscreen video when the cursor returns to it. Alt+Tab and Task View no longer do either.
- The island no longer misses a new version when GitHub answers just as Sumi starts or while it is tucked. Found while something else has the island, it is said at the next check.
- As Sumi started, a click on **click to install** could open the clock. It installs the update.

### Changed

- The licences of the open source code Sumi is built with come with the app, in `THIRD_PARTY_NOTICES.md`, and are [on the site](https://sumi-island.com/licences.txt).

## [0.15.1] - 2026-12-22

Security and privacy fixes for the command bar and the clipboard history. If you have 0.15.0, please update.

### Security

- **A folder opens as a folder, always.** From the command bar, a folder with a program or a script of the same name beside it, such as `setup` next to `setup.exe`, could run that program instead of opening. Only 0.15.0 had this.
- **What you type is no longer kept by WebView2.** Windows' WebView2, which draws the island, saved the lines typed in the command bar and in the lists' searches for its own autofill, in clear, on your PC. Sumi never sent them anywhere. Autofill is off now, and what it saved is erased when Sumi starts.
- A copied link or a typed address shows the site it really opens: a login or a backslash before the `@` could show another name.
- Asking to open, show or go to a path, such as `open the folder C:\Users`, `show me D:\Photos` or `go to C:\Users`, no longer sends it to an assistant on Enter: the chip asks you to type the path alone, as it did for `open C:\Users`.
- After a no to the weather, or **Forget the weather**, the city no longer stays in what the command bar has learned.
- The clipboard history has left the screen before the island shows again in a shared screen or a recording.

### Fixed

- Pressing **Reset** twice in the settings, then **Undo**, gives your settings back rather than the defaults.
- One value Sumi doesn't know in its settings file no longer resets all the others.
- Pasting from the clipboard history, or capturing, just as Sumi read a new copy could close Sumi.
- A screen reader hears a copied link without its login, as the row shows it.

### Changed

- **A new home page** at [sumi-island.com](https://sumi-island.com). It starts from three questions everyone at a PC knows, loads about twice as fast on a phone, tells you what Windows will ask after a download, and on a phone sends the page to your PC.

## [0.15.0] - 2026-12-21

The command bar opens websites, folders, files and Windows' Settings pages, and finds your files by name.

### Added

- **Websites and paths in the command bar.** Type `github.com` or a whole `https://` address and Enter opens it in your browser. Type a path, such as `C:\Users`, `~\Downloads` or `%APPDATA%`, and the chip names it as File Explorer does: Enter opens a folder in File Explorer, and a document, a picture, music, a video or an archive in its app. Any other file, such as a program or a script, never runs: the chip says Show, and Enter shows it in its folder.
- **Windows' Settings pages by name.** Type `bluetooth`, `wifi`, `sound settings`, `night light` or `wallpaper`, in English or French, and Enter opens that page of Windows' Settings. About forty pages are known.
- **Files and folders by name.** Turn on **Search my files** in Settings, on the Command bar page, then type `f report` or `folder Projects`: the chip shows the best match and Tab the next four, two files of one name each with their folder. Sumi keeps the names in your Desktop, Documents, Downloads, Pictures, Music and Videos in memory, never in a file, follows Windows' word when they change, and drops them when you turn it off. No Windows Search needed. ([#190](https://github.com/Rateur/sumi/issues/190))
- **Ctrl+Enter shows where an app or a file lives.** On an app or a path, Ctrl+Enter shows its file selected in its folder, and the chip says so while Ctrl is held.

### Changed

- **The site moves to [sumi-island.com](https://sumi-island.com).** Links to sumi.rateur.fr still work: they open the same page there.
- **The docs' search is Sumi's command bar.** Ctrl+K opens the header's island into the bar, and the results pour out as in the list of actions, with the same results as before. ↑ and ↓ walk them, and Enter opens the page at its section.

## [0.14.0] - 2026-12-13

A command bar that learns your habits, every action one shortcut away, and updates that install themselves.

### Added

- **Sumi updates itself.** At launch and when the settings open, at most once a day, it asks GitHub for a newer version. The island says so once, and a click downloads it, checks it against Sumi's own key, installs it without a window and starts Sumi again. Settings › About has **Check now** and **Install**, and **Check every day** turns the daily check off. Type `updates` in the bar to check at any time.
- **The command bar learns from your habits.** What you pick for a line comes first the next time, and the empty bar offers what you use at this hour: Tab turns to the next two. Sumi learns by counting, with no AI, and never keeps a question, a sum or big type. What it learns stays on this PC, encrypted for your Windows account. Turn off **Learn from your habits** in Settings, on the Command bar page, and it's deleted.
- **Everything the bar does**, listed by `Win+Alt+A` from anywhere or `?` on its own in the bar, each with a line that does it. The shortcut can be changed in Settings. Type to filter. Enter opens what needs nothing more, and puts the line in the bar for the rest, such as a timer or a question.

## [0.13.0] - 2026-12-12

Settings in Sumi's ink, calculations in the command bar, and what's new after each update.

### Added

- **Settings, redone in Sumi's ink.** The pages sit in a pill at the top, and the island opens under it onto what each page changes: your screens with the island greeting on its own, the music, timer and time tucking themselves, the command bar and its keys, the clipboard history in the color format you pick, the weather. Change page and the ink runs to it and says its name. Pick a choice and its ink runs from the old one to the new one. Pick a screen and a drop flies to it on the map.
- **What's new**, a page in Settings: what the version brings, each shown on the island, then the three shortcuts with their keys and a **Try it** button. After an update, the island says what's new once. Click it to open that page.
- **Calculations** in the command bar: `12*7`, `12 × 7`, `2^10`, `√16`, `(1+2)*3`, `80 + 20%` or `15% of 80`. The chip gives the answer as you type, and Enter copies it.
- **Unit conversions**: `5 km in mi`, `100 °F to °C`, `2 h in min`, `1 GB in MiB`. Lengths, weights, volumes, speeds, durations, data, temperatures and areas, in English or French. Enter copies the answer with its unit.
- **Big type**: `large`, then anything, shows it in big type on the island, to read from across the room. `large 12*7` shows the answer. A click, Esc or a click elsewhere closes it.
- On the site's home page, the real settings window, live: click through it in your browser.

### Changed

- The settings' paper is warmer and their cream softer on the eyes, in light and dark.
- Pointing at a screen on the map lights its name below it, and the other way round.
- The roadmap: 0.14 is under way, with an empty command bar that shows your last lines and what it understands.

### Known limits

- Conversions don't cover currencies, which would need the network.
- No processor temperature. Reading it takes a kernel driver, and Sumi never installs one.
- SATA drives, hard drives and USB drives give no temperature.
- A laptop's graphics card isn't shown while it sleeps. Sumi never wakes it up to read it.
- The processor's usage can differ a little from Task Manager's.
- The history keeps text only, no files or images.
- The capture was tried on one screen only.
- Hiding from screen sharing keeps the island out of what Windows captures. A camera or a capture card still sees your screen.
- No automatic updates. Install new versions by hand.
- The installer isn't signed yet. Your browser may hold the download, and Windows warns about an unknown publisher.

## [0.12.0] - 2026-12-12

Choose the screen the island sits on, and keep it out of screen sharing.

### Added

- **Screen** in Settings, under General: a map of your screens as Windows arranges them, with their taskbars and the island. Click a screen and the island moves there. With the keyboard, pick it by its name and its size below the map.
- The island follows your main screen by default, and again when you pick the main screen. When the screen you chose is unplugged, the island moves to the main screen, and it comes back as soon as that screen is plugged in.
- **Hide from screen sharing** in Settings, off by default. On, the island stays out of screen shares, recordings and screenshots, in Teams, Discord, OBS or the Snipping Tool. You still see it.

### Changed

- The island hides while a game, a video or a slideshow fills its own screen. A video on another screen leaves it in place.
- In the command bar, a click on the chip does what Enter does.
- Apps that match a word equally well each show their own icon as you go through them with Tab.
- Every chip is up to 300 px wide, and the field takes the rest of the bar.
- On the site, ink spreads in the Download buttons from where you press them, and in the Copy button. Links draw an ink line, the ink water answers your touch, and selected text turns to ink. The roadmap's ink stroke draws as you scroll and marks the step under your pointer.
- The roadmap: the settings in Sumi's ink come in 0.13, with the calculations. Hiding the island while an app you pick is in front is being built by a contributor. It comes in the version under way when it's ready.

### Fixed

- Enter, Tab and Esc no longer act while an input method is still composing, such as for Japanese or Chinese, in the command bar and the clipboard history's search.

### Known limits

- No processor temperature. Reading it takes a kernel driver, and Sumi never installs one.
- SATA drives, hard drives and USB drives give no temperature.
- A laptop's graphics card isn't shown while it sleeps. Sumi never wakes it up to read it.
- The processor's usage can differ a little from Task Manager's.
- The history keeps text only, no files or images.
- The capture was tried on one screen only.
- Hiding from screen sharing keeps the island out of what Windows captures. A camera or a capture card still sees your screen.
- No automatic updates. Install new versions by hand.
- The installer isn't signed yet. Your browser may hold the download, and Windows warns about an unknown publisher.

## [0.11.0] - 2026-12-12

Your PC's temperatures and usage from the command bar, and the battery of Razer mice on their receiver.

### Added

- Type `temp`, `temperature` or `heat` in the command bar, or in French `température` or `chaleur`. The chip gives the temperatures of the graphics card and the NVMe drives, such as `GPU 57 °C · SSD 54 °C`. Enter opens a panel with one ring per part. Green is fine, red is at its limit or above.
- Type `cpu`, `gpu`, `ram`, `disk`, `network`, `perf` or `system`, or in French `mémoire`, `disque`, `réseau` or `système`. The chip gives the usage, such as `CPU 12 % · Memory 9.8 / 32 GB`. Enter opens the same panel, with the usage in a column on the left.
- The usage in the panel changes every second while it's open. Sumi stops reading it as soon as the panel closes.
- A red peek when a part runs too hot, with its temperature and its name. It shows when the part is at its limit or above on two reads a minute apart. A click on it opens the panel.
- The overheating warning is on by default. Turn it off in Settings, or set its limit to **Recommended**, the one each part gives, or to 70, 80 or 90 °C. While it's on, Sumi reads the temperatures once a minute.
- The battery of a wireless Razer mouse on its USB receiver, which Windows doesn't show. Sumi asks the receiver as the mouse connects and every 5 minutes, and Synapse keeps working beside it. The list of models comes from [razer-battery-report](https://github.com/xzeldon/razer-battery-report) (MIT). Thanks to it.
- Of the Razer receivers, only the Basilisk Mobile's was tested. The 39 others are in place. If you have one, [tell me whether its level shows](https://github.com/Rateur/sumi/issues/new).

### Changed

- The roadmap goes further, on the site and in the README. Choosing the screen comes in 0.12.

### Known limits

- No processor temperature. Reading it takes a kernel driver, and Sumi never installs one.
- SATA drives, hard drives and USB drives give no temperature.
- A laptop's graphics card isn't shown while it sleeps. Sumi never wakes it up to read it.
- The processor's usage can differ a little from Task Manager's.
- The history keeps text only, no files or images.
- The capture was tried on one screen only.
- The island still shows on the main screen only. Choosing the screen comes in 0.12.
- No automatic updates. Install new versions by hand.
- The installer isn't signed yet. Your browser may hold the download, and Windows warns about an unknown publisher.

## [0.10.2] - 2026-12-06

Mute Windows' sound from the music player, and a lighter Sumi at rest.

### Added

- Click the small speaker in the music player's volume row to mute Windows' sound, and again to bring it back. Muted, the speaker shows a cross and the bar dims. Moving the bar brings the sound back too.

### Changed

- Sumi is lighter at rest. Its main thread wakes up fewer than 25 times a minute, down from more than 500.
- Sumi also checks the cursor less while a game hides the island and while the screen is off.
- Sumi runs on Tauri 2.13, with newer libraries.

### Fixed

- The music player no longer shifts the first time it opens.
- With large text, the list of pages in the settings folds to its icons, and scrolls when the window is too short for it.
- A screen reader reads the volume in the language picked in the settings. Thanks [@Daronely](https://github.com/Daronely) (#131).

### Known limits

- The history keeps text only, no files or images.
- The capture was tried on one screen only.
- The island still shows on the main screen only. Choosing the screen comes in 0.11.
- No automatic updates. Install new versions by hand.
- The installer isn't signed yet. Your browser may hold the download, and Windows warns about an unknown publisher.

## [0.10.1] - 2026-12-05

Sumi's settings from a right-click on the island, or from `settings` in the command bar.

### Added

- Right-click the island for the tray icon's menu.
- Press **Ctrl+,** in the command bar, or in a panel you opened from it, to open the settings.
- At first launch, the welcome also says to right-click the island for the settings.

### Changed

- **Settings** comes first in the tray icon's menu.
- In the command bar, `settings`, `réglages` or `paramètres` opens Sumi's settings. Tab moves to Windows' Settings app.
- A half-typed `param` or `sett` no longer opens Windows' Settings app. Type the whole word, then press Tab.

### Known limits

- The history keeps text only, no files or images.
- The capture was tried on one screen only.
- The island still shows on the main screen only. Choosing the screen comes in 0.11.
- No automatic updates. Install new versions by hand.
- The installer isn't signed yet. Your browser may hold the download, and Windows warns about an unknown publisher.

## [0.10.0] - 2026-12-05

A settings window, Windows' volume in the music player, and a paused song that waits in the bubble.

### Added

- A settings window. Right-click Sumi's icon by the clock and pick **Settings**, or type `sumi settings` in the command bar. Each change applies at once.
- Start with Windows, on by default. If Task Manager turns it off, the settings show it off.
- The language: System, English or Français. The island, the tray menu and the settings follow it.
- For the music, a running timer and the time, pick **Stays visible** or **Tucks itself away**. A call, the microphone or camera dot and a timer that rings always stay.
- Turn the timer's chime off, and set the low battery warning at 20, 15 or 10 %.
- Change the shortcuts of the command bar, the clipboard history and the capture. Keys another app already holds are refused.
- Pick HEX, RGB or HSL for the colour a capture copies. The clipboard history's pause and clear, and the weather's forget, are in the settings too.
- About gives the version, the source code and a bug report. **Reset** puts every choice back as at install, and **Undo** brings yours back for 6 seconds.
- A volume slider in the open music player. It sets Windows' volume and follows the volume keys.

### Changed

- After a minute of pause, the time comes back to the island, and the song moves to the bubble with its artwork and a play sign. A click on the bubble plays it, and the player takes the island back.

### Fixed

- Sumi starts with Windows, from its first launch. Before, the installer never registered it.
- A headset paired again through another Bluetooth adapter no longer shows as disconnected, with an old level.

### Known limits

- The history keeps text only, no files or images.
- The capture was tried on one screen only.
- The island still shows on the main screen only. Choosing the screen comes in 0.11.
- No automatic updates. Install new versions by hand.
- The installer isn't signed yet. Your browser may hold the download, and Windows warns about an unknown publisher.

## [0.9.1] - 2026-11-22

Fixes for the music player, the microphone card and the island.

### Fixed

- The song's two times tick with the song and add up to its length: a 3:00 song starts at 0:00 and -3:00. After sleep, the bar and the times no longer jump to the end.
- A paused song stays while its panel is open, and leaves a minute after you close it. Before, it could turn into the clock under your cursor.
- A drag on the progress bar no longer stays held after you let go.
- The microphone and camera card no longer jumps sideways when it closes, and a quick click or Esc no longer leaves it half open.
- Resting the cursor on the bubble no longer grows the island. A press near either end of the island opens it, and a click on the bubble while it joins the island is no longer lost.
- Screen readers hear the song or the timer the island shows, and when an app starts using your microphone or camera. Each text is read in its own language.
- In a light Windows contrast theme, the microphone and camera dots and the equalizer stay visible, and the progress bar shows in every contrast theme.

### Known limits

- The history keeps text only, no files or images.
- The capture was tried on one screen only.
- The island still shows on the main screen only.
- No settings yet. Until 0.10, the tray menu pauses or clears the history and forgets the weather.
- No automatic updates. Install new versions by hand.
- The installer isn't signed yet. Your browser may hold the download, and Windows warns about an unknown publisher.

## [0.9.0] - 2026-11-21

Your clipboard history in the command bar, and a capture that copies a colour, text or a QR code from the screen.

### Added

- Press `Win+Alt+V` for your clipboard history in the command bar, newest first. Pick an item and press Enter. Sumi pastes it into the app you were in, and the island says "Pasted". Shift+Enter pastes it as plain text. Type to filter the list.
- The first time, the bar asks before Sumi keeps anything. Once you allow it, Sumi keeps up to 100 text items, even after a restart, in a file on this PC encrypted by Windows for your account. What an app marks as private, as password managers do, is never kept. The history never leaves the PC.
- Tab offers what fits each item. A link opens in your browser, or pastes without its trackers. A colour turns to HEX, RGB or HSL. A file or a folder opens File Explorer with it selected. An email address opens a new message. Code pastes as plain text.
- Press `Win+Alt+C` to copy from the screen. The screen freezes, and the island shows the colour under the loupe. A click copies that colour as HEX, and Shift+click the colour of the text nearby. A box around text copies the text, read on this PC by Windows. A box around a QR code copies what it holds. An ink drop falls from the island with what you copied.
- The frozen screen stays in memory and is freed as soon as the capture ends. While the history is open or a capture runs, the island doesn't show in screenshots or on a shared screen.
- Right-click Sumi's icon by the clock to pause the clipboard history or to clear it.

### Changed

- The weather remembers your yes and the last city after Sumi restarts, encrypted on this PC. "Forget the weather" in the tray menu forgets both.

### Known limits

- The history keeps text only, no files or images.
- The capture was tried on one screen only.
- The island still shows on the main screen only.
- No settings yet. Until 0.10, the tray menu pauses or clears the history and forgets the weather.
- No automatic updates. Install new versions by hand.
- The installer isn't signed yet. Your browser may hold the download, and Windows warns about an unknown publisher.

## [0.8.0] - 2026-11-21

The batteries of your PC and your devices, even ones Windows doesn't show, and the weather from the command bar.

### Added

- Type `battery`, or just `bat`, in the command bar and press Enter: a panel with one ring per battery, the PC first, then your headsets, speakers, controllers, mice and keyboards. Green is fine, amber is energy saver, red is 20 % or less. A bolt on the PC's ring while it's plugged in. Click a ring for its detail, with the time left or until full.
- Peeks when you plug in, when the battery reaches 20 %, and when a headset, a speaker or a controller connects, with its level and a ring, or leaves: "Disconnected". A tucked island comes out of its line for them, then goes back. A click on a peek opens the batteries panel.
- Batteries Windows doesn't show: JBL speakers, 27 models, which Sumi asks over Bluetooth LE as JBL's app does, thanks to [JBLControl](https://github.com/ffrafat/JBLControl) and [OpenJBL](https://github.com/NiceDayZc/openjbl) (MIT); earbuds and headphones with Google Fast Pair; the Switch Pro Controller, the DualShock 4 and the DualSense on Bluetooth; Xbox controllers on the Xbox Wireless Adapter.
- Type `weather in Paris`, `météo Lyon` or `weather Paris tomorrow` and press Enter: the island shows the sky, the temperature and the day's low and high, or the rain to come, for 4 seconds. Through [Open-Meteo](https://open-meteo.com), weather data under CC BY 4.0.
- The first time after Sumi starts, the bar says what Open-Meteo will get, the city and your IP, and waits for your yes. Esc sends nothing. Your yes and the city are forgotten when Sumi quits.
- The bar's own words answer from their first letters: `bat` the battery, `heu` or `tim` the time, `dat` the date, `mét` or `weat` the weather. An app that starts the same way is one Tab away.

### Known limits

- Of the batteries Windows doesn't show, only a JBL speaker was tried on a real device. Fast Pair earbuds and the controllers weren't yet.
- The DualShock 4 and the DualSense give their level only while Steam or a game turns on their full reports.
- The newest JBL speakers, such as the Go 5, Grip and Xtreme 5, speak a newer protocol and show without a level.
- Still main screen only, with no settings and no automatic updates: install new versions by hand.
- The installer isn't signed yet: your browser may hold the download, and Windows warns about an unknown publisher.

## [0.7.0] - 2026-11-20

Tuck the island into a line at the top, and a tray icon that shows what it has.

### Added

- Swipe the island away and it tucks into a thin line under the top edge: rest the cursor on it, then scroll or swipe the touchpad, in any direction. Or press it and drag it away. The edge draws it up as a drop of ink, which spreads into the line.
- An open panel tucks the same way, its ink drained up into the edge. A drag on the music's progress bar still moves the song.
- To bring it back, rest the cursor on the line, click it, scroll or pull down on it, or press the command bar's shortcut. Something new that stays brings it back too: music that starts, a call, a timer that ends, an app using the microphone or the camera.
- Showing only the time or a running timer, the island tucks itself after 10 seconds at rest, or 1 second after a click elsewhere. A timer comes back out when it rings. Music, the microphone and camera dot, calls and the command bar keep it out.
- While you move or resize a window, the island tucks so Snap layouts has the top of the screen, and comes back when you let go.
- Sumi's tray icon shows what the island has: an orange dot for the microphone, a green one for the camera, three bars while music plays. Its tooltip names the app or the song. A left click tucks the island or brings it back, and the menu speaks the island's language.

### Fixed

- When the music or timer panel closes, its progress bar and buttons fade where they are instead of jumping.

### Known limits

- The scroll reaches the island through Windows' **Scroll inactive windows when I hover over them** setting, on by default. With it off, drag the island or use the tray icon.
- The line catches the cursor 12 px down from the top edge, in the middle of the screen: a cursor resting over a maximized browser's middle tab brings the island back.
- Still main screen only, with no settings and no automatic updates: install new versions by hand.
- The installer isn't signed yet: your browser may hold the download, and Windows warns about an unknown publisher.

## [0.6.0] - 2026-11-19

A command bar for a timer, an app or a question, and timers on the island.

### Added

- Press `Win+Alt+S`, or `Alt+Shift+S` when another app has it, and the island becomes a bar. Type, check the chip that says what Enter will do, then press Enter.
- Type `25m`, `1h30` or `10 min pasta` for a timer, an app's name or `open discord` for an app from Start, or `what time is it` for the time and date in the island.
- Anything else is a question for Claude, in its app when it's installed. Start with ChatGPT, Gemini, Perplexity or `search` to pick another. The question is filled in, never sent: you send it from there.
- French and English both work, and typos are forgiven.
- Timers: an amber ring and the time left on the island. Click it to pause or cancel, or type `pause`, `+5 min` or `stop` in the bar.
- When a timer ends, a soft chime plays and the island swells with its name, then folds into a small pill that counts the time since until you dismiss it.
- The island drops in at every start. At the first launch, it says hello and shows the bar's shortcut.

### Fixed

- Starting Sumi again no longer opens a second island.
- Mute now mutes every microphone in use, not only the default one.
- Every song shows its own artwork.
- Sumi does less work at rest, and after a game in exclusive fullscreen the island comes back in its place.

### Known limits

- Timers live in memory: quitting Sumi or restarting Windows ends them. The chime can't be turned off yet.
- Still main screen only, with no settings and no automatic updates: install new versions by hand.
- The installer isn't signed yet: your browser may hold the download, and Windows warns about an unknown publisher.

## [0.5.0] - 2026-11-19

Who uses your microphone or your camera, in a small disc beside the island.

### Added

- While an app uses the microphone or the camera, a small black disc splits off beside the island, with an orange dot for the microphone and a green one for the camera, as on the iPhone. The island and its music never move for it.
- Rest the cursor on the disc and it opens into a card: each app with its icon, what it uses, and for how long. It closes once the cursor leaves.
- Mute the microphone for every app from the card. While it's muted, a crossed microphone stays in the disc.
- Windows can't turn the camera off for every app without admin rights. The card's camera button, or a click on an app, brings that app's window forward, where its own camera button is.
- The card also opens Windows' privacy settings for the camera or the microphone.

### Known limits

- An app that captures sound or video outside Windows' audio and camera layers isn't seen.
- The mute is Windows' mute of the default microphone. An app's own mute button, in Discord or Teams for example, doesn't show.
- Still main screen only, with no settings and no automatic updates: install new versions by hand.
- The installer isn't signed yet: your browser may hold the download, and Windows warns about an unknown publisher.

## [0.4.0] - 2026-11-17

Your music on the island, from any player, with the time in a bubble beside it.

### Added

- Music from any app that Windows' media controls can see, such as Spotify, browsers or VLC. The island shows the artwork and an equalizer in its colour. Click it for the title and artist, the progress, and previous, play or pause and next.
- Drag the progress bar to move through the song, in players that allow it.
- While music plays, the time moves to a bubble beside the island. Click the bubble to bring the time back, and the artwork takes its place. Click again for the music.
- Two players at once share the island and the bubble, and the time waits. Click the bubble to swap them.
- A new song in the bubble swells it a little.
- A new song swells the island, unless Windows says you're busy. Paused music stays a minute, then the time comes back.

### Known limits

- A browser shows one player, the tab it last played, and often without artwork.
- Some players don't let other apps move through the song: the bar then stays put.
- Still main screen only, with no settings and no automatic updates: install new versions by hand.
- The installer isn't signed yet: your browser may hold the download, and Windows warns about an unknown publisher.

## [0.3.0] - 2026-11-17

The island gets out of the way of games, videos and slideshows.

### Added

- The island slides up out of the way while a game, a video or a slideshow fills the main screen, and drops back when it ends. It never takes focus.

### Known limits

- F11 and fullscreen video in a browser take up to a second to hide the island.
- A game in exclusive fullscreen hides the island whichever screen it's on, because Windows reports it for the whole PC.
- With touch or a pen, it takes two taps to open the island: the first one reaches the app underneath.
- While an elevated app such as Task Manager has focus, Esc and clicks don't close the panel. Switching apps does.
- Still main screen only, with no settings and no automatic updates: install new versions by hand.
- Windows still warns about an unknown publisher, because the installer isn't signed yet.

## [0.2.0] - 2026-11-17

The island moves. Rest the cursor on it and it widens, click it and it opens. The rest of the time, it stays out of your way.

### Added

- The island springs between its shapes. Rest the cursor on it and it widens to add the date. Click it and it opens at once into a panel with the time and the full date.
- The motion feels alive: width and height spring on their own, content comes in from a blur, the time glides to its new place, and changed digits roll over. The island gives under a press.
- Esc or a click elsewhere closes the panel. Both still reach the app underneath.
- A tab, a text selection or a window dragged across the top of the screen passes over the island.
- With reduced motion turned on in Windows, sizes change at once and the content crossfades.
- With a contrast theme turned on in Windows, the island is outlined in the theme's colors.

### Known limits

- With touch or a pen, it takes two taps to open the island: the first one reaches the app underneath.
- While an elevated app such as Task Manager has focus, Esc and clicks don't close the panel. Switching apps does.
- Still main screen only, with no settings and no automatic updates: install new versions by hand.
- Windows still warns about an unknown publisher, because the installer isn't signed yet.

## [0.1.0] - 2026-11-12

The first build. It does one thing: a black island at the top of your screen that shows the time.

### Added

- The island, centered at the top of your main screen. Clicks beside it reach the window underneath, and it never takes focus from the app you're using.
- The time, in your language's format.
- A tray icon to quit.

### Known limits

- Main screen only.
- No settings and no automatic updates yet: install new versions by hand.
- Windows warns about an unknown publisher, because the installer isn't signed yet.

[Unreleased]: https://github.com/Rateur/sumi/compare/v1.0.0...HEAD
[1.0.0]: https://github.com/Rateur/sumi/compare/v0.15.2...v1.0.0
[0.15.2]: https://github.com/Rateur/sumi/compare/v0.15.1...v0.15.2
[0.15.1]: https://github.com/Rateur/sumi/compare/v0.15.0...v0.15.1
[0.15.0]: https://github.com/Rateur/sumi/compare/v0.14.0...v0.15.0
[0.14.0]: https://github.com/Rateur/sumi/compare/v0.13.0...v0.14.0
[0.13.0]: https://github.com/Rateur/sumi/compare/v0.12.0...v0.13.0
[0.12.0]: https://github.com/Rateur/sumi/compare/v0.11.0...v0.12.0
[0.11.0]: https://github.com/Rateur/sumi/compare/v0.10.2...v0.11.0
[0.10.2]: https://github.com/Rateur/sumi/compare/v0.10.1...v0.10.2
[0.10.1]: https://github.com/Rateur/sumi/compare/v0.10.0...v0.10.1
[0.10.0]: https://github.com/Rateur/sumi/compare/v0.9.1...v0.10.0
[0.9.1]: https://github.com/Rateur/sumi/compare/v0.9.0...v0.9.1
[0.9.0]: https://github.com/Rateur/sumi/compare/v0.8.0...v0.9.0
[0.8.0]: https://github.com/Rateur/sumi/compare/v0.7.0...v0.8.0
[0.7.0]: https://github.com/Rateur/sumi/compare/v0.6.0...v0.7.0
[0.6.0]: https://github.com/Rateur/sumi/compare/v0.5.0...v0.6.0
[0.5.0]: https://github.com/Rateur/sumi/compare/v0.4.0...v0.5.0
[0.4.0]: https://github.com/Rateur/sumi/compare/v0.3.0...v0.4.0
[0.3.0]: https://github.com/Rateur/sumi/compare/v0.2.0...v0.3.0
[0.2.0]: https://github.com/Rateur/sumi/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/Rateur/sumi/releases/tag/v0.1.0
