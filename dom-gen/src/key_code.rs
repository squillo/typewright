//! `KeyCode`: the generated key code, ready to place: each map's items and the two files of keys.
//!
//! Revision History
//! - 2026-11-25T20:09:15Z @AI(PRD-875-EXT TW-7 (c) EventIn/listen, on Scott's rulings "Two new traits", "Block::listen + ListenTarget", "capture: bool now", "Checked ledger" and "Skip them"): NEW.

/// What `render_key_code` renders.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct KeyCode {
  /// Each generated map's lib name, mapped to its file's items.
  pub maps: std::collections::BTreeMap<std::string::String, std::string::String>,
  /// `src/rust/dom/events.rs`.
  pub events: std::string::String,
  /// `src/rust/dom/tags.rs`.
  pub tags: std::string::String,
}
