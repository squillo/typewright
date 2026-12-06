//! `Tables`: dom-gen's three checked tables, read from `dom-gen/`: the areas, the exclusions and the key names.
//!
//! One value, so `area_files` takes them as one parameter and stays within the seven arguments clippy allows a
//! function, now that the key ledger joins the area table and the exclusions. It borrows them, so the caller reads
//! each where it did (`&read_exclusions(..)?`, whose text a mutant row pins).
//!
//! Revision History
//! - 2026-11-25T20:09:15Z @AI(typewright-v1 TW-7 (c) EventIn/listen, on the owner's rulings "Two new traits", "Block::listen + ListenTarget", "capture: bool now", "Checked ledger" and "Skip them"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The checked tables the generated code is placed, filtered and named by.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Tables<'t> {
  /// `dom-gen/areas.toml`.
  pub areas: &'t crate::area_table::AreaTable,
  /// `dom-gen/exclusions.toml`.
  pub exclusions: &'t crate::exclusion_table::ExclusionTable,
  /// `dom-gen/keys.toml`.
  pub keys: &'t crate::key_ledger::KeyLedger,
}
