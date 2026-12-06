//! The generated members of the DOM's `MouseEvent` (lib.dom.d.ts line 25014), for the hand marker `crate::rust::mouse_event::MouseEvent`.
//!
//! The marker and its hand members stay hand-written; this file adds the members dom-gen generates, which every
//! subtype reaches through `Extends`. Do not edit: change dom-gen or `dom-gen/exclusions.toml`, then run
//! `cargo run --locked` in `dom-gen/`.
//!
//! Revision History
//! - 2026-11-21T14:33:06Z @AI(typewright-v1 TW-7 (c)-2, on the owner's rulings "Traits + prelude", "Exclude them too" and "Generated pub use file"): NEW, generated.
//! - 2026-11-22T00:32:26Z @AI(typewright-v1 TW-7 (c)-3, the plan's "`Assignable` and `T <: T|null`" mechanism): its members take `Assignable` arguments, generated.
//! - 2026-11-22T01:55:38Z @AI(typewright-v1 TW-7 (c)-4, the hand markers' generated ancestors): the `Extends` impls to its lib ancestors with generated markers, generated.

#[cfg(feature = "dom-ui-events")]
impl crate::rust::extends::Extends<crate::rust::dom::ui_events::ui_event::UiEvent>
  for crate::rust::mouse_event::MouseEvent
{
}

/// The generated members of `MouseEvent`, for every value whose type extends it. Call one by its full path
/// (`MouseEventMembers::member(&value)`), or bring the trait into scope with the prelude.
pub trait MouseEventMembers<'s>: crate::rust::member_seal::MemberSeal {
  /// `self.altKey` (lib.dom.d.ts line 25020).
  fn alt_key(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_boolean::TsBoolean>,
    crate::error::build_error::BuildError,
  >;
  /// `self.button` (lib.dom.d.ts line 25026).
  fn button(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_number::TsNumber>,
    crate::error::build_error::BuildError,
  >;
  /// `self.buttons` (lib.dom.d.ts line 25032).
  fn buttons(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_number::TsNumber>,
    crate::error::build_error::BuildError,
  >;
  /// `self.clientX` (lib.dom.d.ts line 25038).
  fn client_x(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_number::TsNumber>,
    crate::error::build_error::BuildError,
  >;
  /// `self.clientY` (lib.dom.d.ts line 25044).
  fn client_y(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_number::TsNumber>,
    crate::error::build_error::BuildError,
  >;
  /// `self.ctrlKey` (lib.dom.d.ts line 25050).
  fn ctrl_key(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_boolean::TsBoolean>,
    crate::error::build_error::BuildError,
  >;
  /// `self.layerX` (lib.dom.d.ts line 25056).
  fn layer_x(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_number::TsNumber>,
    crate::error::build_error::BuildError,
  >;
  /// `self.layerY` (lib.dom.d.ts line 25062).
  fn layer_y(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_number::TsNumber>,
    crate::error::build_error::BuildError,
  >;
  /// `self.metaKey` (lib.dom.d.ts line 25068).
  fn meta_key(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_boolean::TsBoolean>,
    crate::error::build_error::BuildError,
  >;
  /// `self.movementX` (lib.dom.d.ts line 25074).
  fn movement_x(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_number::TsNumber>,
    crate::error::build_error::BuildError,
  >;
  /// `self.movementY` (lib.dom.d.ts line 25080).
  fn movement_y(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_number::TsNumber>,
    crate::error::build_error::BuildError,
  >;
  /// `self.offsetX` (lib.dom.d.ts line 25086).
  fn offset_x(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_number::TsNumber>,
    crate::error::build_error::BuildError,
  >;
  /// `self.offsetY` (lib.dom.d.ts line 25092).
  fn offset_y(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_number::TsNumber>,
    crate::error::build_error::BuildError,
  >;
  /// `self.pageX` (lib.dom.d.ts line 25098).
  fn page_x(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_number::TsNumber>,
    crate::error::build_error::BuildError,
  >;
  /// `self.pageY` (lib.dom.d.ts line 25104).
  fn page_y(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_number::TsNumber>,
    crate::error::build_error::BuildError,
  >;
  /// `self.relatedTarget` (lib.dom.d.ts line 25110).
  fn related_target(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<
      's,
      crate::rust::nullable::Nullable<crate::rust::event_target::EventTarget>,
    >,
    crate::error::build_error::BuildError,
  >;
  /// `self.screenX` (lib.dom.d.ts line 25116).
  fn screen_x(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_number::TsNumber>,
    crate::error::build_error::BuildError,
  >;
  /// `self.screenY` (lib.dom.d.ts line 25122).
  fn screen_y(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_number::TsNumber>,
    crate::error::build_error::BuildError,
  >;
  /// `self.shiftKey` (lib.dom.d.ts line 25128).
  fn shift_key(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_boolean::TsBoolean>,
    crate::error::build_error::BuildError,
  >;
  /// `self.x` (lib.dom.d.ts line 25134).
  fn x(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_number::TsNumber>,
    crate::error::build_error::BuildError,
  >;
  /// `self.y` (lib.dom.d.ts line 25140).
  fn y(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_number::TsNumber>,
    crate::error::build_error::BuildError,
  >;
  /// `self.getModifierState(key_arg)` (lib.dom.d.ts line 25146).
  fn get_modifier_state<A0: crate::rust::assignable::Assignable<crate::rust::ts_string::TsString>>(
    &self,
    key_arg: &crate::rust::ex::Ex<'s, A0>,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_boolean::TsBoolean>,
    crate::error::build_error::BuildError,
  >;
}

impl<'s, I: crate::rust::extends::Extends<crate::rust::mouse_event::MouseEvent>>
  MouseEventMembers<'s> for crate::rust::ex::Ex<'s, I>
{
  fn alt_key(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_boolean::TsBoolean>,
    crate::error::build_error::BuildError,
  > {
    self.read_member("altKey")
  }
  fn button(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_number::TsNumber>,
    crate::error::build_error::BuildError,
  > {
    self.read_member("button")
  }
  fn buttons(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_number::TsNumber>,
    crate::error::build_error::BuildError,
  > {
    self.read_member("buttons")
  }
  fn client_x(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_number::TsNumber>,
    crate::error::build_error::BuildError,
  > {
    self.read_member("clientX")
  }
  fn client_y(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_number::TsNumber>,
    crate::error::build_error::BuildError,
  > {
    self.read_member("clientY")
  }
  fn ctrl_key(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_boolean::TsBoolean>,
    crate::error::build_error::BuildError,
  > {
    self.read_member("ctrlKey")
  }
  fn layer_x(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_number::TsNumber>,
    crate::error::build_error::BuildError,
  > {
    self.read_member("layerX")
  }
  fn layer_y(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_number::TsNumber>,
    crate::error::build_error::BuildError,
  > {
    self.read_member("layerY")
  }
  fn meta_key(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_boolean::TsBoolean>,
    crate::error::build_error::BuildError,
  > {
    self.read_member("metaKey")
  }
  fn movement_x(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_number::TsNumber>,
    crate::error::build_error::BuildError,
  > {
    self.read_member("movementX")
  }
  fn movement_y(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_number::TsNumber>,
    crate::error::build_error::BuildError,
  > {
    self.read_member("movementY")
  }
  fn offset_x(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_number::TsNumber>,
    crate::error::build_error::BuildError,
  > {
    self.read_member("offsetX")
  }
  fn offset_y(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_number::TsNumber>,
    crate::error::build_error::BuildError,
  > {
    self.read_member("offsetY")
  }
  fn page_x(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_number::TsNumber>,
    crate::error::build_error::BuildError,
  > {
    self.read_member("pageX")
  }
  fn page_y(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_number::TsNumber>,
    crate::error::build_error::BuildError,
  > {
    self.read_member("pageY")
  }
  fn related_target(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<
      's,
      crate::rust::nullable::Nullable<crate::rust::event_target::EventTarget>,
    >,
    crate::error::build_error::BuildError,
  > {
    self.read_member("relatedTarget")
  }
  fn screen_x(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_number::TsNumber>,
    crate::error::build_error::BuildError,
  > {
    self.read_member("screenX")
  }
  fn screen_y(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_number::TsNumber>,
    crate::error::build_error::BuildError,
  > {
    self.read_member("screenY")
  }
  fn shift_key(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_boolean::TsBoolean>,
    crate::error::build_error::BuildError,
  > {
    self.read_member("shiftKey")
  }
  fn x(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_number::TsNumber>,
    crate::error::build_error::BuildError,
  > {
    self.read_member("x")
  }
  fn y(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_number::TsNumber>,
    crate::error::build_error::BuildError,
  > {
    self.read_member("y")
  }
  fn get_modifier_state<
    A0: crate::rust::assignable::Assignable<crate::rust::ts_string::TsString>,
  >(
    &self,
    key_arg: &crate::rust::ex::Ex<'s, A0>,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_boolean::TsBoolean>,
    crate::error::build_error::BuildError,
  > {
    self.call_method(
      "getModifierState",
      std::vec![key_arg.expr().clone()],
      key_arg.refs(),
    )
  }
}
