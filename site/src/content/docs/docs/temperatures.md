---
title: Temperatures
description: Your graphics card's and your drives' temperatures from the command bar, and a peek when one runs too hot.
---

Type `temperature` in the command bar for the temperatures of your graphics card and your drives. A peek shows when one of them runs too hot.

## What Sumi reads

- **The graphics card**, through DirectX, as Task Manager does. A laptop's second graphics card sleeps when nothing uses it: Sumi reads it only while it's awake, so it never wakes it up. Asleep, it isn't listed. A graphics card without a sensor, as Intel's often are, isn't either.
- **NVMe drives**, from their own sensor. Other drives aren't read: a hard drive would spin up for it.
- **Not the processor.** Reading it takes a kernel driver, and Sumi never installs one.

None of it needs admin rights.

## The temperatures panel

- **Open it** from the command bar: type `temperature` and press Enter. A click on the overheating peek opens it too.
- **One row per part**: the graphics cards, then the drives, each with its ring, its name and its temperature. Six rows at most.
- **The ring fills** as the part nears the temperature it warns at. **Green** is fine. **Red** is at that temperature or above.
- It closes as every panel does: Esc, or a click elsewhere.

## The overheating warning

- **When**: a part at or above its limit on two reads in a row, a minute apart. Then it waits until the part has cooled 5 °C below its limit before it can warn again.
- **The peek**: the part's ring, red, then its temperature and, below, its name, for 3 seconds. During a game, a call or while Windows says you're busy, it waits, and shows once the island is back. It brings a tucked island back.
- **The limit**: **Recommended**, the default, is the one each part gives: a drive's warning temperature, such as 81 °C, or the graphics card's own. A part that gives none warns at 85 °C for a graphics card and 70 °C for a drive. You can pick 70, 80 or 90 °C instead, in [Settings](../settings/).
- **Turn it off** in Settings. While it's on, Sumi reads the temperatures once a minute. It's the only thing Sumi does at rest: nothing tells it when a part gets hot. Off, it reads them only as you open the command bar or the panel, and nothing runs.

## In the command bar

Type `temperature`, `temperatures`, `temp` or `heat`, or just `tem` or `hea`, or in French `température`, `temps` or `chaleur`. The chip is the answer: `GPU 57 °C · SSD 54 °C`. Enter opens the panel. When nothing can be read, the chip says "No temperature to read on this PC" and Enter does nothing.

## Limits

- No processor temperature: see above.
- A graphics card asleep isn't listed and doesn't warn: it's cool.
- SATA drives, hard drives and USB drives aren't read.
- A part's limit is the one its maker gives Windows. A graphics card often gives none: 85 °C stands in for it.

## Privacy

The temperatures come from Windows and from the drives themselves, and stay on your PC. Nothing is logged, stored or sent. Your settings keep only whether the warning is on and the limit you picked.
