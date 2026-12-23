//! `MarkerSpelling`: which core table spells a generated marker's type, and so whether it has a class read.
//!
//! Revision History
//! - 2026-11-21T08:21:34Z @AI(typewright-v1 TW-7 (c)-1, on the owner's rulings "Whole file, by area" and "Markers first"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-22T16:46:54Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Make it total (Recommended)"): the doc reads `spelling`, the one required `Ty` item, in place of `ts_type`.

/// The table entry a generated marker's `spelling` names, by its variant.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MarkerSpelling {
  /// A hand `DomInterface` variant with no hand marker (`HtmlFormElement`); it has a class.
  Hand(std::string::String),
  /// A `LibClass` variant, under `DomInterface::Lib`; it has a class.
  Class(std::string::String),
  /// A `LibType` variant, under `TsType::Lib`; it has no class, so no class read.
  Type(std::string::String),
}
