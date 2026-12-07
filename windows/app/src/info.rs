pub const APP_NAME: &str = "ADX";
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
pub const CREDIT: &str = "AnonDevX";
pub const COPYRIGHT: &str = "\u{a9} 2026 Achintha Bhagya Premarathna";
pub const PUBLISHER: &str = "Achintha Bhagya Premarathna";
pub const REPO: &str = "https://github.com/AchinthaBhagya/void-browser";
#[cfg(windows)]
pub const USER_AGENT: &str = concat!("ADX/", env!("CARGO_PKG_VERSION"));
