//! `TsNumber`: TypeScript's `number`.
//!
//! `ts_type` is `number` (`TsType::Number`); see `ts_string` for why it once had none.
//!
//! Revision History
//! - 2026-10-22T14:50:00Z @AI(PRD-875-EXT TW-3): NEW.
//! - 2026-11-19T01:07:53Z @AI(PRD-875-EXT TW-11, record read, on Scott's word "Yes, spell all three"): `ts_type` is `Some(TsType::Number)`, the model's type being in HEAD; the test pins the spelling (it pinned `None`, as its justification said it would until this wiring).

/// TypeScript's `number`.
#[derive(Debug)]
pub enum TsNumber {}

impl crate::domain::typed::seal::Seal for TsNumber {}

impl crate::domain::typed::ty::Ty for TsNumber {
  fn ts_type() -> std::option::Option<crate::domain::ts_module::types::TsType> {
    std::option::Option::Some(crate::domain::ts_module::types::TsType::Number)
  }
}

impl crate::domain::typed::non_null::NonNull for TsNumber {}

#[cfg(test)]
mod tests {
  #[test]
  fn a_number_is_spelled_number() {
    // Test: the marker spells `number`.
    // Justification: every annotation of a number (a parameter, a `let`, a record's values) is derived from here.
    std::assert_eq!(
      <super::TsNumber as crate::domain::typed::ty::Ty>::ts_type(),
      std::option::Option::Some(crate::domain::ts_module::types::TsType::Number)
    );
  }
}
