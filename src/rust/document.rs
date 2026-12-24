//! `Document`: the DOM's document, the one ambient global the first typed scripts use.
//!
//! The script's root scope declares `document` (`Block::document`), so it is an ordinary handle with
//! an id, not a free name. It is spelled `Document`, the generated lib class `DomInterface::Lib(LibClass::Document)`
//! (the owner's ruling "Spell all (Recommended)"), so a parameter or a constant of it is annotated.
//!
//! Revision History
//! - 2026-10-22T14:50:00Z @AI(typewright-v1 TW-3): NEW. `querySelector`, `pictureInPictureElement`,
//!   `exitPictureInPicture`.
//! - 2026-10-23T00:40:00Z @AI(typewright-v1 TW-4): `fullscreenElement`, `activeElement` and
//!   `exitFullscreen`, for the `ended` listener.
//! - 2026-11-19T14:55:20Z @AI(typewright-v1, the typed layer's move, on the owner's rulings "Move and re-pin" and "Move now, first"): `src/domain/typed` is `src/rust`, and every `domain::typed` path is `rust` (path only; no behaviour change).
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-22T05:24:24Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Spell all (Recommended)"): spelled `Document` through the generated lib class `LibClass::Document`, so `Unannotatable` is gone for it; the doc says so; a test, appended last.
//! - 2026-12-22T16:46:54Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Make it total (Recommended)"): `spelling` in place of `ts_type`.
//! - 2026-12-23T16:27:40Z @AI(typewright-v1 0.2.0 Phase C C+D, on the owner's ruling "B: Ambient+Reach (Recommended)"): `Ambient`, appended last: its reach is `DomOnly`, since lib.webworker.d.ts does not declare it, so a foreign global of it can be declared only for a place with the DOM.

/// The DOM's `Document`.
#[derive(Debug)]
pub enum Document {}

impl crate::rust::seal::Seal for Document {}

impl crate::rust::ty::Ty for Document {
  fn spelling()
  -> std::result::Result<crate::rust::spelling::Spelling, crate::error::build_error::BuildError> {
    std::result::Result::Ok(crate::rust::spelling::Spelling::plain(
      crate::domain::ts_module::types::TsType::Dom(
        crate::domain::ts_module::dom_interface::DomInterface::Lib(
          crate::domain::ts_module::lib_class::LibClass::Document,
        ),
      ),
    ))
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

#[diagnostic::do_not_recommend]
impl crate::rust::ambient::Ambient for Document {
  type Reach = crate::rust::dom_only::DomOnly;
}

#[cfg(test)]
mod tests {
  #[test]
  fn the_marker_is_spelled_by_its_lib_class() {
    // Test: the marker is spelled `DomInterface::Lib(LibClass::Document)`, which prints `Document`.
    // Justification: the model already holds lib.dom's `Document` as a class name, so the marker is annotated by the
    // one table its class read prints from; any other spelling would name another type.
    std::assert_eq!(
      <super::Document as crate::rust::ty::Ty>::ts_type(),
      std::option::Option::Some(crate::domain::ts_module::types::TsType::Dom(
        crate::domain::ts_module::dom_interface::DomInterface::Lib(
          crate::domain::ts_module::lib_class::LibClass::Document,
        ),
      ))
    );
    std::assert_eq!(
      crate::domain::ts_module::dom_interface::DomInterface::Lib(
        crate::domain::ts_module::lib_class::LibClass::Document,
      )
      .text(),
      "Document"
    );
  }
}
