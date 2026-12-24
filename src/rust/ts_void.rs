//! `TsVoid`: TypeScript's `void`, the type of a function that returns nothing.
//!
//! Not `NonNull`: it is not a value type, so `Nullable<TsVoid>` is unrepresentable. It is the one
//! return type the first typed scopes support.
//!
//! Revision History
//! - 2026-10-22T14:50:00Z @AI(typewright-v1 TW-3): NEW.
//! - 2026-11-19T14:55:20Z @AI(typewright-v1, the typed layer's move, on the owner's rulings "Move and re-pin" and "Move now, first"): `src/domain/typed` is `src/rust`, and every `domain::typed` path is `rust` (path only; no behaviour change).
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-22T16:46:54Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Make it total (Recommended)"): `spelling` in place of `ts_type`.
//! - 2026-12-23T16:27:40Z @AI(typewright-v1 0.2.0 Phase C C+D, on the owner's ruling "B: Ambient+Reach (Recommended)"): `Ambient`, appended last: its reach is `Everywhere`, since it names no DOM interface that lib.webworker.d.ts lacks, so a foreign global of it can be declared for every place.

/// TypeScript's `void`.
#[derive(Debug)]
pub enum TsVoid {}

impl crate::rust::seal::Seal for TsVoid {}

impl crate::rust::ty::Ty for TsVoid {
  fn spelling()
  -> std::result::Result<crate::rust::spelling::Spelling, crate::error::build_error::BuildError> {
    std::result::Result::Ok(crate::rust::spelling::Spelling::plain(
      crate::domain::ts_module::types::TsType::Void,
    ))
  }
}

#[diagnostic::do_not_recommend]
impl crate::rust::ambient::Ambient for TsVoid {
  type Reach = crate::rust::everywhere::Everywhere;
}

#[cfg(test)]
mod tests {
  #[test]
  fn void_spells_the_void_type() {
    // Test: the marker's spelling is the model's `Void`.
    // Justification: an arrow's return annotation is derived from this.
    std::assert_eq!(
      <super::TsVoid as crate::rust::ty::Ty>::ts_type(),
      std::option::Option::Some(crate::domain::ts_module::types::TsType::Void)
    );
  }
}
