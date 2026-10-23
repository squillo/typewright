//! `Unknown`: TypeScript's `unknown`, the type of a value nothing is known about.
//!
//! The only way to use one is to narrow it (`Block::if_unknown_function`), exactly as TypeScript
//! demands. It is deliberately NOT `any`: `Reflect.get` is `any` in the DOM library, and the typed layer
//! models it as `unknown`, which is stricter and prints the same text. Not `NonNull` (`unknown` includes
//! `null`), so a `Nullable<Unknown>` has no spelling. `ts_type` is `None` (no `TsType::Unknown` yet).
//!
//! Revision History
//! - 2026-10-23T00:40:00Z @AI(PRD-875-EXT TW-4): NEW.

/// TypeScript's `unknown`.
#[derive(Debug)]
pub enum Unknown {}

impl crate::domain::typed::seal::Seal for Unknown {}

impl crate::domain::typed::ty::Ty for Unknown {
  fn ts_type() -> std::option::Option<crate::domain::ts_module::types::TsType> {
    std::option::Option::None
  }
}
