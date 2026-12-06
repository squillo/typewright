//! `Document`: the DOM's document, the one ambient global the first typed scripts use.
//!
//! The script's root scope declares `document` (`Block::document`), so it is an ordinary handle with
//! an id, not a free name. `ts_type` is `None` (no `DomInterface::Document` yet): a parameter of
//! this type is refused as `Unannotatable`.
//!
//! Revision History
//! - 2026-10-22T14:50:00Z @AI(typewright-v1 TW-3): NEW. `querySelector`, `pictureInPictureElement`,
//!   `exitPictureInPicture`.
//! - 2026-10-23T00:40:00Z @AI(typewright-v1 TW-4): `fullscreenElement`, `activeElement` and
//!   `exitFullscreen`, for the `ended` listener.
//! - 2026-11-19T14:55:20Z @AI(typewright-v1, the typed layer's move, on the owner's rulings "Move and re-pin" and "Move now, first"): `src/domain/typed` is `src/rust`, and every `domain::typed` path is `rust` (path only; no behaviour change).
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The DOM's `Document`.
#[derive(Debug)]
pub enum Document {}

impl crate::rust::seal::Seal for Document {}

impl crate::rust::ty::Ty for Document {
  fn ts_type() -> std::option::Option<crate::domain::ts_module::types::TsType> {
    std::option::Option::None
  }
}

impl crate::rust::non_null::NonNull for Document {}

impl crate::rust::extends::Extends<crate::rust::event_target::EventTarget> for Document {}

impl<'s> crate::rust::ex::Ex<'s, Document> {
  /// `self.querySelector(selector)`: the plain string form, `Element | null`.
  pub fn query_selector(
    &self,
    selector: &crate::rust::ex::Ex<'s, crate::rust::ts_string::TsString>,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::nullable::Nullable<crate::rust::element::Element>>,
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
    crate::rust::ex::Ex<'s, crate::rust::nullable::Nullable<crate::rust::element::Element>>,
    crate::error::build_error::BuildError,
  > {
    self.read_member("pictureInPictureElement")
  }

  /// `self.exitPictureInPicture()`.
  pub fn exit_picture_in_picture(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::promise::Promise<crate::rust::ts_void::TsVoid>>,
    crate::error::build_error::BuildError,
  > {
    self.call_method("exitPictureInPicture", std::vec::Vec::new(), &[])
  }

  /// `self.fullscreenElement`.
  pub fn fullscreen_element(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::nullable::Nullable<crate::rust::element::Element>>,
    crate::error::build_error::BuildError,
  > {
    self.read_member("fullscreenElement")
  }

  /// `self.activeElement`.
  pub fn active_element(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::nullable::Nullable<crate::rust::element::Element>>,
    crate::error::build_error::BuildError,
  > {
    self.read_member("activeElement")
  }

  /// `self.exitFullscreen()`.
  pub fn exit_fullscreen(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::promise::Promise<crate::rust::ts_void::TsVoid>>,
    crate::error::build_error::BuildError,
  > {
    self.call_method("exitFullscreen", std::vec::Vec::new(), &[])
  }
}
