//! `InWalk`: the return type of a walk body's block, which is not a function body.
//!
//! A `Block`'s `R` is the return type of the function it builds, and `bail` and the early-return guards exist only in
//! a `void` block, so `return;` can never contradict a signature. A walk body (`Block::walk`, `WalkBody`) is not a
//! function body: a `return;` in it would leave the function around the loop, not the item. Its block's `R` is this
//! marker, so nothing that prints `return` is offered there, while `if_` and every other statement that does not leave
//! the block is. Nothing ever has this type: it is uninhabited, has no spelling (`ts_type` is `None`), and is not a
//! value type (`ValueTy`), so no arrow returns one.
//!
//! Revision History
//! - 2026-12-01T18:26:27Z @AI(typewright-v1 tour gap G9, on the owner's ruling "Typed list recursion (Recommended)"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The `R` of a walk body's block.
#[derive(Debug)]
pub enum InWalk {}

impl crate::rust::seal::Seal for InWalk {}

impl crate::rust::ty::Ty for InWalk {
  fn ts_type() -> std::option::Option<crate::domain::ts_module::types::TsType> {
    std::option::Option::None
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn a_walk_body_returns_no_type_and_spells_none() {
    // Test: the marker has no spelling.
    // Justification: a walk body is no function, so no annotation may ever be derived from its block's return type;
    // a spelling here would let one print.
    std::assert_eq!(
      <super::InWalk as crate::rust::ty::Ty>::ts_type(),
      std::option::Option::None
    );
  }
}
