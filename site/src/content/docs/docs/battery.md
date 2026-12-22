---
title: Battery
description: "The battery of your laptop, headphones, speaker, controller and mouse in one panel, with a warning at 20 %. Even some devices Windows shows no level for."
head:
  - tag: title
    content: "Bluetooth headphones battery level on Windows | Sumi"
---

The island shows your laptop's battery and the Bluetooth devices that report theirs to Windows, such as headsets, speakers, controllers, mice and keyboards. The island shows no battery at rest. Type `battery` for the batteries panel, and a peek shows when you plug in, run low or connect a headset.

Some devices give Windows no level: Sumi reads several of them itself, from JBL speakers to game controllers, see [Beyond Windows](#beyond-windows).

## The batteries panel

- **Open it** from the command bar: type `battery` and press Enter. A click on any battery peek opens it too.
- **One ring per device**, the PC first, then by kind and by name, so the row never moves around. The ring fills to the level, written under it.
- **Green** is fine. **Red** is 20 % or less on battery, even with energy saver on. **Amber** is energy saver above that. A small bolt on the PC's ring means it's plugged in.
- **Click a ring** to see its detail: the device's name and level, and for the PC whether it's charging, saving energy or low, with the time left or until full. Click it again, or press Esc, to go back.
- **Five rings at most**: past that, the last one counts the others, `+3`. A device at 20 % or less always keeps its ring.
- **A headset, a speaker or a controller Windows gives no level for** comes last, as a grey ring with a dash for its level. Its detail says Windows doesn't report its battery.
- With one device only, the panel shows its detail at once.
- **From the command bar**, the arrow keys move between the rings, Enter shows a ring's detail, and Esc goes back, then closes.

## Peeks

- **Plug in**: a white bolt draws itself, then the level and a small green battery, for 2 seconds. Tucked, the island comes out for it and tucks again after, unless you used it meanwhile. In a game or during a call, nothing shows.
- **At 20 %**, or the 15 % or 10 % you pick in [Settings](../settings/): a red battery, the level, and the time left when Windows knows it, otherwise "Low battery", for 3 seconds. Once per discharge. During a game, a call or while Windows says you're busy, it waits, and shows once the island is back if you're still on battery. It brings a tucked island back.
- **A headset, a speaker or a controller connects**: what it is, its level and a ring, for 3 seconds, out of the line and back as for plugging in. The ring is red at 20 % or less. At or below your warning level, this peek is also its low warning. If Windows gives no level for it, its name instead. The same device doesn't peek again within 2 minutes.
- **A headset, a speaker or a controller disconnects**: its glyph, dimmed, and "Disconnected", for 2 seconds, out of the line and back as when it connects. Back within 2 minutes, it says nothing, so a device out of range for a moment doesn't flash. Nothing as the PC goes to sleep or wakes, nor when Sumi quits.
- **A device at 20 %**, or the level you pick: a red ring, its level and its name. A mouse or a keyboard peeks only then: they reconnect each time they wake.

Nothing shows when you unplug, when the battery is full, or in energy saver.

## Beyond Windows

Windows reads a battery only through the two standard channels: the hands-free profile, and Bluetooth LE's battery service. Many devices use neither. Sumi reads these ones itself.

### JBL speakers

Windows has no level for most JBL speakers: they give theirs only to JBL's app. Sumi asks the speaker itself.

- **As it connects**, Sumi listens up to 5 seconds for the speaker's Bluetooth LE signal, connects to it for a moment, asks for its info once, reads the battery, and lets go. Its peek waits for the answer, 10 seconds at most.
- **Again** when you open the batteries panel, and every 15 minutes while it stays connected.
- Sumi sends the speaker nothing else. If it doesn't answer, it shows without a level.

Models: Boombox, Boombox 2 and 3, Charge 3, 4, 5 and 6, Clip 5, Flip 4, 5, 6 and 7, Go 4, Go 4 Duo, Pulse 3, 4 and 5, Tuner 3, Xtreme 2, 3 and 4. Only the Go 4 was tried with Sumi so far. The Go 5, Grip, Xtreme 5, Boombox 4 and the Essential 3 SE speak a newer protocol and show without a level.

The list of models and the way to ask come from [JBLControl](https://github.com/ffrafat/JBLControl), MIT licence, itself built on [OpenJBL](https://github.com/NiceDayZc/openjbl). Thanks to both.

### Earbuds and headphones with Fast Pair

Google Fast Pair is built into earbuds and headphones from Sony, Nothing and CMF, OnePlus, JBL, Google and many more. As one connects, Sumi opens its Fast Pair channel, which Windows' sound doesn't use, and listens: the device sends each bud's level and the case's as it connects and whenever one changes. The ring shows the lower bud. Sumi sends nothing back, and the sound isn't touched. This level replaces the one Windows reads, which often comes from one bud, in steps of 10 %.

### Game controllers

- **Xbox controllers on the Xbox Wireless Adapter**, from Windows' game input, as one connects and every 5 minutes. On Bluetooth, an Xbox controller gives Windows its level.
- **The Switch Pro Controller on Bluetooth**: as it connects and every 5 minutes, Sumi asks for its device info, whose reply carries its level in four steps, shown as 100, 75, 50 and 20 %. Nothing else is sent, so it stays as games and Steam set it.
- **The DualShock 4 and the DualSense on Bluetooth**: Sumi reads their level in what they already send, as one connects and every 5 minutes, and sends them nothing. The level is only in the full reports that Steam or a game turns on: without one running, the controller shows without a level.

A controller on a cable isn't read: it's charging.

### Razer mice on their receiver

A wireless Razer mouse on its USB receiver gives Windows no level. Sumi asks the receiver for it, the one question Razer's own app asks, as the mouse connects and every 5 minutes. Nothing that changes how the mouse works is sent, and Synapse keeps working beside it. While the mouse sleeps, the last level stays. On Bluetooth, the mouse gives Windows its level.

Tested on the Basilisk Mobile. Sumi also knows 39 other receivers, from the DeathAdder to the Viper and the Naga, not tested yet: if you have one, [tell me whether its level shows](https://github.com/Rateur/sumi/issues/new), or send a fix. The list of models and their timings come from [razer-battery-report](https://github.com/xzeldon/razer-battery-report), MIT licence. Thanks to it.

## In the command bar

Type `battery`, or just `bat`, or `battery level`, or in French `batterie`, `autonomie` or `niveau de batterie`. The chip is the answer: `64 % · about 3 h 10 left`, `64 % · plugged in` or `64 % · on battery`, then each device, such as `Headset 80 %`. Enter opens the panel. On a PC without a battery or such a device, the chip says "This PC has no battery" and Enter does nothing.

## Limits

- A device's level is the one Windows shows in Settings > Bluetooth & devices. Many speakers give theirs only to their maker's app: apart from the JBL speakers above, they show without a level. A mouse or a keyboard without one shows nothing.
- A device's level only shows once Windows reads it after the device connects. A level kept from last time never shows.
- Phones and computers are left out: they show their own battery.
- Windows doesn't say whether a Bluetooth device is charging: only the PC gets the bolt.
- "Full in" shows after 2 minutes on mains, rounded up to 10 minutes. Before that, or if Windows gives no charge rate, the panel says "Plugged in".
- The warning comes at 20 %, 15 % or 10 %, as you pick it in [Settings](../settings/). Not above 20 %: a ring turns red there.

## Privacy

The levels come from Windows when they change, and stay on your PC. A JBL speaker's comes from a short Bluetooth LE connection to your own speaker, and the other ones Sumi reads itself travel only over Bluetooth, the Xbox adapter or a mouse's receiver, between the device and your PC. Nothing is logged, stored or sent. When each device last peeked is kept in memory only, and forgotten when Sumi quits.
