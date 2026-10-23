//! `Document`: the DOM's document, the one ambient global the first typed scripts use.
//!
//! The script's root scope declares `document` (`Block::document`), so it is an ordinary handle with
//! an id, not a free name. `ts_type` is `None` (no `DomInterface::Document` yet): a parameter of
//! this type is refused as `Unannotatable`.
//!
//! Revision History
//! - 2026-10-22T14:50:00Z @AI(PRD-875-EXT TW-3): NEW. `querySelector`, `pictureInPictureElement`,
//!   `exitPictureInPicture`.
//! - 2026-10-23T00:40:00Z @AI(PRD-875-EXT TW-4): `fullscreenElement`, `activeElement` and
//!   `exitFullscreen`, for the `ended` listener.

/// The DOM's `Document`.
#[derive(Debug)]
pub enum Document {}

impl crate::domain::typed::seal::Seal for Document {}

impl crate::domain::typed::ty::Ty for Document {
  fn ts_type() -> std::option::Option<crate::domain::ts_module::types::TsType> {
    std::option::Option::None
  }
}

impl crate::domain::typed::non_null::NonNull for Document {}

impl crate::domain::typed::extends::Extends<crate::domain::typed::event_target::EventTarget>
  for Document
{
}

impl<'s> crate::domain::typed::ex::Ex<'s, Document> {
  /// `self.querySelector(selector)`: the plain string form, `Element | null`.
  pub fn query_selector(
    &self,
    selector: &crate::domain::typed::ex::Ex<'s, crate::domain::typed::ts_string::TsString>,
  ) -> std::result::Result<
    crate::domain::typed::ex::Ex<
      's,
      crate::domain::typed::nullable::Nullable<crate::domain::typed::element::Element>,
    >,
    crate::error::build_error::BuildError,
  > {
    self.call_method(
      "querySelector",
      std::vec![selector.expr().clone()],
      selector.refs(),
    )
  }

  /// `self.pictureInPictureElement`.
  pub fn picture_in_picture_element(
    &self,
  ) -> std::result::Result<
    crate::domain::typed::ex::Ex<
      's,
      crate::domain::typed::nullable::Nullable<crate::domain::typed::element::Element>,
    >,
    crate::error::build_error::BuildError,
  > {
    self.read_member("pictureInPictureElement")
  }

  /// `self.exitPictureInPicture()`.
  pub fn exit_picture_in_picture(
    &self,
  ) -> std::result::Result<
    crate::domain::typed::ex::Ex<
      's,
      crate::domain::typed::promise::Promise<crate::domain::typed::ts_void::TsVoid>,
    >,
    crate::error::build_error::BuildError,
  > {
    self.call_method("exitPictureInPicture", std::vec::Vec::new(), &[])
  }

  /// `self.fullscreenElement`.
  pub fn fullscreen_element(
    &self,
  ) -> std::result::Result<
    crate::domain::typed::ex::Ex<
      's,
      crate::domain::typed::nullable::Nullable<crate::domain::typed::element::Element>,
    >,
    crate::error::build_error::BuildError,
  > {
    self.read_member("fullscreenElement")
  }

  /// `self.activeElement`.
  pub fn active_element(
    &self,
  ) -> std::result::Result<
    crate::domain::typed::ex::Ex<
      's,
      crate::domain::typed::nullable::Nullable<crate::domain::typed::element::Element>,
    >,
    crate::error::build_error::BuildError,
  > {
    self.read_member("activeElement")
  }

  /// `self.exitFullscreen()`.
  pub fn exit_fullscreen(
    &self,
  ) -> std::result::Result<
    crate::domain::typed::ex::Ex<
      's,
      crate::domain::typed::promise::Promise<crate::domain::typed::ts_void::TsVoid>,
    >,
    crate::error::build_error::BuildError,
  > {
    self.call_method("exitFullscreen", std::vec::Vec::new(), &[])
  }
}
