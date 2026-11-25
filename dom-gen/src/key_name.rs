//! `KeyName`: the Rust name and path of one event or tag key.
//!
//! Revision History
//! - 2026-11-25T20:09:15Z @AI(PRD-875-EXT TW-7 (c) EventIn/listen, on Scott's rulings "Two new traits", "Block::listen + ListenTarget", "capture: bool now", "Checked ledger" and "Skip them"): NEW.

/// One key, as the generated code names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeyName {
  /// Its Rust name (`KeyDown`, `DivTag`, `CopyKey`).
  pub rust: std::string::String,
  /// Its path: `crate::rust::dom::events::KeyDown`, or a hand key's own (`crate::rust::click::Click`).
  pub path: std::string::String,
  /// Whether it is a hand key, whose struct and `EventKey` impl are hand-written.
  pub hand: bool,
}
