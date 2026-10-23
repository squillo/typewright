//! `GlobalThis`: the type of `globalThis`, the ambient global object.
//!
//! The script's root scope declares `globalThis` (`Block::global_this`), so it is an ordinary handle
//! with an id, not a free name. The only thing the first typed scripts do with it is hand it to
//! `Reflect.get` (`Block::reflect_get`). `ts_type` is `None`: it is never annotated.
//!
//! Revision History
//! - 2026-10-23T00:40:00Z @AI(PRD-875-EXT TW-4): NEW.
//! - 2026-10-23T14:25:04Z @AI(PRD-875-EXT production readiness): the same annotation-contract test.

/// The type of `globalThis`.
#[derive(Debug)]
pub enum GlobalThis {}

impl crate::domain::typed::seal::Seal for GlobalThis {}

impl crate::domain::typed::ty::Ty for GlobalThis {
  fn ts_type() -> std::option::Option<crate::domain::ts_module::types::TsType> {
    std::option::Option::None
  }
}

impl crate::domain::typed::non_null::NonNull for GlobalThis {}

#[cfg(test)]
mod tests {
  #[test]
  fn the_marker_has_no_spelling_so_a_parameter_of_it_is_refused_as_unannotatable() {
    // Test: the marker reports no spelling.
    // Justification: an annotation is always derived, never guessed: a type the model cannot spell must
    // read `None` so that declaring a parameter of it fails as `Unannotatable` and forces a model
    // addition. A marker that silently claimed a spelling would print a type TypeScript never checked.
    std::assert_eq!(
      <super::GlobalThis as crate::domain::typed::ty::Ty>::ts_type(),
      std::option::Option::None
    );
  }
}
