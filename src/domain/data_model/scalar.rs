//! `Scalar`: a fixed-width boolean, string or number of the data model.
//!
//! Every width spells `number` in TypeScript (N_BOOK §24.8 "Type Mapping": `u8`-`u64`, `i8`-`i64`, `f32`, `f64`).
//! The width is kept, because it is the declaration's, even though TypeScript reads one type.
//!
//! Revision History
//! - 2026-11-19T13:51:00Z @AI(typewright-v1, the data model, on the owner's ruling "One Rust-semantic core"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// A scalar of the data model.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Scalar {
  /// `bool`.
  Bool,
  /// `String` in Rust, `str` in N Lang: UTF-8 text.
  Str,
  /// `u8`.
  U8,
  /// `u16`.
  U16,
  /// `u32`.
  U32,
  /// `u64`.
  U64,
  /// `i8`.
  I8,
  /// `i16`.
  I16,
  /// `i32`.
  I32,
  /// `i64`.
  I64,
  /// `f32`.
  F32,
  /// `f64`.
  F64,
}

impl Scalar {
  /// The TypeScript type of this scalar.
  pub fn ts_type(self) -> crate::domain::ts_module::types::TsType {
    match self {
      Scalar::Bool => crate::domain::ts_module::types::TsType::Boolean,
      Scalar::Str => crate::domain::ts_module::types::TsType::String,
      Scalar::U8
      | Scalar::U16
      | Scalar::U32
      | Scalar::U64
      | Scalar::I8
      | Scalar::I16
      | Scalar::I32
      | Scalar::I64
      | Scalar::F32
      | Scalar::F64 => crate::domain::ts_module::types::TsType::Number,
    }
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn every_scalar_spells_its_section_24_8_type() {
    // Test: `bool` is `boolean`, a string is `string`, and every integer and float width is `number`.
    // Justification: N_BOOK §24.8's Type Mapping is the one table; a width that spelled `string` would describe a
    // wire the value is never written as.
    std::assert_eq!(
      super::Scalar::Bool.ts_type(),
      crate::domain::ts_module::types::TsType::Boolean
    );
    std::assert_eq!(
      super::Scalar::Str.ts_type(),
      crate::domain::ts_module::types::TsType::String
    );
    for width in [
      super::Scalar::U8,
      super::Scalar::U16,
      super::Scalar::U32,
      super::Scalar::U64,
      super::Scalar::I8,
      super::Scalar::I16,
      super::Scalar::I32,
      super::Scalar::I64,
      super::Scalar::F32,
      super::Scalar::F64,
    ] {
      std::assert_eq!(
        width.ts_type(),
        crate::domain::ts_module::types::TsType::Number,
        "{width:?}"
      );
    }
  }
}
