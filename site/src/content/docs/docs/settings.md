---
title: Settings
description: Pick the language, the screen, what tucks itself, the timer's chime, the battery and overheating warnings and the shortcuts. Each choice applies at once.
---

Each change applies at once. There is no Save button.

The pages are icons in a pill at the top; the page you're on says its name. Rest the cursor on another icon for its page's name. Under the pill, the island shows what the page changes, and moves as you change it.

## How to open

- Right-click the island and pick **Settings**.
- Right-click Sumi's icon by the clock and pick **Settings**.
- Type `settings` in the command bar and press Enter. Tab moves to Windows' Settings app instead.
- Press `Ctrl+,` in the command bar, or in a panel you opened from it.

## General

- **Start with Windows**: on from the first launch, so Sumi starts when you sign in. Task Manager's **Startup apps** can turn it off too, and the switch then shows it off. Turning it on here turns it back on in Task Manager, except for the Sumi of the Microsoft Store: Windows then wants it turned on in Task Manager.
- **Language**: System, English or Français. System follows the language Windows shows. The island, the tray icon's menu and this window follow it.
- **Screen**: click the screen the island sits on in the map, or pick it by its name and its size. The map shows your screens as Windows arranges them, their taskbars, and where the island is. By default, and when you pick the main screen again, the island follows your main screen. When the screen you chose is unplugged, the island moves to the main screen. The island comes back with that screen. With one screen, there is nothing to pick.
- **Hide from screen sharing**: off by default. On, the island stays out of screen shares, recordings and screenshots, in Teams, Discord, OBS or the Snipping Tool. You still see it.

## Activities

For the music, a running timer and the time, pick **Stays visible** or **Tucks itself away**. What tucks itself goes into the line after 10 seconds at rest. One set to stay visible brings a tucked island back when it starts. See [Tuck](../tuck/).

A call, the microphone or camera dot and a timer that rings always stay visible.

- **Chime when a timer ends**: on by default. Off, a timer that ends still peeks, without a sound. See [Timers](../timers/).
- **Low battery warning**: at 20 %, 15 % or 10 %, for the PC and Bluetooth devices. 20 % by default. See [Battery](../battery/).
- **Overheating warning**: on by default, for the graphics card and the drives. While it's on, Sumi reads their temperatures once a minute; off, it reads them only when you ask. See [Usage and temperatures](../temperatures/).
- **Warn at**: **Recommended**, the default, takes the limit each part gives, or 85 °C for a graphics card and 70 °C for a drive that gives none. Or pick 70, 80 or 90 °C for every part. Shown while the warning is on.

## Command bar

Change the shortcut of the command bar, the clipboard history, the capture and the list of every action. Click a shortcut, then press the new keys: Ctrl, Alt or Win, then a letter, a digit, F1 to F12 or Space. Esc cancels. When another app already holds the keys, the window says so and keeps the old shortcut.

**Learn from your habits** puts first what you pick for a line, and offers what you use at this hour when the bar is empty. It is on from the start. Turned off, what the bar learned is deleted. See [Your habits](../command-bar/#your-habits).

**Search my files** lets the bar find files and folders by name: `f report`, `folder Projects`. It is off from the start. On, Sumi reads the names in your Desktop, Documents, Downloads, Pictures, Music and Videos once, at a low priority, and Windows tells it when they change. The names stay in memory, never in a file. Turned off, they're dropped. See [Command bar](../command-bar/).

## Clipboard

- **Pause** and **Clear** do what the tray icon's menu does. See [Clipboard history](../clipboard/).
- **Colour format**: HEX, RGB or HSL, for a colour you click during a [capture](../capture/). HEX by default.

## Weather

**Forget** deletes your yes and the city you last asked for, as **Forget the weather** in the tray icon's menu does. See [Weather](../weather/).

## What's new

The page shows what the version brings, each item shown on the island above it, then the four shortcuts with their keys. **Try it** opens the command bar, the clipboard history, the capture or the list of every action, as its shortcut does. After an update, the island says what's new once: click it to open this page.

## About

The version, the source code and a bug report on GitHub. **Updates** says whether Sumi is up to date, with **Check now**, or **Install** once a new version is ready. **Check every day**, on from the start, lets Sumi ask GitHub at launch, and when the settings open a day or more after the last check. The Sumi of the Microsoft Store has neither: the Store updates it. See [Updates](../updates/). **Reset** puts every choice back as at install, Start with Windows included. For 6 seconds, **Undo** in the message at the bottom brings yours back.

## Where they are kept

Your choices are in `settings.json`, in Sumi's data folder: `%APPDATA%\io.github.rateur.sumi`. It's plain text and holds nothing else. What the command bar learns from your habits is a separate file, `habits`, in `%LOCALAPPDATA%\io.github.rateur.sumi`, encrypted by Windows for your account. The screen you chose is kept by its Windows ID, which names the monitor's model. If the file is damaged, Sumi uses the defaults. Start with Windows is a value in your account's `Run` key, which uninstalling Sumi deletes. For the Sumi of the Microsoft Store, Windows keeps all of this with the app and deletes it as you uninstall.

## Limits

- **Hide from screen sharing** keeps the island out of what Windows captures. A camera or a capture card still sees your screen.
