---
title: Usage and temperatures
description: "Type temp for your graphics card's and SSD's temperatures, or cpu for live usage. A warning shows when a part runs too hot. No processor temperature."
head:
  - tag: title
    content: "Graphics card temperature and PC usage on Windows | Sumi"
---

Type `cpu` or `temperature` in the command bar: the chip gives the answer, and Enter opens a panel with your PC's usage, live, beside its temperatures. A peek shows when a part runs too hot.

## What Sumi reads

### Usage

- **Processor**: the share of the time it's busy.
- **Memory**: how much is in use, out of all there is.
- **Graphics card**: its busiest engine, all apps together, as Task Manager shows it.
- **Disk**: the busiest drive's active time.
- **Network**: the busiest connection's speed right now.

Windows counts all of this itself, and Sumi only reads its counts: a laptop's sleeping graphics card isn't asked anything, so it isn't woken up.

### Temperatures

- **The graphics card**, through DirectX, as Task Manager does. A laptop's second graphics card sleeps when nothing uses it: Sumi reads it only while it's awake, so it never wakes it up. Asleep, it isn't listed. A graphics card without a sensor, as Intel's often are, isn't either.
- **NVMe drives**, from their own sensor. Other drives aren't read: a hard drive would spin up for it.
- **Not the processor.** Reading it takes a kernel driver, and Sumi never installs one.

None of it needs admin rights.

## The panel

- **Open it** from the command bar: type `cpu`, `memory`, `usage` or `temperature`, for example, and press Enter. A click on the overheating peek opens it too.
- **Two columns**: the usage on the left, the temperatures on the right, each row with its ring, its name and its value. Six rows at most in a column. On a PC with no temperature to read, the usage is alone.
- **The usage is live**: it changes in place every second while the panel is open, and Sumi stops reading it as soon as the panel closes. Its rings are white: a busy PC is no warning. The memory's ring fills to the share in use, the network's to the share of the connection's speed.
- **A temperature's ring fills** as the part nears the temperature it warns at. **Green** is fine. **Red** is at that temperature or above.
- It closes as every panel does: Esc, or a click elsewhere.

## The overheating warning

- **When**: a part at or above its limit on two reads in a row, a minute apart. Then it waits until the part has cooled 5 °C below its limit before it can warn again.
- **The peek**: the part's ring, red, then its temperature and, below, its name, for 3 seconds. During a game, a call or while Windows says you're busy, it waits, and shows once the island is back. It brings a tucked island back.
- **The limit**: **Recommended**, the default, is the one each part gives: a drive's warning temperature, such as 81 °C, or the graphics card's own. A part that gives none warns at 85 °C for a graphics card and 70 °C for a drive. You can pick 70, 80 or 90 °C instead, in [Settings](../settings/).
- **Turn it off** in Settings. While it's on, Sumi reads the temperatures once a minute. It's the only thing Sumi does at rest: nothing tells it when a part gets hot. Off, it reads them only as you open the command bar or the panel, and nothing runs.

## In the command bar

- **The usage**: `cpu` or `processor`, `gpu`, `ram` or `memory`, `disk`, `network`, each for its own part, such as `GPU 37 %`. `perf`, `performance`, `usage` or `system` give the processor and the memory: `CPU 12 % · Memory 9.8 / 32 GB`. From four letters, their start works too: `proc`, `netw`. In French: `processeur`, `carte graphique`, `mémoire`, `disque`, `réseau`, `performances`, `utilisation` or `système`. The chip reads the usage once, as you type one of these words. Enter opens the panel, where it's live.
- **The temperatures**: `temperature`, `temperatures`, `temp` or `heat`, or just `tem` or `hea`, or in French `température`, `temps` or `chaleur`. The chip is the answer: `GPU 57 °C · SSD 54 °C`. Enter opens the panel. When nothing can be read, the chip says "No temperature to read on this PC" and Enter does nothing.

## Limits

- The processor's figure can differ from Task Manager's by a few points: on Windows 11, Task Manager counts the processor's boost too.
- One figure for the graphics cards: the busiest engine of any of them.
- The disk and the network show the busiest drive and the busiest connection, not all of them added up.
- No processor temperature: see above.
- A graphics card asleep isn't listed and doesn't warn: it's cool.
- SATA drives, hard drives and USB drives aren't read.
- A part's limit is the one its maker gives Windows. A graphics card often gives none: 85 °C stands in for it.

## Privacy

The usage and the temperatures come from Windows and from the drives themselves, and stay on your PC. The usage is read only when you type one of its words in the command bar, and while the panel is open. Nothing is logged, stored or sent. Your settings keep only whether the warning is on and the limit you picked.
