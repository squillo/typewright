//! `MarkerSpelling`: which core table spells a generated marker's type, and so whether it has a class read.
//!
//! Revision History
//! - 2026-11-21T08:21:34Z @AI(PRD-875-EXT TW-7 (c)-1, on Scott's rulings "Whole file, by area" and "Markers first"): NEW.

/// The table entry a generated marker's `ts_type` names, by its variant.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MarkerSpelling {
  /// A hand `DomInterface` variant with no hand marker (`HtmlFormElement`); it has a class.
  Hand(std::string::String),
  /// A `LibClass` variant, under `DomInterface::Lib`; it has a class.
  Class(std::string::String),
  /// A `LibType` variant, under `TsType::Lib`; it has no class, so no class read.
  Type(std::string::String),
}
