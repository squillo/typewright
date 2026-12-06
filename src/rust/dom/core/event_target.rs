//! The generated members of the DOM's `EventTarget` (lib.dom.d.ts line 14374), for the hand marker `crate::rust::event_target::EventTarget`.
//!
//! The marker and its hand members stay hand-written; this file adds the members dom-gen generates, which every
//! subtype reaches through `Extends`. Do not edit: change dom-gen or `dom-gen/exclusions.toml`, then run
//! `cargo run --locked` in `dom-gen/`.
//!
//! Revision History
//! - 2026-11-21T14:33:06Z @AI(typewright-v1 TW-7 (c)-2, on the owner's rulings "Traits + prelude", "Exclude them too" and "Generated pub use file"): NEW, generated.
//! - 2026-11-22T00:32:26Z @AI(typewright-v1 TW-7 (c)-3, the plan's "`Assignable` and `T <: T|null`" mechanism): its members take `Assignable` arguments, generated.
//! - 2026-11-25T16:58:35Z @AI(typewright-v1 TW-7 (c) gated globals): the globals its interface declares, as `Block` methods, generated.

/// The generated members of `EventTarget`, for every value whose type extends it. Call one by its full path
/// (`EventTargetMembers::member(&value)`), or bring the trait into scope with the prelude.
pub trait EventTargetMembers<'s>: crate::rust::member_seal::MemberSeal {
  /// `self.dispatchEvent(event)` (lib.dom.d.ts line 14386).
  fn dispatch_event<A0: crate::rust::assignable::Assignable<crate::rust::event::Event>>(
    &self,
    event: &crate::rust::ex::Ex<'s, A0>,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_boolean::TsBoolean>,
    crate::error::build_error::BuildError,
  >;
}

impl<'s, I: crate::rust::extends::Extends<crate::rust::event_target::EventTarget>>
  EventTargetMembers<'s> for crate::rust::ex::Ex<'s, I>
{
  fn dispatch_event<A0: crate::rust::assignable::Assignable<crate::rust::event::Event>>(
    &self,
    event: &crate::rust::ex::Ex<'s, A0>,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_boolean::TsBoolean>,
    crate::error::build_error::BuildError,
  > {
    self.call_method(
      "dispatchEvent",
      std::vec![event.expr().clone()],
      event.refs(),
    )
  }
}

// The globals of lib.dom.d.ts that `EventTarget` declares, as `Block` methods.
impl<'s, 'b, R: crate::rust::ty::Ty, At: crate::rust::place::Place>
  crate::rust::block::Block<'s, 'b, R, At>
{
  /// `dispatchEvent(event)`, the global (lib.dom.d.ts line 43806), in a place that has the DOM.
  pub fn dispatch_event<A0: crate::rust::assignable::Assignable<crate::rust::event::Event>>(
    &mut self,
    event: &crate::rust::ex::Ex<'s, A0>,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_boolean::TsBoolean>,
    crate::error::build_error::BuildError,
  >
  where
    At: crate::rust::has::Has<crate::rust::dom::Dom>,
  {
    self.global_call(
      "dispatchEvent",
      std::vec![event.expr().clone()],
      event.refs(),
    )
  }
}
