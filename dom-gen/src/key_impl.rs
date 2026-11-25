//! `KeyImpl`: one (map, name) pair of a generated map, ready to render as an `EventIn` or `TagIn` impl.
//!
//! Revision History
//! - 2026-11-25T20:09:15Z @AI(PRD-875-EXT TW-7 (c) EventIn/listen, on Scott's rulings "Two new traits", "Block::listen + ListenTarget", "capture: bool now", "Checked ledger" and "Skip them"): NEW.

/// A name of one map, with its key and the marker it gives.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeyImpl {
  /// The key's path (`crate::rust::dom::events::KeyDown`).
  pub key: std::string::String,
  /// The name as lib.dom.d.ts writes it (`keydown`).
  pub dom: std::string::String,
  /// The path of the marker the name gives on this map (the event delivered, or the element made).
  pub value: std::string::String,
  /// That type as lib.dom.d.ts writes it (`KeyboardEvent`).
  pub lib: std::string::String,
  /// The 1-based line of the name's nearest declaration.
  pub line: u32,
  /// The areas the marker needs beyond the map's closure, which gate the impl.
  pub gate: std::collections::BTreeSet<std::string::String>,
}
