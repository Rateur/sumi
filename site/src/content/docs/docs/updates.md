---
title: Updates
description: How Sumi finds a new version, checks it and installs it by itself.
---

Sumi updates itself. When a new version is out, the island says so once: **Sumi 0.15 is here: click to install.** Click it, and Sumi downloads the update, checks it, installs it and starts again. Nothing to download by hand, and no administrator rights.

## When it checks

At launch, and when you open the settings a day or more after the last check. Nothing runs in between. You can also check at any time:

- Type `updates` in the command bar, or pick **Updates** in the list of every action (`Win+Alt+A`).
- In [Settings](../settings/), on the About page, select **Check now**.

To stop these checks, turn off **Check every day** on the About page. Sumi then checks only when you ask.

## From the Microsoft Store

The Store updates the Sumi it installed, and Windows restarts it. That Sumi never asks GitHub, and its About page has no check to turn off. The rest of this page is about Sumi-setup.exe.

## What the island shows

- **Sumi 0.15 is here: click to install.**, once, when nothing else has the island: no command bar, panel, capture, call or timer. Tucked, the island comes back to say it. If you miss it, the About page and the command bar still offer the update.
- **Updating… 42%** while the update downloads.
- Then Sumi closes, the installer runs without a window, for your Windows account only, and Sumi starts again a few seconds later. The island then says what's new, once.
- **Update failed** if the download or its check fails. Sumi stays as it was.

A running timer stops when Sumi restarts: let it end first.

## How it stays safe

- Each version is built from this repository's public source by its release workflow on GitHub, with a build attestation: see the [code signing policy](../code-signing/).
- Each update is signed with Sumi's own key, a secret only the release workflow reads. Before it runs anything, Sumi checks the download against the public key built into it. A file that doesn't match is refused, wherever it came from.
- The installer isn't signed for Windows yet, but a file Sumi downloads itself doesn't bring up SmartScreen's warning.

## What GitHub sees

Each check asks GitHub for the latest version, in a small file, `latest.json`. GitHub sees your IP address, as for any download: see GitHub's [privacy statement](https://docs.github.com/site-policy/privacy-policies/github-general-privacy-statement). Nothing else is sent. See [Privacy](../privacy/).

## Before 0.14

Sumi 0.13 and earlier can't update themselves: download the latest version once from the [install page](../install/). From 0.14 on, Sumi updates itself.
