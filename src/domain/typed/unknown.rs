//! `Unknown`: TypeScript's `unknown`, the type of a value nothing is known about.
//!
//! The only way to use one is to narrow it (`Block::if_unknown_function`), exactly as TypeScript
//! demands. It is deliberately NOT `any`: `Reflect.get` is `any` in the DOM library, and the typed layer
//! models it as `unknown`, which is stricter and prints the same text. Not `NonNull` (`unknown` includes
//! `null`), so a `Nullable<Unknown>` has no spelling. `ts_type` is `None`, so a parameter of it is refused as
//! `Unannotatable`. `TsType::Unknown` exists since TW-11 L10; giving the marker that spelling changes the pinned
//! expectation of the test below, and waits for a ruling.
//!
//! Revision History
//! - 2026-10-23T00:40:00Z @AI(PRD-875-EXT TW-4): NEW.
//! - 2026-10-23T14:25:04Z @AI(PRD-875-EXT production readiness): the same annotation-contract test.
//! - 2026-11-18T02:45:00Z @AI(PRD-875-EXT TW-11 L10 follow-up): the module paragraph no longer says there is no `TsType::Unknown`; docs only, behaviour unchanged.

/// TypeScript's `unknown`.
#[derive(Debug)]
pub enum Unknown {}

impl crate::domain::typed::seal::Seal for Unknown {}

impl crate::domain::typed::ty::Ty for Unknown {
  fn ts_type() -> std::option::Option<crate::domain::ts_module::types::TsType> {
    std::option::Option::None
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn the_marker_has_no_spelling_so_a_parameter_of_it_is_refused_as_unannotatable() {
    // Test: the marker reports no spelling.
    // Justification: an annotation is always derived, never guessed: a type the model cannot spell must
    // read `None` so that declaring a parameter of it fails as `Unannotatable` and forces a model
    // addition. A marker that silently claimed a spelling would print a type TypeScript never checked.
    std::assert_eq!(
      <super::Unknown as crate::domain::typed::ty::Ty>::ts_type(),
      std::option::Option::None
    );
  }
}
