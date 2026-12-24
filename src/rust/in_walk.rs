//! `InWalk`: the return type of a walk body's block, which is not a function body.
//!
//! A `Block`'s `R` is the return type of the function it builds, and `bail` and the early-return guards exist only in
//! a `void` block, so `return;` can never contradict a signature. A walk body (`Block::walk`, `WalkBody`) is not a
//! function body: a `return;` in it would leave the function around the loop, not the item. Its block's `R` is this
//! marker, so nothing that prints `return` is offered there, while `if_` and every other statement that does not leave
//! the block is. Nothing ever has this type: it is uninhabited, is spelled `never`, the type no value has (the owner's
//! ruling "Spell all (Recommended)"), and is not a value type (`ValueTy`), so no arrow returns one.
//!
//! Revision History
//! - 2026-12-01T18:26:27Z @AI(typewright-v1 tour gap G9, on the owner's ruling "Typed list recursion (Recommended)"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-22T05:24:24Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Spell all (Recommended)"): spelled `never`, the type no value has; the doc says so; the test asserts it in place of `None`.
//! - 2026-12-22T16:46:54Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Make it total (Recommended)"): `spelling` in place of `ts_type`.
//! - 2026-12-23T16:27:40Z @AI(typewright-v1 0.2.0 Phase C C+D, on the owner's ruling "B: Ambient+Reach (Recommended)"): `Ambient`, appended last: its reach is `Everywhere`, since it names no DOM interface that lib.webworker.d.ts lacks, so a foreign global of it can be declared for every place.

/// The `R` of a walk body's block.
#[derive(Debug)]
pub enum InWalk {}

impl crate::rust::seal::Seal for InWalk {}

impl crate::rust::ty::Ty for InWalk {
  fn spelling()
  -> std::result::Result<crate::rust::spelling::Spelling, crate::error::build_error::BuildError> {
    std::result::Result::Ok(crate::rust::spelling::Spelling::plain(
      crate::domain::ts_module::types::TsType::Never,
    ))
  }
}

#[diagnostic::do_not_recommend]
impl crate::rust::ambient::Ambient for InWalk {
  type Reach = crate::rust::everywhere::Everywhere;
}

#[cfg(test)]
mod tests {
  #[test]
  fn a_walk_body_returns_no_value_and_is_spelled_never() {
    // Test: the marker is spelled `never`.
    // Justification: nothing has this type, which is what `never` says; any other spelling would claim a value a walk
    // body's block could return.
    std::assert_eq!(
      <super::InWalk as crate::rust::ty::Ty>::ts_type(),
      std::option::Option::Some(crate::domain::ts_module::types::TsType::Never)
    );
  }
}
