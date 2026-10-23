//! `TsNumber`: TypeScript's `number`.
//!
//! `ts_type` is `None` until the model's `TsType::Number` is committed; see `ts_string` for why.
//!
//! Revision History
//! - 2026-10-22T14:50:00Z @AI(PRD-875-EXT TW-3): NEW.

/// TypeScript's `number`.
#[derive(Debug)]
pub enum TsNumber {}

impl crate::domain::typed::seal::Seal for TsNumber {}

impl crate::domain::typed::ty::Ty for TsNumber {
  fn ts_type() -> std::option::Option<crate::domain::ts_module::types::TsType> {
    std::option::Option::None
  }
}

impl crate::domain::typed::non_null::NonNull for TsNumber {}

#[cfg(test)]
mod tests {
  #[test]
  fn a_number_has_no_spelling_until_the_model_commits_one() {
    // Test: the marker reports no spelling.
    // Justification: PENDING `TsType::Number` in HEAD (see `ts_string`); changes with that wiring.
    std::assert_eq!(
      <super::TsNumber as crate::domain::typed::ty::Ty>::ts_type(),
      std::option::Option::None
    );
  }
}
