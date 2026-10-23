//! `HtmlVideoElement`: the DOM's `HTMLVideoElement`, a subtype of `Element`, and its members.
//!
//! `muted` and `currentTime` are writable; `pause` and `play` are calls. `play` resolves to
//! `Promise<void>`. A writable property has a `set_` method taking the block it is written in;
//! a read-only property would have none, so writing it has no constructor.
//!
//! Revision History
//! - 2026-10-22T14:50:00Z @AI(PRD-875-EXT TW-3): NEW. `pause`, `play`, `set_muted`,
//!   `set_current_time`.
//! - 2026-10-23T00:40:00Z @AI(PRD-875-EXT TW-4): `Extends<HtmlElement>`, so a video has `focus` and
//!   every `Element` member through the generic member impls.

/// The DOM's `HTMLVideoElement`.
#[derive(Debug)]
pub enum HtmlVideoElement {}

impl crate::domain::typed::seal::Seal for HtmlVideoElement {}

impl crate::domain::typed::ty::Ty for HtmlVideoElement {
  fn ts_type() -> std::option::Option<crate::domain::ts_module::types::TsType> {
    std::option::Option::Some(crate::domain::ts_module::types::TsType::Dom(
      crate::domain::ts_module::dom_interface::DomInterface::HtmlVideoElement,
    ))
  }
}

impl crate::domain::typed::non_null::NonNull for HtmlVideoElement {}

impl crate::domain::typed::extends::Extends<crate::domain::typed::element::Element>
  for HtmlVideoElement
{
}

impl crate::domain::typed::extends::Extends<crate::domain::typed::event_target::EventTarget>
  for HtmlVideoElement
{
}

impl crate::domain::typed::extends::Extends<crate::domain::typed::html_element::HtmlElement>
  for HtmlVideoElement
{
}

impl crate::domain::typed::instance_class::InstanceClass for HtmlVideoElement {
  fn class_read() -> crate::domain::ts_module::expr::Expr {
    crate::domain::ts_module::expr::Expr::dom_class(
      crate::domain::ts_module::dom_interface::DomInterface::HtmlVideoElement,
    )
  }
}

impl<'s> crate::domain::typed::ex::Ex<'s, HtmlVideoElement> {
  /// `self.pause()`.
  pub fn pause(
    &self,
  ) -> std::result::Result<
    crate::domain::typed::ex::Ex<'s, crate::domain::typed::ts_void::TsVoid>,
    crate::error::build_error::BuildError,
  > {
    self.call_method("pause", std::vec::Vec::new(), &[])
  }

  /// `self.play()`.
  pub fn play(
    &self,
  ) -> std::result::Result<
    crate::domain::typed::ex::Ex<
      's,
      crate::domain::typed::promise::Promise<crate::domain::typed::ts_void::TsVoid>,
    >,
    crate::error::build_error::BuildError,
  > {
    self.call_method("play", std::vec::Vec::new(), &[])
  }

  /// `self.muted = value;`.
  pub fn set_muted<R: crate::domain::typed::ty::Ty>(
    &self,
    block: &mut crate::domain::typed::block::Block<'s, '_, R>,
    value: &crate::domain::typed::ex::Ex<'s, crate::domain::typed::ts_boolean::TsBoolean>,
  ) -> std::result::Result<(), crate::error::build_error::BuildError> {
    block.assign_member(self, "muted", value)
  }

  /// `self.currentTime = value;`.
  pub fn set_current_time<R: crate::domain::typed::ty::Ty>(
    &self,
    block: &mut crate::domain::typed::block::Block<'s, '_, R>,
    value: &crate::domain::typed::ex::Ex<'s, crate::domain::typed::ts_number::TsNumber>,
  ) -> std::result::Result<(), crate::error::build_error::BuildError> {
    block.assign_member(self, "currentTime", value)
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn video_spells_the_dom_video_element() {
    // Test: the marker's spelling names the model's `HtmlVideoElement`.
    // Justification: the narrowing guard's class read and annotation come from the one table.
    std::assert_eq!(
      <super::HtmlVideoElement as crate::domain::typed::ty::Ty>::ts_type(),
      std::option::Option::Some(crate::domain::ts_module::types::TsType::Dom(
        crate::domain::ts_module::dom_interface::DomInterface::HtmlVideoElement
      ))
    );
  }
}
