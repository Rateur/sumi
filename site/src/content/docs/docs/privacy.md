---
title: Privacy
description: "No account, no telemetry. Sumi goes online for updates, which you can turn off, and for the weather, after your yes."
---

Sumi has no account, no telemetry and no analytics. What it shows comes from Windows and stays on your PC: the music's title, artist and artwork, which apps use the microphone or the camera, the battery of your PC and of your Bluetooth devices, its usage, and the temperatures of its graphics card and drives. For a JBL speaker's battery, Sumi connects to your own speaker over Bluetooth LE for a moment; nothing leaves the PC.

## The network

Sumi makes two kinds of requests, and nothing else.

**The weather**, once you allow it:

- Nothing is sent until you ask for the weather in the command bar and press Enter. The first time, the bar says what will be sent and waits for your yes; Esc says no.
- Each time you ask, [Open-Meteo](https://open-meteo.com) gets the city you typed, its coordinates and, like any website, your IP address, which it keeps in its logs for up to 90 days: see its [terms](https://open-meteo.com/en/terms). Never your own location.
- Your yes and the city you last asked for stay on this PC, encrypted by Windows for your account, until you pick **Forget the weather** in the tray icon's menu or in Settings. The answers are never cached or written to disk.

**Updates**, on from the start, unless Sumi comes from the Microsoft Store, which then updates it:

- At launch, and when you open the settings a day or more after the last check, Sumi asks GitHub for its latest version. GitHub sees your IP address. Installing an update downloads it from GitHub.
- Turn off **Check every day** in Settings, on the About page, and Sumi asks only when you do.

See [Weather](../weather/) and [Updates](../updates/).

## On your PC

Nothing the island shows is written to a log. Only three things go to a file, encrypted by Windows for your account: the clipboard history once you allow it, your yes to the weather with the city you last asked for, and what the command bar learns from your habits, until you turn that off in Settings. All three stay on this PC, and neither the clipboard history nor your habits are ever sent anywhere. See [Clipboard history](../clipboard/) and [Your habits](../command-bar/#your-habits). Your settings are a plain file that holds only your choices: see [Settings](../settings/). There, **Hide from screen sharing** keeps the island out of screen shares, recordings and screenshots. The capture's frozen screen stays in memory, never on the disk, and is freed as soon as the capture ends. Its text is read on this PC by Windows. See [Capture](../capture/). Battery levels are read when Windows says they changed, and are never kept. The few Sumi reads itself, from Fast Pair earbuds, game controllers and Razer mice, travel only over Bluetooth, the Xbox adapter or the mouse's USB receiver, between the device and your PC. Temperatures are read each time the command bar opens, and once a minute while the overheating warning is on, and are never kept. The usage is read when you type one of its words, and every second while its panel is open, and is never kept. See [Usage and temperatures](../temperatures/).

The command bar opens the app or site you pick with your question; Sumi sends it nowhere, and the app list stays in memory. With **Search my files** on, the names of the files and folders in your Desktop, Documents, Downloads, Pictures, Music and Videos stay in memory too: never written to a file, never logged, never sent, and dropped when you turn it off. It never reads a network drive, nor what's inside your files. The clipboard history opens a link in your browser, a new message in your mail app or a folder in File Explorer only when you pick that with Tab and Enter.

## This site

This site is hosted on GitHub Pages, serves its own fonts and loads no tracker.
