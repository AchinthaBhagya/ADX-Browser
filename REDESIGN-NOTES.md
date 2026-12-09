# ADX Browser UI Refresh — Integration Notes

## Included changes
- Arctic Blue / Obsidian visual refresh for the existing native browser UI.
- Refined sidebar, tab rows, address bar, settings panels, command bar, overlays and new-tab screen.
- Four additional Quick Launch destinations: ChatGPT, Reddit, Cloudflare and Stack Overflow.
- Sidebar quick actions for Browsing History (`Ctrl+H`) and Downloads (`Ctrl+J`).
- Added the `history` UI command bridge in Rust.
- Updated initial WebView2 bounds and clipping radius to match the revised UI dimensions.
- Updated repository metadata shown by the app and in the README.

## Preserved
Existing navigation, tabs, pinning, private tabs, Lite Shield, Clean Links, HTTPS-first,
tab sleeping, password management, Bitwarden integration, settings and updater code
were not intentionally removed.

## Important release configuration
`windows/core/src/update.rs` still uses the previous `AchinthaBhagya/ADX-Browser`
manifest URL and release download prefix, and its public signing key is the key
currently compiled into the app. Do not simply change those URLs to the ADX-Browser
repository: the ADX repository needs its own Ed25519/minisign keypair, matching
GitHub Actions secret, public key in `update.rs`, and signed `latest.json` /
`latest.json.minisig` release assets. Until that migration is completed, the
in-app automatic updater is not fully migrated to the ADX-Browser repository.

## Validation
- JavaScript syntax checked with Node.js.
- HTML parsed successfully.
- CSS parsed with no syntax errors.
- A Windows Rust/WebView2 build was not run in this environment. Build and smoke-test
  on a Windows GitHub Actions runner before distributing an installer.

## Not implemented in this refresh
Bookmarks manager, split view, browser extensions and an integrated AI assistant
need additional native/browser functionality. They are not represented as working
features in this build.


## Search provider update
- Brave Search is now the default search provider for fresh installs.
- Existing installations that had Google selected are migrated to Brave Search on startup.
- The Quick Launch Google shortcut has been replaced with Brave Search.
- The browser rendering runtime remains Microsoft Edge WebView2; this change does not replace it with the Brave browser engine.


## Glass, address bar and wallpaper update
- Transparency slider now maps correctly: higher transparency means a clearer surface.
- Address editing is inline in the omnibox; Ctrl+L and clicking the address field no longer open the command/search popup.
- New-tab wallpaper can be selected from the local PC (common browser-supported image formats) and reset from Settings. The original image blob is stored in IndexedDB in the local WebView2 browser profile; the UI Content Security Policy explicitly permits blob-backed background images.
- WebView2 UI background is configured as transparent to allow host content to show through transparent chrome surfaces. WebView2 backdrop blur cannot reliably sample pixels from a separate native WebView2 page surface; blur appearance is therefore strongest on the new-tab wallpaper and within browser UI surfaces.
