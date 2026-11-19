//! `TsString`: TypeScript's `string`.
//!
//! `ts_type` is `string` (`TsType::String`). Until the model's type was in HEAD this marker reported "no spelling
//! yet" and a string parameter was refused as `Unannotatable`; Scott's word "Yes, spell all three" (2026-11-19) made
//! the one-line change, with `number` and `boolean`.
//!
//! Revision History
//! - 2026-10-22T14:50:00Z @AI(PRD-875-EXT TW-3): NEW.
//! - 2026-11-19T01:07:53Z @AI(PRD-875-EXT TW-11, record read, on Scott's word "Yes, spell all three"): `ts_type` is `Some(TsType::String)`, the model's type being in HEAD; the test pins the spelling (it pinned `None`, as its justification said it would until this wiring).
//! - 2026-11-19T14:55:20Z @AI(PRD-875-EXT, the typed layer's move, on Scott's rulings "Move and re-pin" and "Move now, first"): `src/domain/typed` is `src/rust`, and every `domain::typed` path is `rust` (path only; no behaviour change).

/// TypeScript's `string`.
#[derive(Debug)]
pub enum TsString {}

impl crate::rust::seal::Seal for TsString {}

impl crate::rust::ty::Ty for TsString {
  fn ts_type() -> std::option::Option<crate::domain::ts_module::types::TsType> {
    std::option::Option::Some(crate::domain::ts_module::types::TsType::String)
  }
}

impl crate::rust::non_null::NonNull for TsString {}

#[cfg(test)]
mod tests {
  #[test]
  fn a_string_is_spelled_string() {
    // Test: the marker spells `string`.
    // Justification: every annotation of a string (a parameter, a `let`, a record's values) is derived from here.
    std::assert_eq!(
      <super::TsString as crate::rust::ty::Ty>::ts_type(),
      std::option::Option::Some(crate::domain::ts_module::types::TsType::String)
    );
  }
}
