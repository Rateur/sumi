---
title: Install
description: Download and install Sumi on Windows 10 or 11.
---

Sumi runs on Windows 10 and 11, 64-bit.

1. Download [Sumi-setup.exe](https://github.com/Rateur/sumi/releases/latest/download/Sumi-setup.exe). If your browser flags it as rarely downloaded, open its downloads list and choose to keep the file.
2. Run it. Windows warns about an unknown publisher: select **More info**, then **Run anyway**.
3. Open Sumi from the Start menu. The island appears at the top of your main screen.

At first launch, the island says hello and shows the command bar's shortcut. Then it shows how to open the settings, then the time. A click on it skips ahead. The shortcut stays in the tooltip of Sumi's icon in the notification area.

After that, Sumi starts with Windows. To stop it, turn off **Start with Windows** in its [settings](../settings/). It updates itself: see [Updates](../updates/).

:::note[Why the warning?]
The installer isn't signed yet. A Microsoft Store version, signed by Microsoft, is on its way: see the [code signing policy](../code-signing/).
:::

## Quit

Right-click the Sumi icon in the notification area, then select **Quit Sumi**.

## Uninstall

**Settings** › **Apps** › **Installed apps** (on Windows 10 and early versions of Windows 11: **Apps & features**) › **Sumi** › **Uninstall**.

## Requirements

- Windows 10 or 11, 64-bit.
- WebView2. It's built into Windows 11; on Windows 10, the installer adds it if it's missing.
- Sumi-setup.exe weighs under 2 MB. Sumi uses the WebView2 built into Windows rather than bringing its own.
