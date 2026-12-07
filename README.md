&#x20;\<p align="center">   \<img src="site/assets/adx-logo.png" width="96" alt="ADX Browser Logo"> \</p>

\<h1 align="center">ADX Browser\</h1>

\<p align="center">   \<strong>Browse Faster. Stay Focused. Take Control.\</strong> \</p>

\<p align="center">   A lightweight, privacy-focused desktop browser built for Windows by AnonDevX. \</p>

\<p align="center">   \<a href="[https://github.com/AchinthaBhagya/ADX-Browser/releases/latest/download/ADX-Setup.exe](https://github.com/AchinthaBhagya/ADX-Browser/releases/latest/download/ADX-Setup.exe)">\<strong>Download ADX\</strong>\</a>   \&nbsp;·\&nbsp;   \<a href="[https://browser.anondevx.online/](https://browser.anondevx.online/)">Official Website\</a>   \&nbsp;·\&nbsp;   \<a href="CHANGELOG.md">Changelog\</a>   \&nbsp;·\&nbsp;   \<a href="ROADMAP.md">Roadmap\</a> \</p>

\<p align="center">
&#x20; \<img src="site/assets/shots/vertical.webp" width="860" alt="ADX Browser Interface">
\</p>

---

## About ADX

**ADX Browser** is a lightweight Windows desktop browser developed by **AnonDevX**, designed around simplicity, speed, privacy, and productivity.

Instead of unnecessary interface elements and complicated features, ADX focuses on providing a clean browsing experience with a minimal interface and useful built-in tools.

Built with a native Rust application shell and Microsoft Edge WebView2, ADX delivers a compact desktop browsing experience without bundling another full Chromium engine.

**Our goal is simple: make everyday browsing cleaner, faster, and more comfortable.**

## Features

### Browsing Experience

- **Modern Interface** – Minimal, clean, and distraction-free design.
- **Flexible Tabs** – Switch between vertical and horizontal tab layouts.
- **Quick Launch** – Access your frequently used websites from one screen.
- **Command Bar** – Search websites, URLs, open tabs, and browsing history from one place.
- **Tab Management** – Pin, reorder, duplicate, close, and restore tabs.
- **Tab Sleeping** – Automatically pause or unload inactive tabs to reduce resource usage.

### Privacy & Security

- **Lite Shield** – Blocks requests to known advertising and tracking hosts.
- **Clean Links** – Removes common tracking parameters from URLs.
- **HTTPS First** – Attempts secure HTTPS connections before falling back when necessary.
- **Global Privacy Control** – Sends GPC privacy signals by default.
- **Private Browsing** – Private tabs use a separate cookie jar that is removed when the last private tab closes.
- **No ADX Telemetry** – ADX does not collect browsing activity or send analytics data.

### Productivity

- Browsing history panel.
- Downloads panel.
- Picture-in-Picture support.
- Reading progress indicators.
- Dark and light themes.
- Keyboard shortcuts.
- Optional Bitwarden integration.
- Password management through the Passwords panel.

### Automatic Updates

ADX checks for signed updates once per day. Updates are verified before installation and applied on the next application launch. ADX does not automatically restart while you are browsing.

## Quick Launch

ADX includes shortcuts to popular websites:

- Brave Search
- YouTube
- GitHub
- Wikipedia
- ChatGPT
- Reddit
- Cloudflare
- Stack Overflow

Brave Search is configured as the default search engine.

## Installation

### Download

Download the latest Windows installer:

[**Download ADX-Setup.exe**](https://github.com/AchinthaBhagya/ADX-Browser/releases/latest/download/ADX-Setup.exe)

You can also download the portable executable `adx.exe` from the latest GitHub release.

### System Requirements

| Component        | Requirement             |
| ---------------- | ----------------------- |
| Operating System | Windows 10 / 11         |
| Architecture     | x64                     |
| Browser Engine   | Microsoft Edge WebView2 |
| Runtime          | WebView2 Runtime        |
| Application Core | Rust                    |

WebView2 is already available on Windows 11 and most Windows 10 installations. ADX provides a download option if the runtime is missing.

### Portable Installation

ADX can also run as a portable application.

To register ADX with Windows and add it to the Start menu, open ADX and navigate to:

**Settings → System → Install**

Alternatively, run:

```bash
adx.exe --install
```

To uninstall:

```bash
adx.exe --uninstall
```

> **Note:** The application and installer are not currently code-signed. Windows SmartScreen may display a security warning. Review the source code and release files before installation.

## Keyboard Shortcuts

| Action             | Shortcut                |
| ------------------ | ----------------------- |
| New Tab            | `Ctrl + T`              |
| Address Bar        | `Ctrl + L`              |
| Search Tabs        | `Ctrl + K`              |
| Close Tab          | `Ctrl + W`              |
| Reopen Closed Tab  | `Ctrl + Shift + T`      |
| Next Tab           | `Ctrl + Tab`            |
| Previous Tab       | `Ctrl + Shift + Tab`    |
| Jump to Tab        | `Ctrl + 1` – `Ctrl + 9` |
| Back               | `Alt + Left`            |
| Forward            | `Alt + Right`           |
| Reload             | `Ctrl + R`              |
| Hard Reload        | `Ctrl + Shift + R`      |
| History            | `Ctrl + H`              |
| Downloads          | `Ctrl + J`              |
| Private Tab        | `Ctrl + Shift + N`      |
| Duplicate Tab      | `Ctrl + Shift + D`      |
| Toggle Sidebar     | `Ctrl + B`              |
| Switch Tab Layout  | `Ctrl + Shift + S`      |
| Picture-in-Picture | `Ctrl + Shift + P`      |
| Find in Page       | `Ctrl + F`              |
| Settings           | `Ctrl + ,`              |
| Developer Tools    | `F12`                   |

## Technology Stack

ADX is built using a lightweight native application architecture.

| Technology              | Purpose                         |
| ----------------------- | ------------------------------- |
| Rust                    | Native application core         |
| Microsoft Edge WebView2 | Browser rendering engine        |
| HTML                    | User interface structure        |
| CSS                     | Interface styling               |
| JavaScript              | UI interactions                 |
| Cargo                   | Build and dependency management |
| Ed25519                 | Update signature verification   |

The browser interface is embedded directly into the Windows executable. No separate Node.js build step is required.

## Build From Source

### Requirements

- Windows 10 or Windows 11
- Rust stable
- MSVC C++ Build Tools
- WebView2 Runtime

### Build

Clone the repository:

```bash
git clone https://github.com/AchinthaBhagya/ADX-Browser.git
```

Open the project directory:

```bash
cd ADX-Browser/windows
```

Build the application:

```bash
cargo build --release
```

The release executable will be generated inside:

```text
windows/target/release/adx.exe
```

### Run Tests

```bash
cargo test -p adx-core
```

### Development Environment

Enable application logging:

```bash
ADX_LOG=1
```

Enable DevTools for the browser interface:

```bash
ADX_DEV=1
```

Logs are stored in:

```text
%LOCALAPPDATA%\ADX\logs\
```

## Project Structure

```text
ADX-Browser/
│
├── windows/
│   ├── app/
│   │   └── Rust application
│   ├── core/
│   │   └── Browser core modules
│   └── ui/
│       ├── HTML
│       ├── CSS
│       └── JavaScript
│
├── site/
│   ├── assets/
│   ├── index.html
│   ├── main.js
│   └── style.css
│
├── installer/
├── tools/
│
├── .github/
│   └── workflows/
│
├── CHANGELOG.md
├── ROADMAP.md
├── CREDITS.md
├── DEPENDENCIES.md
├── LICENSE
└── README.md
```

## Automatic Update System

ADX uses a signed release manifest to check for new versions.

The update process:

1. Checks the latest release manifest.
2. Verifies its Ed25519 signature.
3. Validates the release version and SHA-256 hash.
4. Downloads the verified update.
5. Applies the update when ADX launches again.

Updates are checked once daily. Automatic updates can be disabled through the application settings.

## Current Limitations

Some features are still under development.

- Full filter-list ad-blocking engine is not included yet.
- Browser extensions are not currently supported.
- Native bookmarks are not included in this version.
- Split-view browsing is not yet implemented.
- Some Bitwarden vault operations remain limited.

Check the [Roadmap](ROADMAP.md) for planned improvements.

## Release & Installer

ADX uses GitHub Actions to build and publish Windows releases.

The **Build ADX Windows Installer** workflow generates:

```text
ADX-Setup.exe
```

To build an installer manually:

1. Open the repository's GitHub Actions tab.
2. Select **Build ADX Windows Installer**.
3. Click **Run workflow**.
4. Wait for the workflow to complete.
5. Download the `ADX-Windows-Installer` artifact.

Before publishing production updates, configure the `ADX_SIGNING_KEY` GitHub Actions secret with the private Ed25519 key matching the public key in `windows/core/src/update.rs`.

Never commit the private signing key to the repository.

## Privacy

ADX is designed to keep browsing simple and private.

- No ADX analytics or browsing-history collection.
- No ADX account or cloud-sync requirement.
- Private tabs use a separate cookie jar.
- Local credentials are stored through Windows Credential Manager.
- Daily update checks can be disabled.

**Important:** Microsoft Edge WebView2 may send diagnostic information according to your Windows privacy settings. ADX cannot control all telemetry handled by the underlying WebView2 runtime.

## Credits & License

ADX Browser is developed and maintained by **AnonDevX**.

Original upstream attribution and third-party acknowledgements are preserved in:

- [CREDITS.md](CREDITS.md)
- [DEPENDENCIES.md](DEPENDENCIES.md)

ADX is released under the **MIT License**. See [LICENSE](LICENSE) for details.

---

\<p align="center">
&#x20; \<strong>ADX Browser\</strong>
&#x20; \<br>
&#x20; Designed & Developed by \<a href="[https://anondevx.pages.dev/](https://anondevx.pages.dev/)">AnonDevX\</a>
&#x20; \<br>\<br>
&#x20; \<sub>Built for a cleaner browsing experience.\</sub>
\</p>
