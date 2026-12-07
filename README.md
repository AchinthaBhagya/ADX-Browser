<p align="center"><img src="site/assets/adx-logo.png" width="96" alt=""></p>

<h1 align="center">ADX</h1>

<p align="center">A small, fast, quiet web browser for Windows.</p>

<p align="center">
  <a href="https://github.com/AchinthaBhagya/ADX-Browser/releases/latest/download/ADX-Setup.exe"><b>Download ADX Installer</b></a>
  &nbsp;·&nbsp;
  <a href="https://github.com/AchinthaBhagya/ADX-Browser">Website</a>
  &nbsp;·&nbsp;
  <a href="CHANGELOG.md">Changelog</a>
</p>

<p align="center"><img src="[site/assets/shots/vertical.webp](https://anondevx.online/adxbrowser.png)" width="860" alt="ADX with tabs on the side"></p>

ADX is one window, one address field and your tabs. A compact Quick Launch screen, no toolbar clutter, no account, no sync, and no telemetry.

It uses the Microsoft Edge WebView2 runtime that already ships with Windows,
so the download is a single small exe instead of a second copy of Chromium.
The shell around it is native Rust and a tiny HTML/CSS interface.

## What it does

ADX uses Brave Search as the default search engine and includes a Quick Launch screen with one-click shortcuts to Brave Search, YouTube, GitHub, Wikipedia, ChatGPT, Reddit, Cloudflare and Stack Overflow. The sidebar footer also provides direct access to browsing history and the WebView2 downloads panel. Existing profile folders and saved credentials are migrated into ADX locations when possible; older data remains readable if a move is unavailable.

- **Tabs on the side or on top.** Pin, drag to reorder, reopen closed tabs, fold the sidebar away (`Ctrl+B`), switch layouts (`Ctrl+Shift+S`).
- **Tabs that sleep.** Restored tabs stay unloaded until you open them. Hidden tabs are paused after 5 minutes and unloaded after 30, and right away when Windows reports low memory. Tabs playing audio are left alone.
- **Command bar.** `Ctrl+T`, `Ctrl+L` and `Ctrl+K` open one bar for addresses, searches, open tabs and history. Nothing is sent anywhere until you press Enter.
- **Shield.** Blocks requests to known ad and tracking hosts when they come from another site. First-party content is never blocked. One click pauses it for a site.
- **Clean links.** Strips `utm_*`, `fbclid`, `gclid` and similar parameters and skips known redirect wrappers.
- **HTTPS first.** Plain http links are tried over https first, with a fallback for sites that have no working certificate.
- **Global Privacy Control** header and property, on by default.
- **Private tabs** (`Ctrl+Shift+N`) with their own cookie jar that is gone when the last private tab closes.
- **Reading progress** in the tab row, picture-in-picture (`Ctrl+Shift+P`), dark and light themes.
- **Updates** are checked once a day against signed release manifests and applied on the next launch. ADX never restarts itself.

## Install

The Windows executable is `adx.exe`. New installs are registered as ADX; existing browser data is migrated into ADX profile folders on first launch.

Download `adx.exe` from the [latest release](https://github.com/AchinthaBhagya/ADX-Browser/releases/latest) and run it.
It works as a portable app. To add it to the Start menu and the list of browsers in Windows Settings, use **Settings > System > Install** or run:
