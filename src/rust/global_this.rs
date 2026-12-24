//! `GlobalThis`: the type of `globalThis`, the ambient global object.
//!
//! The script's root scope declares `globalThis` (`Block::global_this`), so it is an ordinary handle
//! with an id, not a free name. The only thing the first typed scripts do with it is hand it to
//! `Reflect.get` (`Block::reflect_get`). It is spelled `typeof globalThis` (`TsType::TypeofGlobalThis`, the
//! owner's ruling "Spell all (Recommended)"); the root frame's declaration of `globalThis` means no name of the
//! script's own can stand for it.
//!
//! Revision History
//! - 2026-10-23T00:40:00Z @AI(typewright-v1 TW-4): NEW.
//! - 2026-10-23T14:25:04Z @AI(typewright-v1 production readiness): the same annotation-contract test.
//! - 2026-11-19T14:55:20Z @AI(typewright-v1, the typed layer's move, on the owner's rulings "Move and re-pin" and "Move now, first"): `src/domain/typed` is `src/rust`, and every `domain::typed` path is `rust` (path only; no behaviour change).
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-22T05:24:24Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Spell all (Recommended)"): spelled `typeof globalThis` (`TsType::TypeofGlobalThis`); the doc says so; the test asserts it in place of `None`.
//! - 2026-12-22T16:46:54Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Make it total (Recommended)"): `spelling` in place of `ts_type`.
//! - 2026-12-23T16:27:40Z @AI(typewright-v1 0.2.0 Phase C C+D, on the owner's ruling "B: Ambient+Reach (Recommended)"): `Ambient`, appended last: its reach is `Everywhere`, since it names no DOM interface that lib.webworker.d.ts lacks, so a foreign global of it can be declared for every place.

/// The type of `globalThis`.
#[derive(Debug)]
pub enum GlobalThis {}

impl crate::rust::seal::Seal for GlobalThis {}

impl crate::rust::ty::Ty for GlobalThis {
  fn spelling()
  -> std::result::Result<crate::rust::spelling::Spelling, crate::error::build_error::BuildError> {
    std::result::Result::Ok(crate::rust::spelling::Spelling::plain(
      crate::domain::ts_module::types::TsType::TypeofGlobalThis,
    ))
  }
}

impl crate::rust::non_null::NonNull for GlobalThis {}

#[diagnostic::do_not_recommend]
impl crate::rust::ambient::Ambient for GlobalThis {
  type Reach = crate::rust::everywhere::Everywhere;
}

#[cfg(test)]
mod tests {
  #[test]
  fn the_marker_is_spelled_typeof_global_this() {
    // Test: the marker is spelled `typeof globalThis`.
    // Justification: `globalThis` has no interface of its own in lib.dom.d.ts that names exactly it, so its type is
    // the query of the value; `Window` would be wrong in a worker, and `object` would lose every member.
    std::assert_eq!(
      <super::GlobalThis as crate::rust::ty::Ty>::ts_type(),
      std::option::Option::Some(crate::domain::ts_module::types::TsType::TypeofGlobalThis)
    );
  }
}
