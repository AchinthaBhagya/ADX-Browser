# ADX Browser branding

ADX Browser is the product name and the only user-facing application identity.
The original MIT license and required upstream attribution are retained in
`CREDITS.md` and `LICENSE`. The ADX emblem supplied by Achintha Bhagya
Premarathna is used as the product logo.

New profile folders, logs, Windows credentials, registry entries, custom URL
scheme, process mutex, Rust crate names, updater endpoints, and website links use
ADX naming. On first launch, existing profile data is moved from legacy
application folders when possible. Existing saved credentials remain readable
through a compatibility fallback and new credentials use ADX identifiers.

New installations use `%LOCALAPPDATA%\Programs\ADX` and the `adx.exe`
executable.
