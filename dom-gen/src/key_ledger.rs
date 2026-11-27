//! `KeyLedger`: `dom-gen/keys.toml`, the checked ledger of the Rust name of every event and tag key.
//!
//! Plan §3: "checked ledgers of 216 events and 230 tags". A DOM name is all lowercase (`pointerdown`), camelCase
//! (`clipPath`, `DOMContentLoaded`) or hyphenated (`annotation-xml`), so no rule can find its word breaks; the ledger
//! writes each Rust name once, by hand, and `read_key_ledger` checks that it spells the DOM name's letters.
//!
//! Revision History
//! - 2026-11-25T20:09:15Z @AI(PRD-875-EXT TW-7 (c) EventIn/listen, on Scott's rulings "Two new traits", "Block::listen + ListenTarget", "capture: bool now", "Checked ledger" and "Skip them"): NEW.
//! - 2026-11-27T21:17:15Z @AI(PRD-875-EXT security landing SEC-2, on Scott's ruling "One reductive landing first"): comment only. `[tag]` names no refused tag (`script`).

/// The two tables of `dom-gen/keys.toml`, each a DOM name mapped to its key's Rust name.
#[derive(Debug, Clone, PartialEq, Eq, Default, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct KeyLedger {
  /// `[event]`: each event name a generated event map declares (`pointerdown = "PointerDown"`).
  #[serde(default)]
  pub event: std::collections::BTreeMap<std::string::String, std::string::String>,
  /// `[tag]`: each tag name a generated tag map declares but a refused one (`script`), before the suffix `Tag`
  /// (`clipPath = "ClipPath"`).
  #[serde(default)]
  pub tag: std::collections::BTreeMap<std::string::String, std::string::String>,
}
