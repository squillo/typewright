//! `TsVoid`: TypeScript's `void`, the type of a function that returns nothing.
//!
//! Not `NonNull`: it is not a value type, so `Nullable<TsVoid>` is unrepresentable. It is the one
//! return type the first typed scopes support.
//!
//! Revision History
//! - 2026-10-22T14:50:00Z @AI(PRD-875-EXT TW-3): NEW.

/// TypeScript's `void`.
#[derive(Debug)]
pub enum TsVoid {}

impl crate::domain::typed::seal::Seal for TsVoid {}

impl crate::domain::typed::ty::Ty for TsVoid {
  fn ts_type() -> std::option::Option<crate::domain::ts_module::types::TsType> {
    std::option::Option::Some(crate::domain::ts_module::types::TsType::Void)
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn void_spells_the_void_type() {
    // Test: the marker's spelling is the model's `Void`.
    // Justification: an arrow's return annotation is derived from this.
    std::assert_eq!(
      <super::TsVoid as crate::domain::typed::ty::Ty>::ts_type(),
      std::option::Option::Some(crate::domain::ts_module::types::TsType::Void)
    );
  }
}
