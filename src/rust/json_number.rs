//! `JsonNumber`: a number whose JSON text is that number: finite, so never `NaN` or an infinity, which
//! `JSON.stringify` writes as `null`.
//!
//! SEALED: made only by `Block::guard_json_number`, which reads it from text through `guard_number` (the owner's G8 ruling
//! "Guard NaN and blank (Recommended)") and also returns early on an infinity, and by `Block::json_number`, which
//! takes a finite Rust literal. A raw `TsNumber` is not `JsonText` (pinned by `tests/ui`). It is spelled `number`, and
//! `number` widens it to a `TsNumber`.
//!
//! Revision History
//! - 2026-12-05T03:12:52Z @AI(typewright-v1 14-stc-consumer, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"; and G8 "Guard NaN and blank (Recommended)"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-22T16:46:54Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Make it total (Recommended)"): `spelling` in place of `ts_type`.
//! - 2026-12-23T16:27:40Z @AI(typewright-v1 0.2.0 Phase C C+D, on the owner's ruling "B: Ambient+Reach (Recommended)"): `Ambient`, appended last: its reach is `Everywhere`, since it names no DOM interface that lib.webworker.d.ts lacks, so a foreign global of it can be declared for every place.

/// A finite number.
#[derive(Debug)]
pub enum JsonNumber {}

impl crate::rust::seal::Seal for JsonNumber {}

impl crate::rust::ty::Ty for JsonNumber {
  fn spelling()
  -> std::result::Result<crate::rust::spelling::Spelling, crate::error::build_error::BuildError> {
    std::result::Result::Ok(crate::rust::spelling::Spelling::plain(
      crate::domain::ts_module::types::TsType::Number,
    ))
  }
}

impl<'s> crate::rust::ex::Ex<'s, JsonNumber> {
  /// The same value as a `TsNumber`. Nothing is printed: the two are spelled alike.
  pub fn number(&self) -> crate::rust::ex::Ex<'s, crate::rust::ts_number::TsNumber> {
    crate::rust::ex::Ex::from_parts(self.expr().clone(), self.refs().to_vec())
  }
}

#[diagnostic::do_not_recommend]
impl crate::rust::ambient::Ambient for JsonNumber {
  type Reach = crate::rust::everywhere::Everywhere;
}
