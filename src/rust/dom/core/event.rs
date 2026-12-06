//! The generated members of the DOM's `Event` (lib.dom.d.ts line 14158), for the hand marker `crate::rust::event::Event`.
//!
//! The marker and its hand members stay hand-written; this file adds the members dom-gen generates, which every
//! subtype reaches through `Extends`. Do not edit: change dom-gen or `dom-gen/exclusions.toml`, then run
//! `cargo run --locked` in `dom-gen/`.
//!
//! Revision History
//! - 2026-11-21T14:33:06Z @AI(typewright-v1 TW-7 (c)-2, on the owner's rulings "Traits + prelude", "Exclude them too" and "Generated pub use file"): NEW, generated.
//! - 2026-11-24T16:05:04Z @AI(typewright-v1 TW-7 (c) constants, on the owner's rulings "Read by name" and "Upper-case it"): its constants, as `DomConstant` associated consts, generated.
//! - 2026-11-26T14:23:42Z @AI(typewright-v1 TW-7 (c) arrays, on the owner's rulings "Make it NonNull", "New `TsReadonlyArray<T>`" and "Exact element only"): it names arrays (`TsArray<T>`, `TsReadonlyArray<T>`), dictionaries they made buildable, or dictionaries and literal types they moved (members that take or give one, or their modules), or it is one they moved, or its marker widens through one, generated.

/// The generated members of `Event`, for every value whose type extends it. Call one by its full path
/// (`EventMembers::member(&value)`), or bring the trait into scope with the prelude.
pub trait EventMembers<'s>: crate::rust::member_seal::MemberSeal {
  /// `self.bubbles` (lib.dom.d.ts line 14164).
  fn bubbles(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_boolean::TsBoolean>,
    crate::error::build_error::BuildError,
  >;
  /// `self.cancelable` (lib.dom.d.ts line 14177).
  fn cancelable(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_boolean::TsBoolean>,
    crate::error::build_error::BuildError,
  >;
  /// `self.composed` (lib.dom.d.ts line 14183).
  fn composed(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_boolean::TsBoolean>,
    crate::error::build_error::BuildError,
  >;
  /// `self.currentTarget` (lib.dom.d.ts line 14189).
  fn current_target(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<
      's,
      crate::rust::nullable::Nullable<crate::rust::event_target::EventTarget>,
    >,
    crate::error::build_error::BuildError,
  >;
  /// `self.defaultPrevented` (lib.dom.d.ts line 14195).
  fn default_prevented(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_boolean::TsBoolean>,
    crate::error::build_error::BuildError,
  >;
  /// `self.eventPhase` (lib.dom.d.ts line 14201).
  fn event_phase(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_number::TsNumber>,
    crate::error::build_error::BuildError,
  >;
  /// `self.isTrusted` (lib.dom.d.ts line 14207).
  fn is_trusted(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_boolean::TsBoolean>,
    crate::error::build_error::BuildError,
  >;
  /// `self.target` (lib.dom.d.ts line 14227).
  fn target(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<
      's,
      crate::rust::nullable::Nullable<crate::rust::event_target::EventTarget>,
    >,
    crate::error::build_error::BuildError,
  >;
  /// `self.timeStamp` (lib.dom.d.ts line 14233).
  fn time_stamp(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_number::TsNumber>,
    crate::error::build_error::BuildError,
  >;
  /// `self.type` (lib.dom.d.ts line 14239).
  fn type_(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_string::TsString>,
    crate::error::build_error::BuildError,
  >;
  /// `self.composedPath()` (lib.dom.d.ts line 14245).
  fn composed_path(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_array::TsArray<crate::rust::event_target::EventTarget>>,
    crate::error::build_error::BuildError,
  >;
  /// `self.preventDefault()` (lib.dom.d.ts line 14258).
  fn prevent_default(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_void::TsVoid>,
    crate::error::build_error::BuildError,
  >;
  /// `self.stopImmediatePropagation()` (lib.dom.d.ts line 14264).
  fn stop_immediate_propagation(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_void::TsVoid>,
    crate::error::build_error::BuildError,
  >;
  /// `self.stopPropagation()` (lib.dom.d.ts line 14270).
  fn stop_propagation(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_void::TsVoid>,
    crate::error::build_error::BuildError,
  >;
}

impl<'s, I: crate::rust::extends::Extends<crate::rust::event::Event>> EventMembers<'s>
  for crate::rust::ex::Ex<'s, I>
{
  fn bubbles(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_boolean::TsBoolean>,
    crate::error::build_error::BuildError,
  > {
    self.read_member("bubbles")
  }
  fn cancelable(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_boolean::TsBoolean>,
    crate::error::build_error::BuildError,
  > {
    self.read_member("cancelable")
  }
  fn composed(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_boolean::TsBoolean>,
    crate::error::build_error::BuildError,
  > {
    self.read_member("composed")
  }
  fn current_target(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<
      's,
      crate::rust::nullable::Nullable<crate::rust::event_target::EventTarget>,
    >,
    crate::error::build_error::BuildError,
  > {
    self.read_member("currentTarget")
  }
  fn default_prevented(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_boolean::TsBoolean>,
    crate::error::build_error::BuildError,
  > {
    self.read_member("defaultPrevented")
  }
  fn event_phase(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_number::TsNumber>,
    crate::error::build_error::BuildError,
  > {
    self.read_member("eventPhase")
  }
  fn is_trusted(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_boolean::TsBoolean>,
    crate::error::build_error::BuildError,
  > {
    self.read_member("isTrusted")
  }
  fn target(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<
      's,
      crate::rust::nullable::Nullable<crate::rust::event_target::EventTarget>,
    >,
    crate::error::build_error::BuildError,
  > {
    self.read_member("target")
  }
  fn time_stamp(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_number::TsNumber>,
    crate::error::build_error::BuildError,
  > {
    self.read_member("timeStamp")
  }
  fn type_(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_string::TsString>,
    crate::error::build_error::BuildError,
  > {
    self.read_member("type")
  }
  fn composed_path(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_array::TsArray<crate::rust::event_target::EventTarget>>,
    crate::error::build_error::BuildError,
  > {
    self.call_method("composedPath", std::vec::Vec::new(), &[])
  }
  fn prevent_default(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_void::TsVoid>,
    crate::error::build_error::BuildError,
  > {
    self.call_method("preventDefault", std::vec::Vec::new(), &[])
  }
  fn stop_immediate_propagation(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_void::TsVoid>,
    crate::error::build_error::BuildError,
  > {
    self.call_method("stopImmediatePropagation", std::vec::Vec::new(), &[])
  }
  fn stop_propagation(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_void::TsVoid>,
    crate::error::build_error::BuildError,
  > {
    self.call_method("stopPropagation", std::vec::Vec::new(), &[])
  }
}

impl crate::rust::event::Event {
  /// `readonly NONE: 0` (lib.dom.d.ts line 14271).
  pub const NONE: crate::rust::dom_constant::DomConstant<Self> =
    crate::rust::dom_constant::DomConstant::new("NONE");
  /// `readonly CAPTURING_PHASE: 1` (lib.dom.d.ts line 14272).
  pub const CAPTURING_PHASE: crate::rust::dom_constant::DomConstant<Self> =
    crate::rust::dom_constant::DomConstant::new("CAPTURING_PHASE");
  /// `readonly AT_TARGET: 2` (lib.dom.d.ts line 14273).
  pub const AT_TARGET: crate::rust::dom_constant::DomConstant<Self> =
    crate::rust::dom_constant::DomConstant::new("AT_TARGET");
  /// `readonly BUBBLING_PHASE: 3` (lib.dom.d.ts line 14274).
  pub const BUBBLING_PHASE: crate::rust::dom_constant::DomConstant<Self> =
    crate::rust::dom_constant::DomConstant::new("BUBBLING_PHASE");
}
