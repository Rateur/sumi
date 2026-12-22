---
title: Command bar
description: "Press Win+Alt+S and type an app, a website, a sum, a timer or a question for Claude or ChatGPT. Free, for Windows 10 and 11."
head:
  - tag: title
    content: "Command bar for Windows: apps, files, sums, questions | Sumi"
---

Press `Win+Alt+S` and the island becomes a bar. Type, check the chip on the right, then press Enter. Press the shortcut again or Esc to close it. If another app already uses it, the shortcut is `Alt+Shift+S`. You can pick another in [Settings](../settings/).

## What to type

- **A timer**: `25m`, `90s`, `1h30`, `10 min timer` or `set a timer for ten minutes`. The bar folds into the timer: see [Timers](../timers/).
- **A calculation**: `12*7`, `12 × 7`, `2^10`, `(1+2)*3`, `√16`, `80 + 20%` or `15% of 80`. The chip gives the answer, and Enter copies it. A comma works as the decimal point too, except before exactly three digits: `1,500` is fifteen hundred.
- **A conversion**: a number, a unit, then `in`, `to` or `en` and another unit: `5 km in mi`, `100 °F to °C`, `2 h in min`, `1 GB in MiB`. Lengths, weights, volumes, speeds, durations, data, temperatures and areas. The chip gives the answer, and Enter copies it with its unit.
- **Big type**: `large`, then anything: `large 12*7` shows 84 in big type on the island, `large what time is it` the time. Any other text shows as typed, big enough to read across a room. `big` works too. A click on it, Esc or a click elsewhere closes it.
- **An app**: its name as Start shows it, such as `Discord`, its first four letters or more, such as `disc`, or a verb and its name, such as `open spotify`, or `open the settings` for Windows' Settings. A missing accent is fine, and after a verb, a typo too.
- **A website**: `github.com`, `lemonde.fr/international`, or a whole address from `https://` or `http://`. Enter opens it in your browser. An app with that name comes first, as Battle.net does, and Tab gives the site.
- **A file or a folder**: its path, from a drive (`C:\Users`), from your folder (`~\Downloads`) or from a variable (`%APPDATA%`), quotes and all. The chip names it, such as `Open Downloads`, and Enter opens it: a folder in File Explorer, a document, a picture, music, a video or an archive in its app. Any other file, such as a program, a script or a shortcut, never runs: the chip says `Show`, and Enter shows it selected in its folder. Until Sumi has found the path, the chip shows `…` and Enter does nothing; one that isn't on this PC says so. Asking to open, show or go to a path, as `open C:\Users`, sends nothing anywhere: the chip asks you to type the path alone. A question about a path, as `how to empty %TEMP%`, goes to the assistant like any other.
- **A file or a folder by its name**: `f`, then words of its name, finds a file: `f report`, `f budget 2026`. `folder Projects` finds a folder, `file report` a file. Two files of one name each show their folder: `report.pdf · Documents`. Turn on **Search my files** in Settings, on the Command bar page, first: until then, `f report` says so, and Enter opens that page. The chip shows the best match, "Open report.pdf", and Tab the next four. Names match without capitals or accents, every word in any order. It looks in your Desktop, Documents, Downloads, Pictures, Music and Videos, and opens a file as a typed path does.
- **The time or the date**: `what time is it` or `what's the date`. The chip gives the answer, and Enter shows it in the island with the date.
- **The battery**: `battery` or `battery level`, or just its start, `bat`. The chip gives the level, where the power comes from and your connected devices, and Enter opens the batteries panel. See [Battery](../battery/).
- **The usage**: `cpu`, `gpu`, `ram` or `memory`, `disk`, `network`, or `usage`, `perf` or `system` for the processor and the memory. The chip gives the figure, such as `CPU 12 % · Memory 9.8 / 32 GB`, and Enter opens the usage and temperatures panel, live. See [Usage and temperatures](../temperatures/).
- **The temperatures**: `temperature`, `temp` or `heat`, or just their start, `tem` or `hea`. The chip gives each part, such as `GPU 57 °C · SSD 54 °C`, and Enter opens the same panel. See [Usage and temperatures](../temperatures/).
- **The weather**: `weather in Paris`, `weather Paris tomorrow`, or `weather` alone for the city you last asked for. The first time, the bar asks before anything is sent. See [Weather](../weather/).
- **The clipboard history**: `clipboard`, `clipboard history`, or in French `presse-papiers` or `historique`. Enter opens the list in the bar, as `Win+Alt+V` does. See [Clipboard history](../clipboard/).
- **The capture**: `capture`, `eyedropper`, `colour picker`, or in French `pipette`. Enter folds the bar into the capture, as `Win+Alt+C` does. See [Capture](../capture/).
- **Sumi's settings**: `settings` or `sumi settings`. Tab moves to Windows' Settings app. See [Settings](../settings/).
- **A page of Windows' Settings**: its name, alone or with `settings`: `bluetooth`, `wifi`, `sound settings`, `open display settings`, `night light`, `wallpaper`, `default apps`, `windows update`, and about forty more, in English or French. The chip reads `Settings · Bluetooth`, and Enter opens that page. An app with that name comes first, as Camera does, and so does an app the word names after `open` alone: `open keyboard` opens On-Screen Keyboard, `keyboard settings` the page. Tab gives the other. A word that means something else alone needs `settings`: `network` is the usage, `network settings` the page.
- **A question**: anything else goes to Claude. Name an assistant first to pick another: `ask chatgpt …`, `gemini …`, `perplexity …`, or `search …` for the search engine.

A word alone of three letters or more on its way to one of the bar's own words gives its answer: `bat` the batteries, `tem` the temperatures, `proc` the usage, `tim` the time, `dat` the date, `weat` the weather, `clip` the clipboard history, `cap` the capture. An app it also starts comes next on Tab.

Write as you speak: around a verb, `please`, `can you` or `hey Sumi` change nothing, and neither does punctuation. `can you open Spotify please?` opens Spotify. A word alone opens an app only when one app starts that way. If two do, such as `disco` for Discord and Disco Elysium, the chip asks Claude and Tab offers both. A verb said in the negative, such as `don't open Spotify`, is a question.

## The chip

The chip says what Enter will do, before you press it. It learns from your habits: see [Your habits](#your-habits).

- **Enter**, or a click on the chip, does what it says.
- **Tab** turns it to the next target, **Shift+Tab** to the previous one: the first guess, the apps that tied, Claude, ChatGPT, Gemini, Perplexity, then the search engine. So `notes` opens Notes, and one Tab asks Claude about notes instead.
- **Esc** closes the bar and gives the focus back to the window you were in. A click elsewhere or switching apps closes it too.
- **Ctrl+Enter** shows an app's or a path's file in its folder, in File Explorer: while Ctrl is held, the chip says so, `Folder · Discord`. An app from the Microsoft Store has no folder to show: its chip stays as it is. On anything else, Ctrl+Enter does what Enter does.
- **Ctrl+,** closes the bar and opens Sumi's settings.

## Everything it does

Press **Win+Alt+A** from anywhere, or type `?` on its own in the bar: it lists what it does, each with a line that does it, such as `25m` for a timer or `cpu` for the usage. Type to filter, **↑** and **↓** to choose. **Enter** opens what needs nothing more, such as the batteries or the capture. For the others, such as a timer or a question, it puts the line in the bar for you to change or send. **Esc** or **Win+Alt+A** again closes it.

## Your habits

The bar adapts to you as you use it:

- **What you pick comes first.** Pick the same target for a line twice, with Tab then Enter, and Enter goes straight to it the next time. `disco` then opens Disco Elysium if that's what you pick, not Discord.
- **The empty bar offers what you're likely to want.** Open the bar without typing and the chip offers what you use at this hour: Spotify in the evening, the weather in the morning. Tab turns to the next two, and typing replaces them.

Sumi learns by counting, with no AI: each line you typed, what Enter did with it, and the hours you use it. Recent uses count more, so a new habit takes over within days, and what you stop using fades away. The bar only reorders what it would offer anyway, and never keeps a question sent to an assistant, a sum or big type. What it learns stays on this PC, encrypted by Windows for your account. Turn off **Learn from your habits** in Settings, on the Command bar page, and it's all deleted: the same line then always gives the same chip.

## Where your question goes

Sumi doesn't answer. It opens the assistant with your question filled in, and you send it from there. Claude opens in its app when it's installed. ChatGPT, Gemini, Perplexity and the search engine open in your browser, and the chip says so.

After Enter, the island shows what opens for a moment. If nothing can open, it says so.

## Privacy

Sumi sends nothing of what you type, except a city to Open-Meteo once you allow the weather: see [Weather](../weather/). The list of apps is read from Start and stays in memory. A path is looked up on this PC as you type, never on a network drive. With **Search my files** on, Sumi keeps the names in your own folders in memory, never in a file, and drops them when you turn it off: see [Privacy](../privacy/). What you type is never saved, except the weather's last city and, while **Learn from your habits** is on, the lines whose answer the bar learns (see [Your habits](#your-habits)), and the line is cleared when the bar closes. Your question only leaves your PC through the app or site you picked, after Enter.

## Limits

- One thing per line: a timer, a calculation, a conversion, big type, an app, a website, a file or a folder, a Settings page, the time, the battery, the usage, the temperatures, the weather, the clipboard history, the capture, Sumi's settings or a question.
- The start of a word that could still become a question or one of the bar's own words, such as `what` or `time`, opens no app by itself. Type the full name: `whatsapp`.
- A network path, such as `\\server\share` or a mapped drive, isn't looked up: the chip says so, and Enter does nothing. A website needs a known ending, such as `.com` or `.fr`, or `https://` before it: `notes.md` stays a question.
- An app installed in the last few minutes may only show up the next time you open the bar.
- While the island is hidden in fullscreen, the shortcut does nothing.
