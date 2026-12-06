//! `KeyCode`: the generated key code, ready to place: each map's items and the two files of keys.
//!
//! Revision History
//! - 2026-11-25T20:09:15Z @AI(typewright-v1 TW-7 (c) EventIn/listen, on the owner's rulings "Two new traits", "Block::listen + ListenTarget", "capture: bool now", "Checked ledger" and "Skip them"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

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
