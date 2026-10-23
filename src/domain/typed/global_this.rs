//! `GlobalThis`: the type of `globalThis`, the ambient global object.
//!
//! The script's root scope declares `globalThis` (`Block::global_this`), so it is an ordinary handle
//! with an id, not a free name. The only thing the first typed scripts do with it is hand it to
//! `Reflect.get` (`Block::reflect_get`). `ts_type` is `None`: it is never annotated.
//!
//! Revision History
//! - 2026-10-23T00:40:00Z @AI(PRD-875-EXT TW-4): NEW.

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
