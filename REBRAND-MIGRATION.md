# ADX-only product identity migration

This source package uses ADX as the product identity throughout the application,
UI, custom WebView2 scheme (`adx://`), Rust crate names, Windows instance mutex,
logs, environment variables, installer metadata, updater repository URLs, and
project website links.

## Existing user data

On first launch, the application migrates the previous roaming and local profile
folders into `%APPDATA%\ADX` and `%LOCALAPPDATA%\ADX` when possible. If both old
and new folders exist, missing files are copied into the ADX folders and the old
folder is left as a backup. If migration cannot complete, the old folder remains
usable. Saved Windows credentials are written with ADX identifiers while old
credential entries remain readable and removable. This compatibility code is
internal and does not display the previous product name in the UI.

## Attribution

The upstream project's name and author attribution remain in `CREDITS.md`, and
the original MIT license is retained. These are required provenance/legal
notices, not product branding.

## Release updater

The updater now checks releases in `AchinthaBhagya/ADX-Browser`. Before enabling
signed auto-updates for public releases, generate a new signing keypair, update
the production `PUBLIC_KEY` in `windows/core/src/update.rs`, and add the matching
private seed as the GitHub Actions secret `ADX_SIGNING_KEY`. Never commit the
private seed. The existing test fixture uses a separate test-only key.

## Validation status

JavaScript syntax checks passed for the browser UI and website scripts. A Rust
build and Windows/WebView2 smoke test were not run in this environment because
Rust/Cargo and a Windows runner are unavailable here. Run the repository's
Windows GitHub Actions workflow before publishing an installer.
