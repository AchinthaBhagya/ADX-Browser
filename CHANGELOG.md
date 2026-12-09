# Changelog

## Unreleased

- Brave Search is the default search engine for new and existing installs. The Quick Launch search shortcut now opens Brave Search.
- Passwords: ADX offers to save a login after a successful sign-in and fills it from an account picker on the login field. Logins are stored in Windows Credential Manager, and showing, copying or exporting one asks for Windows Hello.
- Passwords panel (`Ctrl+Shift+L`) to search, view, edit, add and delete logins, with import from Chrome, Edge, Brave, Firefox and Bitwarden exports and export to CSV.
- Bitwarden built in: sign in to bitwarden.com, bitwarden.eu or a self-hosted server, with two-step login by authenticator app, email or YubiKey. Bitwarden logins show up in the account picker, new logins can be saved to Bitwarden, and the vault can be unlocked with Windows Hello.
- Copied passwords stay out of clipboard history and are cleared after 30 seconds.
- The engine's own password saving is turned off, so it no longer competes with ADX's.
- Uninstalling with "delete my data" also removes the Bitwarden session and asks separately about saved passwords.

## 0.1.0 (2026-12-06)

First public build.

- Frameless window with tabs on the side, on top, or a compact single row. `Ctrl+Shift+S` switches between them with an animated transition.
- Command bar for addresses, search, open tabs and history (`Ctrl+L`, `Ctrl+T`, `Ctrl+K`).
- Tabs restore unloaded, pause after 5 minutes hidden and unload after 30, sooner when Windows reports low memory.
- Shield Lite: blocks third-party requests to known ad and tracking hosts, with a per-site pause.
- Link cleaning, redirect skipping, Global Privacy Control and HTTPS-first.
- Private tabs with a separate, in-memory profile.
- Pin, mute, reorder, reopen closed tabs, picture-in-picture, reading progress.
- Signed daily update check with download in the background and swap on next start.
- `--install` / `--uninstall` for Start menu and default-browser registration.


## Unreleased — ADX UI refresh

- Refreshed the browser chrome with the Arctic Blue / Obsidian visual theme.
- Improved the address bar, tab rows, sidebar, panels, overlays and new-tab Quick Launch styling.
- Added Quick Launch shortcuts for ChatGPT, Reddit, Cloudflare and Stack Overflow.
- Added sidebar shortcuts for browsing history and downloads.
- Aligned the native WebView2 page bounds with the refreshed UI spacing and corner radius.
- Kept existing native browser actions and privacy behavior intact.


## v0.2.0 – Glass UI and productivity updates

- Added adjustable glass transparency and backdrop blur controls with presets.
- Added a local Bookmarks manager with search, save, open, and remove actions. Bookmarks are stored in the browser UI's local storage on this device.
- Added lightweight tab-group labels with color markers; assign or remove the active tab's group from the Tab Groups control.
- Clarified the existing WebView2 download dialog as the Download Manager (Ctrl+J). The download dialog is provided by WebView2; ADX does not yet provide a custom download history database or per-download controls.
