//! `KeyName`: the Rust name and path of one event or tag key.
//!
//! Revision History
//! - 2026-11-25T20:09:15Z @AI(typewright-v1 TW-7 (c) EventIn/listen, on the owner's rulings "Two new traits", "Block::listen + ListenTarget", "capture: bool now", "Checked ledger" and "Skip them"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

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
