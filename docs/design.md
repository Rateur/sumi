# Design

How the island looks and behaves. If code and this page disagree, one of them has a bug.

This is the design for 1.0. What each release already does is in the [changelog](https://github.com/Rateur/sumi/blob/main/CHANGELOG.md).

## States

| State | Size | When |
|---|---|---|
| Idle | 132 × 34 px | Nothing happening. Shows the time, or the weather if chosen. |
| Hover | 152 × 36 px | Cursor on the island, after a short rest. Adds the date, or a timer's name. |
| Compact | Call 144, timer 112 (128 from an hour), music 200 × 34 px* | An activity runs: content on the left and right ends. |
| Peek | Music 300 × 56 px*, up to 3 s; a finished timer 300 × 56 px*, 6 s; plugging in 200 × 34 px*, 2 s, a device connecting, 3 s, and leaving, 2 s; a low battery 300 × 56 px*, 3 s; a part running hot 300 × 56 px*, 3 s; the weather 300 × 56 px*, 4 s | Something just happened: timer ended, charger, low battery, a device with a battery connecting, a part running hot, the weather asked in the command bar. A new song swells instead, see [Music](#music). The battery's are in [Battery](#battery), the hot one in [Temperatures](#temperatures), the weather's in [Weather](#weather). |
| Done | Timer 150 × 34 px* at least | A timer ended and waits for OK. |
| Expanded | Clock and timer 280 × 120 px*, music 360 × 192 px*, batteries 280 or 360 × 120 px*, 164 tall with a ring grown, usage and temperatures 360 px wide, 560 with both side by side, and 68 to 248 tall, panels up to 560 px wide | Click. Closes on Esc or a click elsewhere. Music shows the artwork, title and artist, the progress, previous, play or pause and next, then Windows' volume. The batteries open from the command bar or a battery peek, see [Battery](#battery), the usage and the temperatures from the command bar, and from the hot peek, see [Usage](#usage) and [Temperatures](#temperatures). |
| Bubble | 34 px circle | A second activity, or the time, 8 px right of the island. A click brings it to the island, or plays a song paused for a minute. |
| Privacy tag | 20 px circle, card 248 px wide | An app uses the microphone or the camera, or the microphone is muted. 6 px right of everything else; opens into a card under the cursor. |
| Hidden | — | A game, video or slideshow fills the island's screen. Comes back compact. |
| Tucked | Line 132 × 4 px, caught over 132 × 12 px | Swiped away in any direction, from the tray, while a window is moved, or by itself at rest. See [Tuck](#tuck). |
| Welcome | Greeting max(200, text + 80) × 56 px, shortcut row and right-click line text + 48 × 56 px | Once, at the first launch. |

The island sits 8 px below the top edge, centered on the chosen screen. Sizes are at 100 % scale and follow the display scale.

\* Provisional, not yet checked against the Figma frames.

## Who gets the island

When several things happen at once, the highest one takes the island, the next one the bubble, and the rest wait. Between equals, what is already shown keeps its place. A click on the bubble swaps it with the island, except over a call.

The time comes after everything that runs: it has the island when nothing runs, and the bubble when one thing does. Picked from the bubble, it keeps the island until the music ends. Otherwise it waits while two or more things run, and comes back when only one is left; a call on the island shows the time anyway.

1. Call
2. Timer that ended
3. Timer: the running one that ends first
4. Music
5. Other timers, running or paused, soonest end first
6. Time or weather
7. A song paused for a minute, which no longer runs

What was picked from the bubble comes right after a timer that ended. Timers go by their end rather than by what is shown, so the island always holds the next one to ring.

The weather asked in the bar shows over all of it for 4 s, as the bar's answers do. A battery peek shows over this order for a few seconds, and never covers a call or a timer's end peek. A low battery or a part running hot waits for them, and for the bar, an open panel, the welcome, fullscreen and while Windows says you're busy. Plugging in and a device connecting are dropped instead.

## Music

- Any player that Windows' media controls can see: Spotify, browsers, VLC and the rest. Two players at once take the island and the bubble.
- A player shows once it plays. Paused, it stays a minute, then the time comes back and the song moves to the bubble: its artwork dimmed under a play glyph, or the glyph alone. A click on the bubble plays it, and playing, it takes the island back. It leaves the bubble when its player goes. With its panel open, the minute counts from when the panel closes. A player that disappears for a moment between two songs is held for 2.5 s, so the island doesn't blink.
- A new song swells the island, unless Windows says you're busy. The title and artist are in the panel.
- The progress bar and the times are worked out from the last position Windows gave, so nothing is sent while a song plays. A live stream without a length has no bar.
- The bar can be dragged, in players that allow it. It thickens under the cursor, as on the iPhone, and stays where it is dropped until the player answers, 3 s at most. A drag that starts on the island keeps the cursor until the button is up, even past the island's edge.
- A drag on the bar ends without a seek if the panel closes or another song takes it.
- Under the controls, a second bar sets Windows' volume, the default output device's, drawn and moved as the progress bar, between a quiet and a loud speaker. A click on the quiet speaker mutes Windows or brings the sound back, as Windows' own volume flyout does. It takes the click over 24 px around its 16 px glyph. Muted, its wave becomes a cross, `M15 9l6 6m0-6l-6 6` on the speaker's 24 units, and the bar's fill dims to 50 %. Moving the bar brings the sound back. The bar follows the volume and the mute changed elsewhere and the default device while the panel is open, and listens to nothing once it closes. The arrows move it by 2 %, Page Up and Page Down by 10 %. Its row is there from the panel's first frame, 16 px tall at least, and the bar comes in once Windows gives the level, so nothing moves. When Windows' volume can't be read, the bar isn't there.
- A new song swells the island when it is on the island, and the bubble when it is in the bubble.
- The artwork reaches the island as data, never as a file. Its main color is read from a 16 px copy, and lightened until it shows on black.

## Timers

- Typed in the command bar: `25m`, `1h30`, `10 min pâtes`. Each one counts down to its end on the wall clock, worked out again at each second shown, so sleep or a change of daylight saving time never makes it drift.
- Compact: a 14 px amber ring empties at the left end, and the digits sit at the right end, m:ss under an hour, h:mm:ss above. No name, unless the cursor rests on it.
- A click opens the panel: the name, or "Timer", the digits, the end time in the clock's format, and two round buttons, pause or resume and cancel. "+1" beside the name says another timer runs.
- Paused, the ring and the digits freeze at half strength, without a blink, and the timer waits below the music, so a forgotten pause never takes the island back.
- Several timers: the island shows the one that ends first, the others wait, still counting. Without a label they are numbered: "Timer 2".
- At the end, the island swells and peeks for 6 s: the full ring, the name or "Time's up", the time since the end counting up ("+0:12"), a quiet +1 min and a white OK. It then folds into the done pill, ring, name and "+3:10", whose buttons show under the cursor.
- A click on the done pill, or OK, dismisses it, and so does `stop` in the bar. Esc and a click elsewhere don't: you may not have seen it yet. +1 min starts a minute under the same name. There is no Repeat button.
- A short, soft chime made by the app every 10 s for a minute, then silence, at Windows' volume. On by default; the settings turn it off, and the timer still peeks. The browser demo stays silent.
- While Windows says you're busy, a finished timer still peeks and rings: it is an alarm you set. In fullscreen only the chime plays; when the fullscreen app ends, the island drops back, swells once and shows the end.
- Timers live in memory only: quitting Sumi or restarting Windows clears them. Nothing a timer shows is written to disk.

## Microphone and camera

- Apple's rule: one dot, green while an app uses a camera, with or without the microphone, orange for the microphone alone. It sits in its own 20 px black disc, 6 px right of the island or the bubble, level with the island's top row. The disc splits off the shape beside it like a drop, as the bubble does from the island, and sinks back into it. The island itself never changes for it, so the music and the time keep their places.
- The microphone comes from Windows' audio sessions, counting only those that capture right now, since Teams and others keep theirs open after a call. The camera comes from Media Foundation's sensor activity. Both call back when something changes. The registry list behind Windows' privacy page isn't read: recent Windows 11 builds stopped updating it, and a crash leaves stale entries in it for months.
- A WebView2 process counts as the app that hosts it. Names come from the exe's description, "Discord" or "Google Chrome", and otherwise from its file name.
- Rest the cursor on the disc, as on the island, and it opens into a card, width first, as the island opens: a row per app with its icon, what it uses and for how long, four at most with the last counting the rest, then the buttons. A click opens it too. It stays where it opened while open, closes 300 ms after the cursor leaves, or on Esc or a click elsewhere, and closes before the disc sinks back into the island.
- The buttons follow what is in use: mute while an app uses the microphone or it is muted; a camera button while an app films, which brings that app forward, since Windows can't turn the camera off for every app without admin rights; and Windows' privacy settings. A click on an app brings it forward too: its window, or the Store app's frame around it, restored if it was minimized and shown again if it was in the tray. When no window comes forward, Windows' privacy page opens instead.
- Icons come from the exe, as raw pixels the page paints: no image encoder in the app.
- Mute is Windows' own mute of the default microphones and of every microphone an app is capturing from at that moment, never an idle one. It counts as on only when all of those are muted. Unmute turns back on only the ones Sumi muted, or all of them when Sumi muted none. While it's on, a crossed microphone stays in the disc, even when no app listens.
- Media Foundation is loaded at run time: Windows N editions ship without it, and Sumi must still start there, with the microphone alone.

## Battery

### The batteries panel

One ring per device, the PC first, then by kind (headset, speaker, controller, mouse, keyboard, other), then by name. Waking up or reconnecting never reshuffles the row, and levels never reorder it.

- **Opens** from the command bar's `battery`, whose Enter folds the bar into it, and from a click on any battery peek. Never from the idle island: its click stays the clock's panel, with no rings. It closes as every panel does. A PC without a battery shows its devices only; with none either, the bar says "This PC has no battery" and Enter does nothing.
- **Size**: 280 × 120 px* for 2 to 4 slots, 360 × 120 px* for 5. At most 5 slots: past that, the fifth is "+N", a white track and "+N" in 13 px 600, with no level. It is no button: its spoken name lists the others, and so does the bar's chip. A device at 20 % or less swaps in for the last one shown.
- **Rings**: slots min(72, (width − 40) / slots) px wide, centred. Each ring is 44 px with a 4 px stroke, its arc from 12 o'clock clockwise with round caps, its centre 48 px from the top. Inside, the device's glyph, 20 px, drawn white on 24 units with a 1.8 stroke. Under it, 6 px down, its level: "64 %", 13 px 600 white. No names under the rings: the glyph says what it is.
- **Colours** say the state, the number the level: green `#4ADE80`; red `#F87171` at 20 % or less on battery, even with energy saver on, since Windows turns it on by itself at 20 %; amber `#FBBF24` while energy saver is on above that, for the PC only. On mains, green. The track is the ring's colour at 25 %. While on mains the PC's ring wears the plug-in bolt at 12 o'clock, white at 70 % size on a black disc of radius 6.5. Devices never do: Windows doesn't say when they charge.
- **Seven glyphs**: laptop for the PC, headset, speaker, mouse, keyboard, controller, and a battery outline for the rest. Classic earbuds report as headphones and get the headset.
- **Without a level**: a connected headset, speaker or controller Windows gives no level for comes after the devices that have one, as its glyph inside a white track at 25 %, no arc, and "—" for its level. Its spoken name is "JBL Go 4, level unknown". Grown, its detail is its name and, below, "Windows doesn't report its battery", in white, on two lines at most.
- **One device**: the panel is its detail at once, laid out as the timer's panel: a 56 px ring 24 px from the left, its centre 60 px down, then 16 px further its lines in 13 px 500 white at 60 % and its level in Segoe UI Variable Display 40 px 600. The PC has three lines, centred 28, 60 and 92 px down: "This PC", with "· charging" on mains, "· low" at 20 % or less on battery, or "· energy saver"; its level; then "About 3 h 10 left", or on mains "Full in 50 min", rounded up to 10 min and shown after 2 min on mains, with "Plugged in" before that or when Windows gives no charge rate. A device has its name, cut with an ellipsis, and its level, centred on the ring at 44 and 76 px.
- **A click on a ring grows it** to that detail, the panel 164 px tall: the ring to 56 px, its centre 58 px down, its lines 2 px higher. Every device but that one sits in a small row of 28 px rings, 40 px apart, centred 132 px down, hidden ones included, with a gap where the grown one came from. A click on a small ring grows it instead. A second click on the grown ring, or Esc, goes back to the row; Esc again closes.
- **Growing**: the levels under the rings leave in 60 ms, opacity only. The height goes from 120 to 164 on `OPEN.height` (0.52 s, bounce 0.18), and the grown ring rides it. Rings that shrink move on 0.34 s without a bounce; those dropping to the small row drop at once and slide from 40 ms. The name and the level come in at 85 and 120 ms, the PC's third line at 155. At rest by about 760 ms. **Back**: after 60 ms, `OPEN.height` without a bounce; at rest by about 830. **From one grown ring to another**, the two would cross: they leave and come in as content does, and nothing else moves.
- **Opening**, ring after ring comes in as content does, its level a step later, and its arc fills from empty on a 0.6 s spring that never bounces: an overshoot would show a level the device doesn't have. A level that changes while the panel is open springs the same way.
- **Keyboard**: opened from the bar, the panel keeps the bar's focus. Left and Right walk the rings, the grown one first, Home and End go to the first and the last, Enter or Space grows one, Esc goes back, then closes and gives the focus back. Opened by a click, it takes no focus.
- **Spoken**: as it opens, every device, hidden ones too: "Batteries. This PC, 64 %, about 3 h 10 left. UGREEN headset, 80 %." Each ring is named by its line, with "charging, full in 50 min", "energy saver" and "low battery" when they apply.

### Peeks

- **Plugging in**: the music's compact shape, 200 × 34 px*, for 2 s. A white bolt draws itself in 180 ms at the left end, then the level comes in at the right end, "64 %", then a 25 × 12 px battery after it, outlined in white at 45 %, filled green to the level. Tucked by hand or by itself, the island comes out of the line for it, as it comes back, and tucks again as the peek ends, unless you did something meanwhile. While a window is moved, in fullscreen, while you're busy or over a call, it is dropped.
- **At 20 %**: a 300 × 56 px* peek for 3 s. A red `#F87171` battery outline filled to the level, then "20 %" and, below, "About 1 h 05 left" when Windows knows the time, otherwise "Low battery". Once per discharge: on the first reading at or under 20 %, or the 15 % or 10 % the settings pick, never only an exact match, since some PCs step by more than 1 %. Never above 20 %, where a ring turns red. Plugging in starts a new discharge. It waits, and shows once the island is free if you're still on battery. It brings a tucked island back.
- **A device connecting**, with the level Windows shows in its Bluetooth settings: the 200 × 34 px* compact for 3 s, its glyph at the left end, 14 px in, then at the right end its level, 14 px 600, and 6 px after it an 18 px ring with a 2.2 px stroke in the level's colour. Glyph at 50 ms, level at 85, ring at 120, its arc filling from there. No name: you just turned it on. Headsets, speakers, controllers and other devices only: a mouse or a keyboard reconnects each time it wakes, so it shows only its low peek. The same device doesn't peek again within 2 min, as a headset out of range for a moment; the time is kept in memory only. One that connects at 20 % or less shows the compact in red, and at the warning's level or less that counts as its low warning. A headset, a speaker or a controller Windows gives no level for still peeks once it has waited 5 s for one: its glyph, then its name at the right end, 13 px, cut with an ellipsis, with no level and no ring. It shows as plugging in does, out of the line and back.
- **A device leaving**: the same compact for 2 s, its glyph at the left end in white at 45 %, then at the right end "Disconnected", 13 px 500 white at 60 %. No ring: an empty one would read as a flat battery. Glyph at 50 ms, word at 85. Headsets, speakers and controllers only, never a mouse or a keyboard. It shares the connect peek's 2 min pause: back within it, the device says nothing, and it doesn't say it left twice; one that just connected may still say it left. It comes out of the line and back as the connect peek does, and is dropped in fullscreen, while you're busy and while a window is moved. Nothing as the PC goes to sleep or in the 30 s after it wakes, nor when Sumi quits. Its spoken label is "JBL Go 4 disconnected".
- **A device at 20 %**, or the settings' level: a 300 × 56 px* peek for 3 s, its ring at 32 px, red, with its glyph, then its level and, below, its name. Once per discharge, as for the PC.
- **A click on any battery peek** opens the batteries panel.
- **Nothing** on unplugging, a full charge or energy saver.
- Only a level read after a device connects counts: Windows keeps the last one of a device that left. Windows gives no level for many speakers, which report theirs only to their maker's app over a protocol of its own. A JBL speaker is asked for its own over Bluetooth LE as it connects, its peek waiting 10 s at most for the answer, as the panel opens, and every 15 min while connected. A mouse or a keyboard without one shows nothing. Phones and computers are left out: they show their own battery.
- Some levels Sumi reads itself, where Windows has none or a coarser one: Fast Pair earbuds, Xbox controllers on the Xbox adapter, and the Switch Pro, DualShock 4 and DualSense on Bluetooth. They show and peek as Windows' do, and go over Windows' own for the same device.
- The peeks move as a song's does; the bolt's stroke is new. **Reduced motion**: the content fades out in 120 ms, the shape and the rings change, the new content fades in over 120 ms; arcs are drawn at their level and the bolt is there at once. **Contrast theme**: the rings keep their own colours, as the dots do.
- The laptop's battery is read once at launch: without one, nothing is listened to. Then only Windows' events come: the supply, the level and energy saver, and for devices the connection and the level. Nothing is logged or stored.

## Usage

What Task Manager shows, read only when asked: the processor's busy share, from `GetSystemTimes`; the memory in use out of all there is, from `GlobalMemoryStatusEx`; the busiest graphics engine, each engine's use summed over the apps using it, as Task Manager does; the busiest drive's active time; and the busiest network link's throughput. The last three come from Windows' performance counters, asked by their English names. A graphics engine's use is Windows' own count of the time it ran: no card is asked anything, so a sleeping one stays asleep.

- **Words**: `cpu`, `processeur`, `processor`, `gpu`, `carte graphique`, `ram`, `mémoire`, `memory`, `disque`, `disk`, `réseau` and `network` on a line of their own give their part on the chip: "GPU 37 %". `perf`, `performance`, `performances`, `utilisation`, `usage`, `système` and `system` give the processor and the memory: "CPU 12 % · Memory 9.8 / 32 GB". Their start works from 4 letters, or 3 with an accent: `proc`, `netw`, `mém`. `cpu à 100 %` stays a question. Until Rust's sample comes, the chip is the word; a part that can't be read says so: "GPU · can't be read". Enter folds the bar into the panel, which keeps the focus, see [The panel](#the-panel).
- **Reading**: one sample over 0.5 s once a line asks for it, for the chip. While the panel is open, one a second on a thread of its own, which ends as the panel closes. Nothing runs at rest, and nothing is logged or stored.
- **Rows**, in the panel's left column: the processor, the memory, the graphics card, the disk and the network, without what can't be read. Glyphs: a chip with its pins, a memory stick with its contacts, the graphics card's board and fan, the drive's M.2 stick, and two arrows, up and down. Values: "12 %"; "9.8 / 32 GB", in GiB as Windows counts them, the total rounded; "1.2 Mbps", in kbps, Mbps or Gbps. A number under 10 keeps one decimal. The ring fills to the busy share, the memory in use, or the link's share of its speed.
- **Colour**: white `#FFFFFF`, its track at 25 %: a busy PC is no warning.
- **Live**: each second the values change in place, in tabular figures so they don't jitter, and each arc moves to its new level on the batteries' 0.6 s spring, at once. **Reduced motion**: the arcs jump to it.
- **Spoken**: once, as the panel opens, "Usage. CPU, 12 %. Memory, 9.8 / 32 GB. …", then the temperatures. The changes each second aren't read out.

## Temperatures

The graphics cards Windows has awake, then the NVMe drives, in Windows' order. Never the processor: reading it needs a kernel driver, which Sumi never installs.

### The panel

Two columns of gauges: the usage on the left, see [Usage](#usage), and the temperatures on the right, a row per part. A column without rows takes no room.

- **Opens** from the command bar's `temperature` or a usage word, whose Enter folds the bar into it, which keeps the focus, and from a click on the hot peek. With no temperature to read, `temperature`'s chip says "No temperature to read on this PC" and its Enter does nothing; a usage word's still opens the panel, with the usage alone. It closes as every panel does.
- **Size**: 360 px wide with one column, 560 with both, 24 px apart. 16 + n × 36 + 16 px tall for the taller column: 68, 104 and 140 px for 1 to 3 rows, 212 for 5, 248 for 6, the most a column shows.
- **Rows**: 36 px tall, 24 px in from the sides. A 28 px ring with a 4-unit stroke, the batteries' small one, its arc from 12 o'clock filled to the temperature's share of the line, around the part's glyph: a graphics card's board and fan, or an M.2 stick. 12 px after it the name, 13 px 500 white at 60 %, cut with an ellipsis; at the right end the temperature, "57 °C", 13 px 600 white.
- **Colours**: green `#4ADE80` under the line, red `#F87171` at it or above. The track is the ring's colour at 25 %.
- **Opening**: row after row comes in as content does, and each arc fills from empty on the batteries' 0.6 s spring, as its row arrives.
- **Spoken**: once Rust's read comes, the usage, then "Temperatures. NVIDIA GeForce RTX 4070 Laptop GPU, 57 °C. Samsung SSD 990 EVO Plus 1TB, 54 °C.", with "running hot" after a part at its line.
- **Keyboard**: opened from the bar, it keeps the bar's focus, as the batteries panel does: given back, the focus would count as a click elsewhere and close it at once. Esc closes it and gives the focus back. Opened by a click, it takes no focus.

### The hot peek

- **A part running hot**: a 300 × 56 px* peek for 3 s, as a device at 20 %: its ring at 32 px, full and red, with its glyph, then its temperature and, below, its name. Spoken "Running hot, NVIDIA GeForce RTX 4070 Laptop GPU, 92 °C".
- **When**: at or above its line on two reads in a row, 60 s apart; again only once the part has been 5 °C under it. The line is the part's own: a drive's warning temperature, a graphics card's when it gives one, otherwise 85 °C for a graphics card and 70 °C for a drive. The settings can pick 70, 80 or 90 °C instead, or turn the warning off.
- It waits as the low battery does, and brings a tucked island back. A click opens the panel.
- **Reading**: once as the bar or the panel opens, and every 60 s while the warning is on. That read is the one thing that runs at rest, by choice: no event says a part runs hot. Off, nothing runs. A graphics card is read only while Windows' device list has it in D0: a laptop's second card sleeps when unused, and a query could wake it. Only NVMe drives are read: a hard drive would spin up. Nothing is logged or stored.

## Weather

Asked in the command bar only: no weather at rest, no alert and nothing at launch. It waits for a yes. Sumi's only other network request is the check for updates.

- **Words**: `météo`, `meteo` or `weather` on a line of their own, with a city or not (`météo Lyon`, `météo à Lyon`, `weather in Paris`), ending with `demain` or `tomorrow` or not. A city is letters only, 4 words at most. `temps` is no weather word: alone, it gives the temperatures. The chip is worked out on the PC as you type: "Weather Paris", "Weather Paris tomorrow". These words come before an app's exact name, since Windows' own weather app is called "Weather"; Tab still offers it.
- **No city typed**: the city last found, kept across restarts. Before one, the chip reads "Weather · type a city" and Enter does nothing.
- **The yes**, on the first weather Enter, and again after "Forget the weather". Nothing is sent: the field becomes "Open-Meteo will get "Lyon" and your IP.", which can't be edited and takes the room the chip leaves, and the chip becomes "Allow ↵". A long city is cut with "…", never the end of the sentence; a screen reader hears it whole. Enter is yes. Esc is no: the bar closes, and nothing is sent or kept. No new shape and no buttons.
- **While Open-Meteo answers**, the bar folds into the launch shape, 200 × 34 px*, a cloud and "Weather Lyon".
- **Peek**: 300 × 56 px* for 4 s, which always shows: you just asked. A 28 px glyph 16 px from the left, drawn white on 24 units with a 1.6 stroke, then 12 px further two lines: "Lyon · 14° · Cloudy", or "Lyon tomorrow · Showers", in white, and under it, at 60 %, the low and the high, "9° / 17°". For today, when an hour still to come has a rain chance of 50 % or more, the second line is "Rain around 4 pm" instead. In the bottom right corner, 18 px in and on the second line's baseline, "Open-Meteo" in 11 px 500, white at 50 % (AA contrast): a click opens open-meteo.com. The rest of the peek takes no click and doesn't give under a press.
- **Six glyphs**: sun, moon (a clear sky at night, from `is_day`), cloud (fog too), rain, snow and storm. The chip and the launch shape show the cloud.
- **Errors**, for 2 s in the launch shape: "City not found", and "No connection", which 8 s without an answer counts as too.
- **Degrees**: Celsius, or Fahrenheit when the island's language has the US region (`en-US`).
- **Requests**: the city to `geocoding-api.open-meteo.com/v1/search` (one result, in the island's language), then its coordinates, never yours, to `api.open-meteo.com/v1/forecast`. Both with `cache: 'no-store'`, so WebView2 writes nothing to disk, `credentials: 'omit'` and `referrerPolicy: 'no-referrer'`. The CSP allows these two hosts and no other. There is no forecast cache.
- **Kept**: the yes and the city last found, sealed with DPAPI for the Windows user in the app's local data folder, as the clipboard history is. "Forget the weather" in the tray menu deletes them. Nothing goes to a log.
- The peek moves as a song's: glyph, first line, second line, then the credit. **Reduced motion** and **contrast theme**: as the battery's peeks.
- Weather data by [Open-Meteo](https://open-meteo.com), under [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/).

## Clipboard history

Opened with `Win+Alt+V` or from the command bar, after a yes. A copy never wakes the island: no peek, no sound, no dot.

- **Words**: `presse-papiers`, `presse`, `historique`, `copies`, `clipboard` or `clipboard history` on a line of their own, and `pres`, `histo`, `cop` or `clip` on their way. The chip reads "Clipboard ↵" with the clipboard mark, and Enter opens the list in place.
- **The yes**, at the first press, in the bar's own 480 × 44 px: no new shape and no buttons. The field shows "Clipboard history, encrypted on this PC." in 15 px 500, white, read-only. It fits beside the chip. A wider font cuts "Clipboard history" with "…", never the end. A screen reader hears it whole, then "Enter to allow, Esc to refuse." The chip reads "Allow ↵" with the clipboard mark. Enter is yes: the chip gives, and 110 ms later the sentence leaves and the list opens on what the clipboard holds now, over "What you copy will show here." in 13 px 500, white at 50 %. Esc is no: nothing is kept, and the next press asks again with "Turn on ↵". The yes is kept across restarts, until the tray's pause.
- **Shape**: 480 px wide, the bar's own. The list hangs under the bar's row, so nothing in the bar moves. 44 + n × 40 + 6 px tall for 1 to 5 rows: 90, 130, 170, 210, 250. Radius 28.
- **Rows**: 40 px tall, 6 px in from the sides, so 468 wide. The type's glyph in the bar's 16 px slot, 18 px from the panel's left, drawn on 16 units with a 1.5 stroke, white at 78 %: text, link, path, email or code. A colour has a 14 px swatch instead, ringed 1.5 px in white at 28 %. The line from 44 px, in 14 px 500 white, ending in "…": a link's domain without `www.`, then its path and query at 55 % and its trackers at 35 %; a colour's value; a path cut in the middle, `C:\Users\…\Sumi\rapport-0.9.pdf`; code's first line in 13 px Cascadia Mono, then "· 4 lines" at 55 %. Past 5 rows the list scrolls by whole rows (0.3 s, no bounce), and rows clip under the bar's row.
- **Types**, read from the text: a link is `http` or `https` with a host and no space; a colour is `#RGB`, `#RRGGBB`, `rgb()` or `hsl()`; a path is a file or a folder from a drive's root that Sumi finds on the PC, never a network path; an email address is plain ASCII; code is two lines or more shaped like code: a line that opens or closes a block, two statements, or indented lines with code's signs. Anything else is text.
- **Hint**: on a row with more than one action, the dim word for what Tab gives next, in 12 px 500, white at 45 %, 22 px from the panel's right end and at least 14 px after the line. On the selected row it sits 8 px before the chip, after a Tab key: 10 px 600 on 16 px, radius 4, white at 12 % with a 1 px ring at 16 %, its text at 70 %. As the selection moves, the hints of the row left and the row reached fade out in 80 ms, take their place, and fade in over 200 ms, so a hint never slides under the chip.
- **Field and count**: "Search clipboard history", and in the bar's chip place "12 items", then "2 of 12" while filtering, in 13 px 500, white at 45 %.
- **Highlight**: a 468 × 40 px pill, radius 20, white at 10 %, concentric with the 28 px corner 6 px in. On ↑ or ↓ the edge in the direction of travel leads (0.22 s, no bounce) and the other trails (0.34 s, no bounce), so it stretches to about 49 px and gathers, never bouncing.
- **Chip**: the bar's, 28 px tall, 6 px in from the highlight's right end, without a mark since the row has its glyph. It rides the leading edge, so it lands on the new row first. It says what Enter does now: "Paste ↵", or "Plain text ↵" while Shift is held; code's always says "Plain text ↵". Its label slides 4 px up or down as the selection moves or Shift turns it.
- **Tab** turns the selected row's action, and Shift+Tab back, Enter's own first. A link: "Paste", "Open", then "No trackers" when it has `utm_*`, `fbclid`, `gclid`, `mc_eid` or the like. A colour: the format it was copied in, then the next of "HEX", "RGB" and "HSL", each pasting that text. A path: "Paste", "Folder". An email address: "Paste", "Compose". On text and code, Tab does nothing. The chip gives sideways as the bar's does, and its label and the dim word slide in 4 px from the side Tab turns to, the word fading in over 200 ms. A colour's value rolls: the old one rises out 6 px in 90 ms, and 60 ms later the new one rises in from 6 px out of a 3 px blur in 200 ms. "No trackers" fades the trackers out in 160 ms, and they come back in 200 ms. A row left goes back to its first action.
- **Opening**: from the island on the panel's springs; from the bar, only the height opens, on the panel's height. Content comes in as everywhere, scaled from the panel's top centre so the rows pour down out of the bar: the field at 50 ms, the count at 85, the first row and the highlight at 120, the chip and row 2 at 155, rows 3 to 5 at 190, 225 and 260. The list never bounces.
- **Filter**: on the text, a colour in each format and the type's name in the island's language ("colour", "link", "folder", "email", "code"), capitals and accents aside. The selection goes back to the first row and the scroll to the top. Rows that go leave in place (`EXIT`, scale 0.94). Rows in sight before and after move 60 ms later (0.3 s, no bounce); the others fade out where they were or in where they land, from a 6 px blur at scale 0.97, 35 ms apart, four at most. The height follows (0.3 s, no bounce) both ways. With nothing left, "Nothing contains "xyz"" in 13 px 500, white at 50 %, in a 90 px panel; the highlight fades and the chip shrinks away.
- **Enter**: the chip gives, and 110 ms later the bar folds into the launch shape, 200 × 34 px, height first, with the type's glyph or the colour's swatch and "Pasted", "Pasted as plain text", "Pasted without trackers", or "Copied · Ctrl+V" when the app runs as administrator, for 1.2 s. Never what was pasted. Meanwhile Sumi puts the item on the clipboard, gives the focus back, waits up to 100 ms for that window and sends Ctrl+V. The item moves to the top. Only the newest one, while the clipboard still holds it, keeps the formatting it was copied with. A colour in another format, a link without its trackers and code go as plain text.
- **Open, Folder, Compose**: the bar folds the same way into the link's domain, the name of the folder that opens, or "New message", for 1.2 s. Sumi reads the item again, then opens the link in the browser, File Explorer on the folder with the file selected, or a new message to the address in the mail app. A file is never run, and no other scheme opens. If nothing opens, the shape says "Couldn't open" for 2 s. The list's order doesn't change.
- **Esc** folds the list back into what the island showed.
- **Kept**: text only (`CF_UNICODETEXT`), 100 items at most, the oldest going first, and no copy over 64 KB. Never kept: copies marked `ExcludeClipboardContentFromMonitorProcessing`, `CanIncludeInClipboardHistory` = 0 or `Clipboard Viewer Ignore`, and Sumi's own writes. The history is sealed with DPAPI for the Windows user, in the app's local data folder, and locking or sleep keeps it. The tray's pause forgets the yes and keeps the history; its clear deletes the file.
- While the list shows, the island stays out of screenshots and shared screens (`WDA_EXCLUDEFROMCAPTURE`).
- **Reduced motion**: shapes change at once, content fades out in 120 ms and the new content in over 120 ms, the highlight jumps, filtered rows crossfade, the chip neither gives nor slides, and nothing rolls. **Contrast theme**: the highlight, the chip and the Tab key are outlined, glyphs take the text colour, and swatches keep theirs.

## Capture

Opened with `Win+Alt+C`, or `Alt+Shift+C` when another app holds it, or from the command bar. It freezes the screen: a colour, a box of text or a QR code is copied from it.

- **Words**: `capture`, `capturer`, `pipette`, `eyedropper`, `color picker` or `colour picker` on a line of their own, and `cap`, `pip` or `eye` on their way. The chip reads "Capture ↵" with the loupe, and Enter folds the bar into the capture. `capture d'écran` stays a question: it asks for a screenshot.
- **The freeze**: one BitBlt of every monitor into RAM, then one borderless window per monitor shows its part as it was. No veil and no flash: the windows are shown transparent, painted, then made opaque. Clicks no longer reach apps, and the frame windows never take the focus. The island takes it, as the bar does, for Esc, the arrows and Shift, and gives it back to the window you were in when the capture ends. The island is raised over the frame, and leaves the frame and screen captures from the shortcut until the click, the release or Esc (`WDA_EXCLUDEFROMCAPTURE`, then one DWM frame before the BitBlt). The frame windows and the loupe are always excluded.
- **Monitors**: each window has its monitor's pixels and scale. The loupe's sizes are CSS px times the scale of the monitor under the cursor, and it reads the frame in physical pixels, so the pixel under the cursor is the one copied on every screen.
- **The pill**: 34 px tall, never taller, its width measured from its text. It opens on the peek's springs from the island, or on the bar's fold (height first, 60 ms delay). A 16 px swatch with a 1.5 px ring at 28 %, the HEX in 14 px 600 tabular figures at least 64 px wide, then "drag for text" in 13 px 500 at 60 %, which reads "text colour" while Shift is held: 10 px from the left, 16 from the right, 8 between, 247 px in French. The HEX changes on every move without rolling.
- **The loupe**: an ink disc centred on the hotspot, 55 px outer radius with a 5.5 px black rim and a 0 4 10 shadow at 35 %. The system cursor is hidden: the loupe is the cursor. Inside, 9 × 9 pixels of the frame at 11 px each, a 1 px grey grid at 22 %, and the picked pixel ringed white 1.5 px over black 3 px. The disc follows on [0.14, 0]; what it shows is always the hotspot's pixels. Moving, its rim stretches along the motion by up to 4 %, the pixels never. It grows from the pixel on [0.4, 0.25] and goes back into it on [0.36, 0]. The arrows move it 1 physical pixel.
- **Click**: the colour of the pixel under the loupe goes on the clipboard, in HEX or in the RGB or HSL the settings pick, and the result shows it so. **Shift+click**: of the 9 × 9, the pixel farthest from their commonest colour, the background, so a light app and a dark one both give the text's colour; a nearer one wins a tie.
- **Box**: a press that moves past Windows' drag rectangle (`SM_CXDRAG`) draws a box, and the cursor becomes a crosshair. A 1.5 px white line at 95 % under 1.5 px black dashes, 5 on and 4 off, radius 3, marching at 14 px/s; no fill and no veil. The pill shows the box glyph and "Release to read the area". On release the dashes stop and the outline fades in 160 ms.
- **Reading**: a box that holds a whole QR code, 4 px of slack, copies its content. Otherwise Windows' OCR (`Windows.Media.Ocr`) reads it in the first of the user's languages it knows, with 8 px of its background around it, since letters that touch the edge are misread, and doubled when that fits its limit, and the lines go on the clipboard. Words count when they hold a letter or a digit. Without an OCR language, nothing is copied.
- **Result**, on the other-change springs, for 3 s: "#1E90FF · Colour copied", "Text copied · 42 words" ("1 word"), "Link copied · example.com", "QR code copied", or "No text found", "No OCR language installed" and "Couldn't copy" when nothing was copied. The frame fades out from 60 ms over 160 ms. When something was copied, the welcome's bead splits off the pill, and a colour fills it inside a 5.5 px ink rim once its centre is 2 px past the pill, over the next 10 px; text leaves it black. After 3 s it is drawn back up on the merge spring as the pill folds on the peek's out springs. The bar or the clipboard history opened during those 3 s replaces the result at once.
- **Esc**, or the shortcut again: the loupe goes back into the pixel, the frame fades out from 0 ms over 160 ms, and the island goes back to what it showed. Nothing is copied. The island losing the focus cancels too.
- **Kept**: what is copied goes on the clipboard as Sumi's own write, and into the clipboard history while it is on. The frame and the box's copy live in RAM only and are freed as the capture ends. Nothing runs before the shortcut: a thread lives from the press until the last window is gone. A press while the last capture fades out waits for it.
- **Reduced motion**: the loupe sits exactly on the hotspot, fades in and out in 120 ms and doesn't stretch, the dashes don't march, and there is no bead: the result shows the swatch before its text. **Contrast theme**: no goo and no bead, and the swatch keeps its colour.

## Input

Clicks outside the island reach the window underneath. The island never takes focus, except while the command bar or its menu is open, so a game or a call keeps it.

A right-click on the island opens the tray icon's menu at the cursor, "Settings" first. Over the bar, an open panel or the capture, it does nothing.

Without focus, the island never receives Esc or a click elsewhere. While it is expanded, it watches for them instead and closes, and they still reach the app they were meant for. Switching apps closes it too. A finished timer stays through both.

Known limits: with touch or a pen, the first tap on the island reaches the app underneath and the second one opens it. While an elevated app such as Task Manager has focus, Windows hides Esc and clicks from Sumi, so only switching apps closes the panel.

| Shortcut | Action |
|---|---|
| `Win+Alt+S` | Open or close the command bar |
| `Win+Alt+V` | Open or close the clipboard history |
| `Win+Alt+C` | Start or cancel the capture |
| `Win+Alt+A` | Open or close the list of what the bar does |
| `Enter`, or a click on the chip | Run what the chip shows |
| `Ctrl+Enter` | Show an app's or a path's file in its folder; while Ctrl is held, the chip says "Folder · Discord", but not for a Store app, which has no folder. Elsewhere, as `Enter` |
| `Tab` / `Shift+Tab` | Next / previous target |
| `Ctrl+,` | Open Sumi's settings, from the bar or a panel it opened |
| `?` on its own | List what the bar does |
| `Esc` | Close |

In the command bar, `large` or `grand` then a line shows its answer in big type, see below; a sum or a conversion read whole, as `12*7`, `15% of 80` or `5 km in mi`, gives its answer on the chip, five significant digits for a conversion and twelve for a sum, and Enter copies it, without the thousands' spaces, as the island says "Copied 84" for 1.2 s; `25m`, `90s` or `1h30` is a timer, an app's name opens it, a website such as `github.com` or a whole `https://` address opens in the browser, after an app of that name, a path such as `C:\Users`, `~\Downloads` or `%APPDATA%`, once Rust has found it on this PC, opens its folder in File Explorer or, for a document, a picture, music, a video or an archive, its file in its app, and any other file is only shown selected, its chip saying "Show"; until Rust answers, the chip says "…" and Enter does nothing, then "Not on this PC" if it isn't there, and a path goes to an assistant only through Tab, nor does a network path (`\\server\share` or `//server/share`), whose chip says "Network path, not looked up", nor a path after words that open, show or go to it, whose chip says "Type the path alone", a page of Windows' Settings by its name, such as `bluetooth` or `sound settings`, opens it, its chip saying "Settings · Bluetooth" with the settings' sliders, after an app of that name, or an app the word names after `open` alone, and after the bar's own words, a word that means something else alone, as `network`, only with `settings`, `f` then words finds a file by its name, `folder` a folder, while Settings › Command bar › Search my files is on, its chip the best match and Tab the next four, two of one name each followed by its folder, "report.pdf · Documents", "No file "zzz"" for `f` with nothing found and a question for the words, "…" until Rust's index answers, and with it off `f report` reads "Turn on file search", whose Enter opens that page, `what time is it` shows the time, `battery` gives the batteries on the chip and opens their panel, `temperature` gives the temperatures and `cpu` or `usage` the usage, and both open their panel, see [Usage](#usage) and [Temperatures](#temperatures), `weather in Paris` asks Open-Meteo after a yes, see [Weather](#weather), `clipboard` opens the clipboard history, see [Clipboard history](#clipboard-history), `capture` starts the capture, see [Capture](#capture), `settings`, `réglages` or `paramètres`, alone or with Sumi's name, opens Sumi's settings window, before Windows' Settings app on Tab, and anything else is a question. A word alone of three letters or more that starts the bar's own words of one kind gives that answer: `bat` and `autono` the batteries, `tem`, `hea` and `chal` the temperatures, `proc` and `mém` the usage, `heu` and `tim` the time, `dat` the date, `mét` and `weat` the weather, `pres` and `clip` the clipboard history, `cap` and `pip` the capture. An app it also starts comes next on Tab. The line is read without punctuation, politeness counts only around a verb, and verbs in any form (`ouvre`, `ouvrir`, `lance`, `open`) count as one. One word of four letters or more opens the one app whose name, or a word in it, starts that way: `disc` opens Discord, but never while the word could still become one of the bar's own words or a question. When in doubt, the line is a question: a tie between apps or a verb in the negative opens nothing. The chip says what Enter will do, and Tab turns it to the next target: the apps that tied, each with its icon, the default assistant, the other assistants, then the search engine. On an empty line, the chip offers what you usually use at this hour, and Tab the next two; until the bar has learned anything, there's no chip and Enter does nothing. While an IME composes, Enter, Tab and Esc are its own.

Big type opens as a panel: the answer alone in white, 600 in the display face, 72 px on an 80 px line, 48 px in from each side, 132 px tall and as wide as its text, from 280 to 960 px. Wider text gets smaller type, the whole pixel below what fits, down to 28 px, then an ellipsis. It keeps the focus, as a panel opened from the bar does, and a click on it, Esc or a click elsewhere closes it. A screen reader hears it.

`Win+Alt+A`, or `?` on its own in the bar, opens the list of what the bar does, in the clipboard history's shape and rows: 480 px wide, the bar's row, then 40 px rows, five in sight, the highlight and the chip that rides it, with the same opening, filtering and scrolling. The field says "Search actions", and in the chip's place "17 actions", then "1 of 17" while filtering. Each row has the action's mark in the bar's 16 px slot, its name in 14 px 500 white from 44 px, then, 8 px on, the line that does it in 13 px Cascadia Mono, white at 55 %. The chip says "Open" on an action that needs nothing more, which Enter runs as if typed, and "Try" on the others, whose line Enter puts in the bar, the caret at its end. A line the rules don't read as its action, such as `pause` with no timer running, isn't listed. The app's line is the one you open most, or the first app's name. Esc, or Win+Alt+A again, closes the bar.

The field takes the bar's width up to 12 px before the chip, which springs to its label, 300 px at most whatever it says; a screen reader hears a cut label whole. A click on the chip does what Enter does, and the field keeps the focus. Under the cursor the chip goes from white at 14 % to 20 % in 0.2 s; it gives under the press as under Enter, and the bar folds into the answer 110 ms after the release. A double click counts once, so it never says a yes.

The shortcut brings the bar to the front with the focus. Esc gives the focus back to the window you were in; a click elsewhere or switching apps closes the bar too. Before an app or a site opens, the bar lets go of the focus, so what opens comes to the front. While the island is hidden in fullscreen, the shortcut does nothing.

If another app already holds `Win+Alt+S`, Sumi takes `Alt+Shift+S`. If both are taken, the bar has no shortcut, and nothing pops up to say so. The settings window sets another one, for the clipboard history, the capture and the list of actions too; a shortcut picked there comes first, and if another app takes it before Sumi starts, Sumi falls back to its own. `Ctrl+Alt+S` is left alone, since some keyboards type a letter with AltGr+S, and so is `Ctrl+Shift+S`, Save As. So are `Alt+Space` (Windows and PowerToys Run) and `Ctrl+Alt+Space` (Claude's quick entry). The clipboard history takes `Win+Alt+V`, or `Alt+Shift+V` the same way; `Win+V` is Windows' own. The capture takes `Win+Alt+C`, or `Alt+Shift+C`; `Win+Shift+C` is PowerToys' colour picker. The list of actions takes `Win+Alt+A`, or `Alt+Shift+A`; `Win+Alt+K` is Windows' microphone mute in calls, and `Ctrl+K` belongs to browsers and most apps.

## Staying out of the way

- Only the drawn shape takes the mouse. The rest of the window, and the 8 px above the island, belong to the app underneath.
- A drag that starts elsewhere, such as a tab, a text selection or a window, passes over the island. It wakes up once every button is up.
- It grows only after the cursor rests on it for the Windows hover time, and shrinks 300 ms after the cursor leaves. A click opens it at once.
- It stays above your windows, with no button in the taskbar.
- It is put on top once and never pushed back up, so menus, tooltips, Start and Alt+Tab can cover it. Only the capture raises it again, over its frozen screen. Moving it never takes focus.
- It hides while a window fills its screen, or while Windows reports a fullscreen game or a presentation: it slides up off the screen, then its window hides, so nothing sits over the game. A click on another screen or on the desktop, Alt+Tab and Task View keep it hidden. It comes back without taking focus.
- It sits on the screen the settings pick, the main one by default. Moving to another, it slides up off its screen, its window moves while hidden, and it drops on the new one, as for fullscreen; with reduced motion, it disappears and appears. When that screen is unplugged, Windows moves the window and the island centres on the main screen at once, with no slide. It goes back with the slide when the screen returns.
- With **Hide from screen sharing** on in the settings, it stays out of screen shares, recordings and screenshots (`WDA_EXCLUDEFROMCAPTURE`). The clipboard history's list and the capture leave that as they found it.
- While Windows says you're busy, such as a fullscreen app on another screen, news changes in place with no peek, and a new song doesn't swell. A call still peeks.
- It sits under the top of the work area, so a taskbar at the top pushes it down. It checks once a second.
- It tucks into a 4 px line under the top edge: when you swipe it away, by itself at rest when it shows only the time or a running timer, and while a window is moved on its screen, so Snap layouts has the top. See [Tuck](#tuck).
- A frozen Sumi never leaves a "Not responding" copy at the top of the screen.

## Motion

- **Shapes are springs, never fades.** Width and height spring on their own: opening leads with the width, closing with the height. Growing overshoots a little, shrinking never does. A moving shape stretches with its speed, by 4 % at most.
- **Content comes in from a blur** a beat after the shape starts, piece after piece, and leaves faster than it came, without one: a growing blur stalls the GPU. A piece that stays, such as the time, the artwork or the equalizer, moves to its new place instead of fading. Only the digits that change roll over.
- **Press** and the island gives a little; release and it opens with that speed. A new activity, a song change or a finished timer swell it for a moment.
- **The bubble** splits off like a drop, joined to the island until they part, and merges back the same way.
- **In fullscreen** the content leaves and the island slides up off the screen. It drops back down when the game or video ends.
- **Tucking**, the island closes into a drop that the top edge draws in from the side it was swiped, and comes back as a bead that falls from the line. An open panel's ink drains up into the edge instead. See [Tuck](#tuck).
- **Every start** the island drops in from above the screen the same way (from −66 px, a 0.5 s spring with 0.2 bounce), on the first frame after the fonts are ready, and its content comes in 60 % of the way down. It doesn't drop while something is fullscreen: it comes back with the return drop.
- **Reduced motion** turned on in Windows: shapes change at once and the content crossfades. No blur, stretch, roll, press or goo.
- **At rest nothing runs**: no animation frame, no filter, no message to Rust. The clock wakes once a minute, a timer once a second while the island shows it and otherwise only for its end and its chimes, and the equalizer moves only while music plays and the island is visible. Tucked, nothing runs but the clock and a timer's end; the wait before it tucks itself is one timeout. One exception, by choice: while the overheating warning is on, Rust reads the temperatures every 60 s, see [Temperatures](#temperatures). The usage is read each second only while its panel is open.
- **The first hover is as smooth as the next ones**: a hidden copy of each text size is laid out at launch, so the fonts are ready before they are needed.
- **The website moves the same way.** Its islands use CSS curves worked out at build time from the app's own springs and timings (`src/lib/curves.ts`), so a change to one changes the other.
- **The website's settings** are the app's own window, built by `npm run showcase` and live in the page: at its 880 × 600 on a slice of the painting, 8 px corners and a soft ink shadow, scaled down to a narrower page and never up, in the visitor's light or dark. Its choices stay in the page.
- **The website's grounds** are never pure: paper, `#F4F1EA`, with the fibres and the tooth of a sheet of washi, faint enough to be found only by looking, and a warm dark, `#1A1815`, flat. The dark goes where the island plays on the painting, which then lights up like a screen, and at the end. Where the island lies on the page itself, the page is paper: on the dark, its black would vanish. The header keeps its edge on both with a 1 px ring of paper at 20 %.
- **The website's ink water** has no edge: it runs 45 % of the window's height over the section above and the one below, thinning out as it goes, and lets clicks through. It blends by difference, so its ink is black on paper, light on the dark, and turns the words it crosses.
- **From the home page to the docs and back**, the header's island stays and stretches to its next width in 280 ms while the page behind fades. The browser does it alone. With reduced motion, or in a browser that can't, the page just changes.
- **The website's ink** answers a few gestures, with transforms and opacity only, and leaves nothing running. Under the cursor, the logo's drop stretches, lets go and falls to the bottom of the bar, and another swells in its place. Pressing Download spreads diluted ink from the point pressed, 6 to 8 % ink and 15 % at its wet edge, over 640 ms as the square root of time, the way a drop wicks into paper. Let go, it dries in 520 ms, or in 160 ms when the touch turns into a scroll. Copy in the docs drops a bead 23 px from the button on the bubble's split spring, and draws it back on merge after 1.5 s. Its "Copied" pill comes in on the content's timing, without the blur. A brush stroke draws under the footer's links and the docs' previous and next in 300 ms. On a touch screen, a tap drops ink in the ink water, which then moves for 4 s. Selected text is paper on ink. With reduced motion, Download shows a still tone, the pill fades in 120 ms, and the stroke shows at once.
- **The docs' search is the command bar.** Ctrl+K or the search button opens the header's island into the bar on the app's springs, 480 px wide and 16 px in from a narrow screen's sides. As you type, Pagefind's results pour out under it as the list of actions does, its own results in its own order, in rows of 56 px: the page and its section, then the words found in bold. Up to 3 sections a page, as Pagefind's own list keeps them, and as many whole rows as the screen's height holds, the rest scrolling. ↑ and ↓ run the highlight, the "Open ↵" chip rides it, and Enter opens the page at its section, Ctrl+Enter in a new tab. Opened again on the same words, it shows the same rows and the same choice. Esc, Tab or a click elsewhere folds the bar back into the island; that click opens nothing under it. With nothing found, "Nothing contains "xyz"". Win+Alt+S opens it too, shown nowhere: where Sumi runs, its own bar answers first. Pagefind loads on the first open, never with the page. With reduced motion, the bar changes at once and its content fades in over 120 ms.

## At rest, measured

Memory and frames were measured on 22 November 2026, with Sumi 0.9 as released, on an i5-9300HF laptop with a GTX 1650 and a 60 Hz screen, Windows 11 and WebView2 157. The processor and the wake-ups were measured on 6 December 2026, with Sumi 0.10.2, on an i9-14900HX laptop with Windows 11 and WebView2 158.

- **How**: a release build starts with its own data folder. From 1 min after launch, the memory of each of its processes is read every 30 s for 10 min, and the median of the last 5 min is kept. Then the island is driven over the DevTools protocol: 6 rounds of hover, leave, open, close and a battery peek, each after 15 s of rest. A frame is missed when two animation frames are more than one refresh apart. Each variant runs twice, the shipped one first and last. For the processor and the wake-ups, release builds run under their own identifier, never shown, with no tray icon and no shortcuts. After 30 s of warm-up, each process's processor time and each thread's wake-ups, its context switches, are read before and after 90 s at rest. The PC was in use meanwhile, so the processor time is noisy. The counts are steady. The counts while hidden and with the screen off come from builds that force that state.

| | Shipped | Asked for less memory after 10 s at rest |
|---|---|---|
| Private memory, all processes | 200 MB | 172 MB |
| Task Manager's Memory column | 101 MB | 45 MB |
| GPU memory | 34 MB | 16 MB |
| Missed frames, round after 10 min at rest | 1, 0 | 3, 3 |

- The GPU process holds half of the private memory, 96 MB, which the driver mostly sets aside without using. The page itself is one layer and 2 MB of JavaScript.
- **Sumi keeps the memory.** Asked for less, with WebView2's `MemoryUsageTargetLevel` set to `Low`, the memory comes back only as the island next moves, and the round after a long rest misses 3 frames. The first action after a rest misses none. Hiding the webview frees its GPU memory too, and its first blurs after it comes back stall 50 to 90 ms.
- **The equalizer**: while music plays without artwork, its bounce draws 60 frames a second and costs WebView2 0.11 to 0.17 s of CPU a second, mostly in the GPU process. When the music is paused, or the island tucked or hidden, the equalizer stops, and the island costs under 3 ms a second, as with no music.
- One stall of 170 to 200 ms came in a later round of each variant. It is the PC's own noise and isn't counted above.
- **The processor**: at rest, sumi.exe and its six WebView2 processes together use about 0.38 % of one core.
- **Wake-ups**: at rest, Sumi's main thread wakes up 9 to 23 times a minute, down from more than 500 before 0.10.2. The once-a-second check of the island's place no longer asks the main thread. The cursor's poll rests while a game hides the island, 279 wake-ups a minute instead of 2,040, and while the screen is off, 309 instead of about 3,200.

## Tuck

The island tucks into a line under the top edge, out of the way of tabs and title bars, and comes back when something needs it.

| | |
|---|---|
| Line | 132 × 4 px, centred, flush with the top edge, whatever it tucked from. Square on top, 2 px radius below. Its bottom row is white at 20 % over the black, which sets it apart from a dark title bar. No shadow. |
| Hit area | 132 × 12 px from the top edge, while tucked only. Everything else lets the cursor through. |
| Tuck | A swipe, in any direction. Rest the cursor on the island for the Windows hover time, then scroll or swipe the touchpad: `deltaX` or `deltaY` summed over 200 ms past ±40. One wheel notch does it; a scroll before the rest does nothing. Or press the island and drag it out of an 8 px square: it follows with resistance, up to 24 px, and tucks from that side on release; released back inside, it springs back to its place, and a press that stays inside is a click. The open panel tucks the same way, from anywhere on it but the progress bar, where a drag seeks, and the volume bar; its buttons still take a click. A left click on the tray icon, or its menu's "Tuck the island", does it too. |
| Come back | Rest on the line for the hover time, click it, scroll down on it (+40 within 200 ms), or press on it and pull 12 px down. A left click on the tray icon or its menu's "Bring the island back", the command bar's shortcut (the bar opens from the line) and a kind that stays, below, as it arrives. It comes back to what it would show then, never to the hover view. |
| Window moves | While a window is moved or resized on the island's screen, once the cursor has gone past Windows' drag distance, the island tucks so Snap layouts has the top. It comes back when the move ends, unless it was tucked already. |

A cursor the scroll left on the line has to leave it once before a rest there brings the island back. While the microphone or camera dot shows, the island doesn't tuck.

### Tucks itself

What the island and its bubble show decides whether it stays or tucks itself after 10 s at rest: no cursor on it, nothing open, no welcome playing. A click elsewhere while it waits, or the one that closes its panel, makes that 1 s. After you bring it back by hand, the count starts again once the cursor leaves. A swipe still tucks any of them, except beside the microphone and camera dot. For the music, a running timer and the time alone, the settings pick "Stays visible" or "Tucks itself away", and what stays brings the island back as it arrives; the table gives the defaults.

| Shows | At rest |
|---|---|
| Microphone or camera dot | Stays, and brings it back |
| Call | Stays, and brings it back |
| Command bar or its answer, the weather's peek included | Stays, and brings it back |
| Welcome | Stays, and brings it back |
| A timer's end peek or done pill | Stays, and brings it back |
| Low battery, the PC's or a device's, or a part running hot | Stays, and brings it back |
| Plugging in, or a device connecting | Comes out for its peek, then tucks again, unless you did something meanwhile. Not while a window is moved. |
| Music, playing or paused for less than a minute | Stays, and brings it back |
| A song paused for a minute, in the bubble | Tucks itself, as the time does. Playing again brings it back. |
| Running timer | Tucks itself. Its end brings it back. |
| Time alone | Tucks itself |

With a bubble, both must tuck for the island to tuck. While Windows says you're busy, only a call and a timer's end bring it back. In fullscreen nothing does: what came meanwhile brings it back once the island shows.

### Motion

The island closes into a drop that the edge draws in, and the ink spreads along the edge. It comes back as the welcome's bead, mirrored: the line beads a drop, which falls and opens into the island. Times in ms:

| ms | Tuck |
|---|---|
| 0 | The content leaves. Goo from σ 0 to 7 in 80 ms. Ink 24 px wide comes down from above the edge to the line's bottom (0.36 s, no bounce). |
| 60 | The island closes into a 34 px drop (0.3 s, no bounce). A bubble merges back into it meanwhile. |
| 180 | The drop is drawn up, its top to 50 px above its place, 16 × 40 px (0.36 s). |
| 300 | The ink spreads along the edge to 132 px (0.4 s, no bounce). |
| about 350 | The drop is inside the line: it goes, and the goo fades out in 120 ms. |
| about 630 | The line is drawn, and its lighter row fades in over 120 ms. At rest by about 900. |

| ms | Return |
|---|---|
| 0 | Goo σ 5 at once. A bead of radius 8, its centre 8 px inside the line's bottom, falls: its top to 8 px under the edge (0.5 s, bounce 0.3), 34 px wide and tall (0.4 s, bounce 0.25). The line gathers to 40 px; its lighter row fades out in 60 ms. |
| 120 | The edge lets go: the ink goes back above the edge. |
| 260 | The drop opens into the island as the panel does, and the content comes in. At rest by about 880, 1030 for the music. |

**From each side.** A wheel swipe first pushes the island that way (240 px/s, with the press's release spring). Up is the tuck above. Left or right, it slides 40 px that way (0.36 s, no bounce), leaning with its speed, its top ahead, 10° at most: the neck forms off-centre and the drop is drawn up on a curve, then the ink spreads back to the centred line. Down, it first stretches 14 px longer and thinner like a rubber band (0.3 s), and every beat after comes 100 ms later, so it snaps up into the same neck.

**From an open panel.** Its ink drains up into the edge, as into a nib, without closing into a drop first. The content leaves and the ink comes down as above. At 60 ms the panel pulls in toward the top centre: its corners round first, into a bell that hangs from the neck (0.3 s, no bounce), and its sides pull in to 16 px (0.3 s, no bounce) faster than its bottom rises to 40 px tall (0.34 s, no bounce). At 140 the body drains up through the neck, its top to 50 px above its place (0.36 s), while the ink spreads along the edge to 132 px (0.4 s, no bounce). It is inside the line by about 350, the line is drawn by about 480, and it is at rest by about 750. Sideways and down it moves as the island does, but anything taller than the drop, a panel first, leans less, so its bottom trails no more than the drop's.

The ink runs 40 px above the screen's edge, so the goo keeps a full meniscus there. The shadow fades with how much of the island is still below the line. Called back mid-tuck, every spring heads back from where it is. With reduced motion, and in a contrast theme, the island and the line crossfade in 120 ms each way and nothing travels; in a contrast theme the line is outlined.

## Tray icon

Sumi's logo in the notification area, drawn at the taskbar's small icon size (16 px at 100 %, 20 at 125 %, 24 at 150 %, 32 at 200 %) so it stays sharp, and drawn again when the scale changes. It is the app icon's tile, with the mark 1.2 times larger so it still reads at 16 px. The bar's edges sit on whole pixels. The tile is opaque, so the icon is the same on a light or a dark taskbar.

| The island has | Corner | Tooltip |
|---|---|---|
| An app using the camera | Green dot `#4ADE80` | Sumi · camera: Zoom |
| An app using the microphone | Orange dot `#FB923C` | Sumi · microphone: Discord |
| Music playing | Three bars of the mark's colour, as the equalizer stands | Sumi · title – artist |
| Nothing of these | None | Sumi · the command bar's shortcut |

The first row that applies wins, as on the island: green over orange, any dot over the music. A paused song shows nothing here. The corner sits around the tile's corner arc, as the island's disc holds its dot: a ring of the tile, as wide as the icon over 16, all around it. With several apps on the device, the tooltip names the first and counts the others. It is cut to the 127 characters Windows keeps.

A left click tucks the island or brings it back; a right click, on the icon or on the island, opens the menu: "Settings", "Tuck the island" or "Bring the island back", then "Pause clipboard history" while the history is on and "Clear clipboard history" while one is kept, "Forget the weather" while its yes is kept, then "Quit Sumi", in the island's language. The icon and its tooltip change only when what they show changes.

## Welcome

Once, at the first launch after install or after an upgrade from 0.5, the island says hello, shows the command bar's shortcut, then says where the settings are. Nothing waits for a click and nothing takes focus. Times are in ms from the start of the drop:

| ms | Beat |
|---|---|
| 0 | The empty island drops in. |
| 140 | An ink bead, the logo's drop, splits off the pill's bottom from inside, as the bubble does (goo σ 7). It hangs with a 15.5 px radius, its centre 21 px under the pill, for about 0.6 s. |
| 700 | The bead is drawn back up while the island opens, as the panel does, to "Bonjour" or "Hello": Segoe UI Variable Display, 600, 24 px. |
| 1700 | The island widens to the shortcut: "Barre de commande" or "Command bar" (14 px, 500, 60 % white), then flat keycaps (13 px, 600, 26 px tall, radius 7, 12 % white with a 16 % white line). The keys are the ones Sumi registered; on a French keyboard Shift is "Maj". |
| 4100 | The island changes to the right-click line: "Clic droit sur l'île pour les réglages." or "Right-click the island for its settings.", in the shortcut caption's style. |
| 6500 | The island folds, as the panel closes, to the time, or to the music or the timer already there. At rest by about 7.2 s. |

Without a shortcut there is no shortcut beat: the right-click comes at 1700, and it folds at 4100. It counts as seen once its first line has shown for a second, or after a click on the island, which folds at once. It plays only while the island is shown: in fullscreen or while Windows says you're busy, it waits, and it stops and plays again later if that happens midway. A cursor resting on it holds the last line until 300 ms after it leaves; the bar's shortcut ends it and opens the bar; a new activity ends it and takes the island, and so does a timer that ends. A screen reader hears it once, with the real shortcut and the right-click. The shortcut also stays in the tray icon's tooltip, while nothing else is going on.

After an update to another release, by the first two numbers of the version, the welcome plays again with one line in place of the shortcut and the right-click: "New in Sumi 0.13: click to see." or "Nouveau dans Sumi 0.13 : cliquez pour voir.", in the caption's style, from 1700 for two beats, so it folds at 6500. A click on the island meanwhile opens the settings window on What's new and counts as seen. A screen reader hears that line once. A first launch after install plays the welcome above instead.

With reduced motion, the island fades in where it is, already the logo, and each later beat fades the content out in the old shape, changes the shape, and fades the new content in. In a contrast theme there is no bead.

## Updates

- **Asked**: at launch and as the settings open, at most once a day, while **Check every day** is on, which it is from the start; and whenever the user asks, from `updates` or `mises à jour` in the bar, its list of actions, or **Check now** in Settings › About. Rust asks GitHub for `releases/latest/download/latest.json`, 15 s at most, and nothing runs between two asks.
- **Told**: a newer version is said once, as the welcome's news line, in its shape and words' place: "Sumi 0.15 is here: click to install." It plays only when nothing else has the island: shown, no bar, panel, capture, call or timer. Tucked, the island comes back for it, except while a window is moved. Otherwise it waits for the next ask; Settings › About and the bar still offer it.
- **Installing**: a click on the line, or **Install** in Settings, folds the island into the launch shape with the updates' arrow into a tray and "Updating… 42%", from the download's own count. The installer is checked against the public key in `tauri.conf.json`, then runs quietly, for this Windows user only, and starts Sumi again, whose island drops in and says what's new. A failed download or check says "Update failed" for 3 s, and Sumi stays as it was.

## Look

- The island is pure black (`#000`), fully rounded. Panels use a 24 to 32 px radius.
- Type is Segoe UI Variable, with Inter as fallback. Times and timers use tabular figures.
- Music tints the equalizer and the progress bar with the artwork's main color. The island itself stays black, so text keeps AA contrast on any artwork.
- Fixed colors: microphone `#FB923C`, camera `#4ADE80`, timer `#FBBF24`, low battery and a part running hot `#F87171`.
- With a contrast theme turned on in Windows, the island is outlined in the theme's colors. The microphone and camera dots, the artwork and the equalizer keep their own. In a light contrast theme, the dots get a ring in the theme's text color, and the equalizer takes that color.
- The settings window is the island, opened, on paper: `#E8E1D3`, with text in `#0B0B0F` and `#565046`; in dark, `#131210`, with text in `#E9E3D5` and `#A49F94`. On top, the pages' icons sit in a 48 px pill of `#DAD1BF` (`#201E1B` in dark). The page you're on is a black capsule that says its name in 13 px 600; another icon gives its name to the cursor resting on it. Under the pill, the island opens onto what the page changes: the screens, the three activities, the command bar and its keys, the clipboard history, the weather's peek, on What's new the bar of what it shows, the empty bar and what it offers, the update's line, or the bar of the shortcut pointed at, or, on About, the island and its drop. The settings sit on black panels with 28 px corners, their rows split by a hairline, in cream `#E9E3D5`; in dark, a 1 px line at 7.5 % sets them apart. A choice is a cream capsule in a row of them, and a switch a 46 × 26 px capsule whose knob is a black drop. When a row gets too narrow, as with large text, its control wraps under its words.
- Changing page, the pill's ink runs to the new icon stretched along its way, its leading edge in 0.26 s and its trailing edge in 0.42 s (bounce 0.06), up to 6 px thinner the faster it goes. It lands round, then springs open to the page's name (0.46 s, bounce 0.26). Over 90 px, a 12 px drop pinches off its tail and follows it. The other icons make room in 0.46 s. The island under the pill springs to the page's size: growing, its width in 0.46 s (bounce 0.26) and its height in 0.52 s (bounce 0.18); shrinking, 60 ms later, in 0.4 and 0.34 s, with no bounce. What the page showed leaves in 100 ms, and the new page's parts rise 10 px in 0.36 s from 80 ms, 40 ms apart.
- A choice's ink runs from the old choice to the new one: the edge on its way leads (0.22 s) and the other trails (0.36 s), bounce 0.06, up to 12 % thinner while it runs. A switch's ink floods out of its knob as the knob springs across (0.5 s), and drains back into it.
- The Screen setting draws the screens in the island, as Windows arranges them, scaled to fit 612 × 150 px and centred. Each is inset 2 px so neighbours show a gap, at least 24 × 24 px, with a 7 px radius in a 1 px line at 30 %, and a stand under each that has no screen below it. The taskbar is a 4 px band on the edge the work area leaves it, and none when it hides itself. "Main" names the main screen in 11 px when it is at least 64 × 40 px. The island's screen is filled with paper ink, and a 70 × 17 px island on it says "Hello" or "Bonjour" in the chosen language, its width sprung to the word. Another screen and the ink gathers into a 14 px drop at the island (0.18 and 0.24 s), flies there in an arc, thrown up at 380 px/s (0.38 and 0.42 s, bounce 0.06), and spreads down through the screen (0.4 s, bounce 0.04). The island goes into the drop and comes out where it lands. Pointing at a screen lights its choice, and the other way round. A click picks a screen, as its choice does; the choices stay what the keyboard and screen readers use. With Hide from screen sharing on, the island goes hollow and a capture frame closes round its screen; turning on Start with Windows drops the island in from above.
- With reduced motion, everything in the settings window lands at once. In a contrast theme, its panels and controls are outlined, and its ink takes the theme's highlight.

## Why these choices

- **Click to expand, not hover.** At the top of a Windows screen the cursor crosses the island on its way to browser tabs and title bars. Hover only gives a hint.
- **Small at rest, hidden in fullscreen.** Island apps on Windows draw complaints for covering content and for idle CPU use. The target is close to 0 % CPU when nothing happens. On a laptop with an Intel Core i9-14900HX and 32 logical processors, Sumi 0.10.2 sat at rest for 90 s, with the PC in use. Together, sumi.exe and its six WebView2 processes used about 0.38 % of one core, about a hundredth of a percent of the whole processor. Each process's processor time was read at the start and at the end, and the PC's own work makes that figure noisy. Wake-ups, counted the same way, are steady. Sumi's main thread wakes up 9 to 23 times a minute, down from more than 500.
- **Compact, expanded and bubble** follow the model people already know from phones. The names, drawings and code are Sumi's own.
