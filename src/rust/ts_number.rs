//! `TsNumber`: TypeScript's `number`.
//!
//! `ts_type` is `number` (`TsType::Number`); see `ts_string` for why it once had none.
//!
//! Revision History
//! - 2026-10-22T14:50:00Z @AI(typewright-v1 TW-3): NEW.
//! - 2026-11-19T01:07:53Z @AI(typewright-v1 TW-11, record read, on the owner's word "Yes, spell all three"): `ts_type` is `Some(TsType::Number)`, the model's type being in HEAD; the test pins the spelling (it pinned `None`, as its justification said it would until this wiring).
//! - 2026-11-19T14:55:20Z @AI(typewright-v1, the typed layer's move, on the owner's rulings "Move and re-pin" and "Move now, first"): `src/domain/typed` is `src/rust`, and every `domain::typed` path is `rust` (path only; no behaviour change).
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-22T16:46:54Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Make it total (Recommended)"): `spelling` in place of `ts_type`.
//! - 2026-12-23T16:27:40Z @AI(typewright-v1 0.2.0 Phase C C+D, on the owner's ruling "B: Ambient+Reach (Recommended)"): `Ambient`, appended last: its reach is `Everywhere`, since it names no DOM interface that lib.webworker.d.ts lacks, so a foreign global of it can be declared for every place.

/// TypeScript's `number`.
#[derive(Debug)]
pub enum TsNumber {}

impl crate::rust::seal::Seal for TsNumber {}

impl crate::rust::ty::Ty for TsNumber {
  fn spelling()
  -> std::result::Result<crate::rust::spelling::Spelling, crate::error::build_error::BuildError> {
    std::result::Result::Ok(crate::rust::spelling::Spelling::plain(
      crate::domain::ts_module::types::TsType::Number,
    ))
  }
}

impl crate::rust::non_null::NonNull for TsNumber {}

#[diagnostic::do_not_recommend]
impl crate::rust::ambient::Ambient for TsNumber {
  type Reach = crate::rust::everywhere::Everywhere;
}

#[cfg(test)]
mod tests {
  #[test]
  fn a_number_is_spelled_number() {
    // Test: the marker spells `number`.
    // Justification: every annotation of a number (a parameter, a `let`, a record's values) is derived from here.
    std::assert_eq!(
      <super::TsNumber as crate::rust::ty::Ty>::ts_type(),
      std::option::Option::Some(crate::domain::ts_module::types::TsType::Number)
    );
  }
}
