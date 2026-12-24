//! `Unknown`: TypeScript's `unknown`, the type of a value nothing is known about.
//!
//! The only way to use one is to narrow it (`Block::if_array`, `Block::guard_boolean`, or `Ex<Unknown>::narrow`
//! against a contract the consumer declares), exactly as TypeScript demands. It is deliberately NOT `any`:
//! `Reflect.get` is `any` in the DOM library, and the typed layer models it as `unknown`, which is stricter and
//! prints the same text. Not `NonNull` (`unknown` includes `null`), so a `Nullable<Unknown>` has no spelling.
//! `ts_type` is `TsType::Unknown` (the owner's ruling, 2026-11-18), so a parameter of it is annotated `unknown`,
//! which TypeScript checks and which still forces the narrowing.
//!
//! Revision History
//! - 2026-10-23T00:40:00Z @AI(typewright-v1 TW-4): NEW.
//! - 2026-10-23T14:25:04Z @AI(typewright-v1 production readiness): the same annotation-contract test.
//! - 2026-11-18T02:45:00Z @AI(typewright-v1 TW-11 L10 follow-up): the module paragraph no longer says there is no `TsType::Unknown`; docs only, behaviour unchanged.
//! - 2026-11-18T12:51:00Z @AI(typewright-v1 TW-11 L10, the owner's ruling 2026-11-18 "Yes, spell it unknown"): `ts_type` is `Some(TsType::Unknown)`; the test's expected value, name and justification follow (the model can now spell the type).
//! - 2026-11-19T14:55:20Z @AI(typewright-v1, the typed layer's move, on the owner's rulings "Move and re-pin" and "Move now, first"): `src/domain/typed` is `src/rust`, and every `domain::typed` path is `rust` (path only; no behaviour change).
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-12T18:24:57Z @AI(typewright-v1 0.2.0 Phase B, on the owner's ruling "Contracts only (Recommended)"): the narrowing doors named in place of the removed `Block::if_unknown_function`; docs only.
//! - 2026-12-22T16:46:54Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Make it total (Recommended)"): `spelling` in place of `ts_type`.
//! - 2026-12-23T16:27:40Z @AI(typewright-v1 0.2.0 Phase C C+D, on the owner's ruling "B: Ambient+Reach (Recommended)"): `Ambient`, appended last: its reach is `Everywhere`, since it names no DOM interface that lib.webworker.d.ts lacks, so a foreign global of it can be declared for every place.

/// TypeScript's `unknown`.
#[derive(Debug)]
pub enum Unknown {}

impl crate::rust::seal::Seal for Unknown {}

impl crate::rust::ty::Ty for Unknown {
  fn spelling()
  -> std::result::Result<crate::rust::spelling::Spelling, crate::error::build_error::BuildError> {
    std::result::Result::Ok(crate::rust::spelling::Spelling::plain(
      crate::domain::ts_module::types::TsType::Unknown,
    ))
  }
}

#[diagnostic::do_not_recommend]
impl crate::rust::ambient::Ambient for Unknown {
  type Reach = crate::rust::everywhere::Everywhere;
}

#[cfg(test)]
mod tests {
  #[test]
  fn the_marker_is_spelled_unknown() {
    // Test: the marker reports `TsType::Unknown` (the owner's ruling, 2026-11-18, changed this expected value from
    // `None`).
    // Justification: an annotation is always derived, never guessed. The model can spell `unknown` since TW-11
    // L10, so a parameter of this marker is annotated with exactly that type; `any` here would let a value be
    // used without the narrowing TypeScript demands, and `None` would refuse a type the model can print.
    std::assert_eq!(
      <super::Unknown as crate::rust::ty::Ty>::ts_type(),
      std::option::Option::Some(crate::domain::ts_module::types::TsType::Unknown)
    );
  }
}
