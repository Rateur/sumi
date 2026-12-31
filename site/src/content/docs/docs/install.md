---
title: Install
description: "Get Sumi from the Microsoft Store, or download Sumi-setup.exe: free. Why Windows warns you, what to click, and how to uninstall it."
head:
  - tag: title
    content: "Install Sumi on Windows 10 and 11"
---

Sumi runs on Windows 10 and 11, 64-bit.

## From the Microsoft Store

[Get Sumi from the Microsoft Store](https://apps.microsoft.com/detail/9P4NNPQ8RQT4), where it is called Sumi Island. Microsoft signs it, so Windows gives no warning, and the Store updates it.

## With Sumi-setup.exe

1. Download [Sumi-setup.exe](https://github.com/Rateur/sumi/releases/latest/download/Sumi-setup.exe). If your browser flags it as rarely downloaded, open its downloads list and choose to keep the file.
2. Run it. Windows warns about an unknown publisher: select **More info**, then **Run anyway**.
3. Open Sumi from the Start menu. The island appears at the top of your main screen.

## The first launch

At first launch, the island says hello and shows the command bar's shortcut. Then it shows how to open the settings, then the time. A click on it skips ahead. After 10 seconds at rest, it folds into a thin line at the top: rest the cursor on the line and it comes back. The shortcut stays in the tooltip of Sumi's icon in the notification area.

After that, Sumi starts with Windows. To stop it, turn off **Start with Windows** in its [settings](../settings/). It updates itself: see [Updates](../updates/).

:::note[Why the warning?]
Sumi-setup.exe isn't signed yet, unlike the Sumi of the Microsoft Store: see the [code signing policy](../code-signing/).
:::

## Quit

Right-click the Sumi icon in the notification area, then select **Quit Sumi**.

## Uninstall

**Settings** › **Apps** › **Installed apps** (on Windows 10 and early versions of Windows 11: **Apps & features**) › **Sumi** › **Uninstall**.

Your settings, your clipboard history, your yes to the weather with its last city and what the command bar learned stay on the PC. To erase them too, tick **Delete the application data** in the uninstaller.

Moving to the Sumi of the Microsoft Store, called Sumi Island there? Uninstall this one first, without ticking that box: only one runs at a time.

## Requirements

- Windows 10 or 11, 64-bit.
- WebView2. It's built into Windows 11; on Windows 10, the installer adds it if it's missing.
- Sumi-setup.exe weighs under 2 MB. Sumi uses the WebView2 built into Windows rather than bringing its own.
