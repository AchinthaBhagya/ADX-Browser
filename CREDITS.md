# Credits

ADX is a rebranded and modified derivative maintained by **AnonDevX**. The upstream Void Browser was created by **dr.v0id  ·  TK NiRMAL**. Original attribution is retained and the project remains under the [MIT License](LICENSE).

© 2026 Achintha Bhagya Premarathna for ADX branding and modifications; upstream portions remain credited to their original authors.

## Engine

Pages are rendered by the Microsoft Edge WebView2 runtime, a shared system component installed with Windows 11 and most Windows 10 systems. ADX does not ship or modify it. Its license is Microsoft's and is shown in Windows under the runtime's own entry.

## Libraries

Every Rust crate ADX links is listed with its license in [DEPENDENCIES.md](DEPENDENCIES.md). The ones doing the heavy lifting:

- [webview2-com](https://github.com/wravery/webview2-rs) and [windows](https://github.com/microsoft/windows-rs) for the WebView2 and Win32 bindings.
- [minisign-verify](https://github.com/jedisct1/rust-minisign-verify) for update signatures.
- [psl](https://github.com/addr-rs/psl) for registrable-domain checks, built from the [Public Suffix List](https://publicsuffix.org/).
- [url](https://github.com/servo/rust-url), [serde](https://serde.rs/), [sha2](https://github.com/RustCrypto/hashes).
- [RustCrypto](https://github.com/RustCrypto) crates (aes, cbc, hmac, hkdf, pbkdf2, argon2, rsa) for the Bitwarden client.

Bitwarden is a trademark of Bitwarden, Inc. ADX is not affiliated with it. The Bitwarden client in ADX is its own code and contains none of Bitwarden's.

## Data

The tracking-parameter, redirect and Lite Shield lists in `shared/` are this project's own, written from public documentation of the parameters and hosts involved. The Public Suffix List is used under MPL-2.0.
