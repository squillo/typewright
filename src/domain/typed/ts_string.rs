//! `TsString`: TypeScript's `string`.
//!
//! `ts_type` is `None` until the model's `TsType::String` is committed (it is in the working tree
//! from the PRD-608-EXT ONS-6 lane and not yet in HEAD). Referencing it here would break a clean
//! clone, so this marker reports "no spelling yet" and a string PARAMETER is refused as
//! `Unannotatable` meanwhile; once that lane lands this becomes a one-line change plus its test.
//!
//! Revision History
//! - 2026-10-22T14:50:00Z @AI(PRD-875-EXT TW-3): NEW.

/// TypeScript's `string`.
#[derive(Debug)]
pub enum TsString {}

impl crate::domain::typed::seal::Seal for TsString {}

impl crate::domain::typed::ty::Ty for TsString {
  fn ts_type() -> std::option::Option<crate::domain::ts_module::types::TsType> {
    std::option::Option::None
  }
}

impl crate::domain::typed::non_null::NonNull for TsString {}

#[cfg(test)]
mod tests {
  #[test]
  fn a_string_has_no_spelling_until_the_model_commits_one() {
    // Test: the marker reports no spelling.
    // Justification: PENDING `TsType::String` in HEAD (see the module docs); this test changes with
    // that one-line wiring, in the same commit.
    std::assert_eq!(
      <super::TsString as crate::domain::typed::ty::Ty>::ts_type(),
      std::option::Option::None
    );
  }
}
