//! `HtmlVideoElement`: the DOM's `HTMLVideoElement`, a subtype of `Element`, and its members.
//!
//! `muted` and `currentTime` are writable; `pause` and `play` are calls. `play` resolves to
//! `Promise<void>`. A writable property has a `set_` method taking the block it is written in;
//! a read-only property would have none, so writing it has no constructor.
//!
//! Revision History
//! - 2026-10-22T14:50:00Z @AI(typewright-v1 TW-3): NEW. `pause`, `play`, `set_muted`,
//!   `set_current_time`.
//! - 2026-10-23T00:40:00Z @AI(typewright-v1 TW-4): `Extends<HtmlElement>`, so a video has `focus` and
//!   every `Element` member through the generic member impls.
//! - 2026-11-19T14:55:20Z @AI(typewright-v1, the typed layer's move, on the owner's rulings "Move and re-pin" and "Move now, first"): `src/domain/typed` is `src/rust`, and every `domain::typed` path is `rust` (path only; no behaviour change).
//! - 2026-11-20T06:29:23Z @AI(typewright-v1 TW-10 E3, the typed environment typestate): the two setters take a block at any place (a video element already came through the DOM).
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-22T16:46:54Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Make it total (Recommended)"): `spelling` in place of `ts_type`, and `InstanceClass::interface` in place of `class_read`.
//! - 2026-12-23T16:27:40Z @AI(typewright-v1 0.2.0 Phase C C+D, on the owner's ruling "B: Ambient+Reach (Recommended)"): `Ambient`, appended last: its reach is `DomOnly`, since lib.webworker.d.ts does not declare it, so a foreign global of it can be declared only for a place with the DOM.

/// The DOM's `HTMLVideoElement`.
#[derive(Debug)]
pub enum HtmlVideoElement {}

impl crate::rust::seal::Seal for HtmlVideoElement {}

impl crate::rust::ty::Ty for HtmlVideoElement {
  fn spelling()
  -> std::result::Result<crate::rust::spelling::Spelling, crate::error::build_error::BuildError> {
    std::result::Result::Ok(crate::rust::spelling::Spelling::plain(
      crate::domain::ts_module::types::TsType::Dom(
        crate::domain::ts_module::dom_interface::DomInterface::HtmlVideoElement,
      ),
    ))
  }
}

impl crate::rust::non_null::NonNull for HtmlVideoElement {}

impl crate::rust::extends::Extends<crate::rust::element::Element> for HtmlVideoElement {}

impl crate::rust::extends::Extends<crate::rust::event_target::EventTarget> for HtmlVideoElement {}

impl crate::rust::extends::Extends<crate::rust::html_element::HtmlElement> for HtmlVideoElement {}

impl crate::rust::instance_class::InstanceClass for HtmlVideoElement {
  fn interface() -> crate::domain::ts_module::dom_interface::DomInterface {
    crate::domain::ts_module::dom_interface::DomInterface::HtmlVideoElement
  }
}

impl<'s> crate::rust::ex::Ex<'s, HtmlVideoElement> {
  /// `self.pause()`.
  pub fn pause(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_void::TsVoid>,
    crate::error::build_error::BuildError,
  > {
    self.call_method("pause", std::vec::Vec::new(), &[])
  }

  /// `self.play()`.
  pub fn play(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::promise::Promise<crate::rust::ts_void::TsVoid>>,
    crate::error::build_error::BuildError,
  > {
    self.call_method("play", std::vec::Vec::new(), &[])
  }

  /// `self.muted = value;`.
  pub fn set_muted<R: crate::rust::ty::Ty, At: crate::rust::place::Place>(
    &self,
    block: &mut crate::rust::block::Block<'s, '_, R, At>,
    value: &crate::rust::ex::Ex<'s, crate::rust::ts_boolean::TsBoolean>,
  ) -> std::result::Result<(), crate::error::build_error::BuildError> {
    block.assign_member(self, "muted", value)
  }

  /// `self.currentTime = value;`.
  pub fn set_current_time<R: crate::rust::ty::Ty, At: crate::rust::place::Place>(
    &self,
    block: &mut crate::rust::block::Block<'s, '_, R, At>,
    value: &crate::rust::ex::Ex<'s, crate::rust::ts_number::TsNumber>,
  ) -> std::result::Result<(), crate::error::build_error::BuildError> {
    block.assign_member(self, "currentTime", value)
  }
}

#[diagnostic::do_not_recommend]
impl crate::rust::ambient::Ambient for HtmlVideoElement {
  type Reach = crate::rust::dom_only::DomOnly;
}

#[cfg(test)]
mod tests {
  #[test]
  fn video_spells_the_dom_video_element() {
    // Test: the marker's spelling names the model's `HtmlVideoElement`.
    // Justification: the narrowing guard's class read and annotation come from the one table.
    std::assert_eq!(
      <super::HtmlVideoElement as crate::rust::ty::Ty>::ts_type(),
      std::option::Option::Some(crate::domain::ts_module::types::TsType::Dom(
        crate::domain::ts_module::dom_interface::DomInterface::HtmlVideoElement
      ))
    );
  }
}
