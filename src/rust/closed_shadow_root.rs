//! `ClosedShadowRoot`: the closed shadow root of a `ShadowHost` (`Block::shadow_host`).
//!
//! It is a parent of the node doors (`ParentModel`), and its children are judged as flow content (`TextContent`):
//! a text node, or an element the script built from the closed `Insertable` list. Nothing else writes into it, so its
//! subtree holds only what those doors admit. A `ShadowRoot` found any other way is not one: a script may have made
//! it open, or filled it. It is spelled `ShadowRoot`. Each impl is `do_not_recommend`, so a refusal elsewhere never
//! lists it among the types that would do.
//!
//! Revision History
//! - 2026-12-27T23:10:26Z @AI(typewright-v1 0.2.0 overlay shadow host, on the owner's rulings "Update typewright" and "Shadow host door (Recommended)"): NEW.

/// The closed shadow root of a `ShadowHost` this script built.
pub enum ClosedShadowRoot {}

#[diagnostic::do_not_recommend]
impl crate::rust::seal::Seal for ClosedShadowRoot {}

#[diagnostic::do_not_recommend]
impl crate::rust::ty::Ty for ClosedShadowRoot {
  fn spelling()
  -> std::result::Result<crate::rust::spelling::Spelling, crate::error::build_error::BuildError> {
    <crate::rust::dom::core::shadow_root::ShadowRoot as crate::rust::ty::Ty>::spelling()
  }
}

#[diagnostic::do_not_recommend]
impl crate::rust::non_null::NonNull for ClosedShadowRoot {}

#[diagnostic::do_not_recommend]
impl crate::rust::ambient::Ambient for ClosedShadowRoot {
  type Reach =
    <crate::rust::dom::core::shadow_root::ShadowRoot as crate::rust::ambient::Ambient>::Reach;
}
