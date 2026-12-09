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

<p align="center"><img src="site/assets/shots/vertical.webp" width="860" alt="ADX with tabs on the side"></p>

ADX is one window, one address field and your tabs. A compact Quick Launch screen, no toolbar clutter, no account, no sync, and no telemetry.

It uses the Microsoft Edge WebView2 runtime that already ships with Windows,
so the download is a single small exe instead of a second copy of Chromium.
The shell around it is native Rust and a tiny HTML/CSS interface.

## What it does

ADX uses Brave Search as the default search engine and includes a Quick Launch screen with one-click shortcuts to Brave Search, YouTube, GitHub, Wikipedia, ChatGPT, Reddit, Cloudflare and Stack Overflow. The sidebar footer also provides direct access to browsing history and the WebView2 downloads panel. Existing profile folders and saved credentials are migrated forward to ADX locations when possible; legacy data remains readable if a move is unavailable.

- **Tabs on the side or on top.** Pin, drag to reorder, reopen closed tabs, fold the sidebar away (`Ctrl+B`), switch layouts (`Ctrl+Shift+S`).
- **Tabs that sleep.** Restored tabs stay unloaded until you open them. Hidden tabs are paused after 5 minutes and unloaded after 30, and right away when Windows reports low memory. Tabs playing audio are left alone.
- **Command bar.** `Ctrl+T`, `Ctrl+L` and `Ctrl+K` open one bar for addresses, searches, open tabs and history. Nothing is sent anywhere until you press Enter.
- **Shield.** Blocks requests to known ad and tracking hosts when they come from another site. First-party content is never blocked. One click pauses it for a site.
- **Clean links.** Strips `utm_*`, `fbclid`, `gclid` and similar parameters and skips known redirect wrappers.
- **HTTPS first.** Plain http links are tried over https first, with a fallback for sites that have no working certificate.
- **Global Privacy Control** header and property, on by default.
- **Private tabs** (`Ctrl+Shift+N`) with their own cookie jar that is gone when the last private tab closes.
- **Reading progress** in the tab row, picture-in-picture (`Ctrl+Shift+P`), dark and light themes.
- **Adjustable glass appearance.** Set interface transparency and backdrop blur independently, or choose Subtle, Balanced and Liquid presets.
- **Bookmarks manager.** Save the current page, search saved bookmarks, reopen or remove entries. Bookmarks are stored locally in the ADX UI profile.
- **Tab groups.** Assign a name and color marker to the active tab, or remove its group label from the Tab Groups control. Group labels are stored locally for the current tab IDs.
- **Download manager.** `Ctrl+J` opens the Microsoft WebView2 download panel. ADX currently uses the built-in panel rather than a custom download database.
- **Updates** are checked once a day against signed release manifests and applied on the next launch. ADX never restarts itself.

## Install

The Windows executable is `adx.exe`. New installs are registered as ADX; existing browser data is migrated into ADX profile folders on first launch.

Download `adx.exe` from the [latest release](https://github.com/AchinthaBhagya/ADX-Browser/releases/latest) and run it.
It works as a portable app. To add it to the Start menu and the list of browsers in Windows Settings, use **Settings > System > Install** or run:

```
adx.exe --install
```

`adx.exe --uninstall` (or Apps & features) removes it again.

Requirements: Windows 10 or 11, x64, and the WebView2 runtime (preinstalled on Windows 11 and on most Windows 10 systems; ADX offers the download if it is missing).

The exe is not code-signed yet, so SmartScreen may show a warning the first time. Every release lists SHA-256 hashes in `SHA256SUMS`.

## Keyboard

| Action | Keys |
|---|---|
| Address / new tab / find a tab | `Ctrl+L` / `Ctrl+T` / `Ctrl+K` |
| Close / reopen tab | `Ctrl+W` / `Ctrl+Shift+T` |
| Next / previous tab | `Ctrl+Tab` / `Ctrl+Shift+Tab`, `Ctrl+PgDn` / `Ctrl+PgUp` |
| Jump to tab | `Ctrl+1` ... `Ctrl+8`, `Ctrl+9` for the last |
| Back / forward | `Alt+Left` / `Alt+Right` |
| Reload / hard reload | `Ctrl+R` / `Ctrl+Shift+R` |
| History | `Ctrl+H` |
| Downloads | `Ctrl+J` |
| Private tab | `Ctrl+Shift+N` |
| Duplicate tab | `Ctrl+Shift+D` |
| Fold sidebar / tabs on top | `Ctrl+B` / `Ctrl+Shift+S` |
| Picture-in-picture | `Ctrl+Shift+P` |
| Find in page | `Ctrl+F` |
| Settings | `Ctrl+,` |
| DevTools | `F12` |

## Build

You need Rust (stable, MSVC toolchain) on Windows.

```
cd windows
cargo build --release
```

The result is `windows/target/release/adx.exe`. The UI in `windows/ui` is plain HTML, CSS and JavaScript embedded into the exe at build time, so there is no Node step.

The platform-independent parts (address parsing, link cleaning, Shield matching, update verification, history ranking) live in `windows/core` and their tests run anywhere:

```
cd windows
cargo test -p adx-core
```

`ADX_LOG=1` writes a log to `%LOCALAPPDATA%\ADX\logs`. `ADX_DEV=1` enables DevTools on the interface itself.

## Maintainer release setup

The updater checks this repository for signed releases. Before publishing releases, configure the `ADX_SIGNING_KEY` GitHub Actions secret with the private key matching `windows/core/src/update.rs` `PUBLIC_KEY`. Never commit the private signing key. The original upstream signing key is not available in this fork; generate a new keypair and update the public key before the first release.

## How releases work

Bumping `version` in `windows/Cargo.toml` on `main` is the whole release process. The release workflow builds the exe, runs a smoke test on a Windows runner, writes `latest.json` with the version, download URL and SHA-256, signs it with an Ed25519 key (minisign format) and publishes a GitHub release. The app checks that manifest once a day, verifies the signature and the hash, refuses downgrades, replays and expired manifests, downloads the new exe next to the current one and swaps it in on the next start.

## Known issues

- Only the Lite Shield level exists so far. A full filter-list engine is planned, see [ROADMAP.md](ROADMAP.md).
- Extensions, bookmarks and split view are not included in this version. Password management is available through the Passwords panel; local credentials use Windows Credential Manager and optional Bitwarden integration is provided. Some Bitwarden vault operations remain limited; see the roadmap.
- WebView2 is Edge's engine. One open page costs about what it costs in Edge; the savings come from tabs that are paused or unloaded.
- The WebView2 runtime may send diagnostic data to Microsoft according to your Windows settings. ADX itself sends nothing besides the daily update check, which can be turned off.

## Credits

ADX rebrand and modifications by **AnonDevX**. The upstream project was created by **dr.v0id · TK NiRMAL**; original attribution and MIT terms are retained. Third-party code and data are listed in [CREDITS.md](CREDITS.md) and [DEPENDENCIES.md](DEPENDENCIES.md).

Released under the [MIT License](LICENSE).


## Build the Windows installer

The GitHub Actions workflow `Build ADX Windows Installer` creates `ADX-Setup.exe`.
Open the repository's **Actions** tab, select **Build ADX Windows Installer**,
choose **Run workflow**, and download the `ADX-Windows-Installer` artifact when
the run succeeds. The installer is an unsigned Windows installer; SmartScreen
may display a warning. Review the source and workflow before running it.

## Glass appearance

ADX includes adjustable interface transparency, backdrop blur, and three presets. Values are stored in local settings.


### Startup behavior

Settings → On startup supports the new-tab page, restoring the previous session, or opening one or more custom URLs (one per line).
