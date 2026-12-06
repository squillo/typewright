//! `hand_key_path`: the Rust path of a hand event key, from the file its `EventKey` impl is in.
//!
//! Revision History
//! - 2026-11-25T20:09:15Z @AI(typewright-v1 TW-7 (c) EventIn/listen, on the owner's rulings "Two new traits", "Block::listen + ListenTarget", "capture: bool now", "Checked ledger" and "Skip them"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The path of `key`: `src/rust/click.rs` and `Click` is `crate::rust::click::Click`, and a `mod.rs` names its
/// directory's module (as `hand_marker_path` does for a marker).
pub fn hand_key_path(key: &crate::hand_event_key::HandEventKey) -> std::string::String {
  let module = key
    .file
    .strip_prefix("src/")
    .unwrap_or(&key.file)
    .trim_end_matches(".rs")
    .trim_end_matches("/mod")
    .replace('/', "::");
  std::format!("crate::{module}::{}", key.name)
}

#[cfg(test)]
mod tests {
  fn key(file: &str) -> crate::hand_event_key::HandEventKey {
    crate::hand_event_key::HandEventKey {
      name: std::string::String::from("Click"),
      dom_name: std::string::String::from("click"),
      delivers: std::string::String::from("MouseEvent"),
      file: std::string::String::from(file),
    }
  }

  #[test]
  fn a_hand_keys_file_is_its_module_path_under_crate() {
    // Test: `src/rust/click.rs` is `crate::rust::click::Click`, and `src/rust/keys/mod.rs` is
    // `crate::rust::keys::Click`.
    // Justification: a map's `EventIn` impl for a hand key names it by this path, so a wrong one does not compile.
    std::assert_eq!(
      super::hand_key_path(&key("src/rust/click.rs")),
      "crate::rust::click::Click"
    );
    std::assert_eq!(
      super::hand_key_path(&key("src/rust/keys/mod.rs")),
      "crate::rust::keys::Click"
    );
  }
}
