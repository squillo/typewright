//! An extension URL is made only by `ExtensionUrl::get_url`: its path field is private.
//!
//! Revision History
//! - 2026-12-05T02:11:44Z @AI(PRD-875-EXT 14-stc-consumer, on Scott's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): NEW.

fn main() {
  let path = std::string::String::from("evil.js");
  let _ = typewright::domain::ts_module::extension_url::ExtensionUrl { path: path.leak() };
}
