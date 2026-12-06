//! The generated members of the DOM's `HTMLVideoElement` (lib.dom.d.ts line 21717), for the hand marker `crate::rust::html_video_element::HtmlVideoElement`.
//!
//! The marker and its hand members stay hand-written; this file adds the members dom-gen generates, which every
//! subtype reaches through `Extends`. Do not edit: change dom-gen or `dom-gen/exclusions.toml`, then run
//! `cargo run --locked` in `dom-gen/`.
//!
//! Revision History
//! - 2026-11-21T14:33:06Z @AI(typewright-v1 TW-7 (c)-2, on the owner's rulings "Traits + prelude", "Exclude them too" and "Generated pub use file"): NEW, generated.
//! - 2026-11-22T00:32:26Z @AI(typewright-v1 TW-7 (c)-3, the plan's "`Assignable` and `T <: T|null`" mechanism): its members take `Assignable` arguments, generated.
//! - 2026-11-22T01:55:38Z @AI(typewright-v1 TW-7 (c)-4, the hand markers' generated ancestors): the `Extends` impls to its lib ancestors with generated markers, generated.
//! - 2026-11-22T22:19:00Z @AI(typewright-v1 TW-7 (c) FnN, on the owner's rulings "Exact type only", "Fn1 through Fn5 now", "Void returns only" and "Map structurally"): its members take or return functions (`Fn0` to `Fn5`), generated.
//! - 2026-11-23T00:44:05Z @AI(typewright-v1 TW-7 (c) dictionaries, on the owner's rulings "Plan's builder", "Read trait", "Extends edges" and "Skip unmapped"): it names dictionary markers (members that take or return one, or their modules), generated.
//! - 2026-11-25T16:58:35Z @AI(typewright-v1 TW-7 (c) Promise spelling and `then`): its members take or give promises (`Promise<T>`), generated.
//! - 2026-11-25T20:09:15Z @AI(typewright-v1 TW-7 (c) EventIn/listen, on the owner's rulings "Two new traits", "Block::listen + ListenTarget", "capture: bool now", "Checked ledger" and "Skip them"): its `ListenTarget` impl, naming the event map its `addEventListener` is keyed by, generated.
//! - 2026-12-03T20:38:38Z @AI(typewright-v1 tour gap G3, on the owner's ruling "Typed content model (Recommended)"): its `ContentModel` impl, naming the content model of its tags, generated.

#[cfg(feature = "dom-html")]
impl crate::rust::extends::Extends<crate::rust::dom::html::html_media_element::HtmlMediaElement>
  for crate::rust::html_video_element::HtmlVideoElement
{
}

impl
  crate::rust::extends::Extends<
    crate::rust::dom::core::element_css_inline_style::ElementCssInlineStyle,
  > for crate::rust::html_video_element::HtmlVideoElement
{
}

#[cfg(feature = "dom-html")]
impl
  crate::rust::extends::Extends<
    crate::rust::dom::html::element_content_editable::ElementContentEditable,
  > for crate::rust::html_video_element::HtmlVideoElement
{
}

impl
  crate::rust::extends::Extends<crate::rust::dom::core::global_event_handlers::GlobalEventHandlers>
  for crate::rust::html_video_element::HtmlVideoElement
{
}

impl crate::rust::extends::Extends<crate::rust::dom::core::html_or_svg_element::HtmlOrSvgElement>
  for crate::rust::html_video_element::HtmlVideoElement
{
}

impl crate::rust::extends::Extends<crate::rust::dom::core::node::Node>
  for crate::rust::html_video_element::HtmlVideoElement
{
}

impl crate::rust::extends::Extends<crate::rust::dom::core::aria_mixin::AriaMixin>
  for crate::rust::html_video_element::HtmlVideoElement
{
}

impl crate::rust::extends::Extends<crate::rust::dom::core::animatable::Animatable>
  for crate::rust::html_video_element::HtmlVideoElement
{
}

impl crate::rust::extends::Extends<crate::rust::dom::core::child_node::ChildNode>
  for crate::rust::html_video_element::HtmlVideoElement
{
}

impl
  crate::rust::extends::Extends<
    crate::rust::dom::core::non_document_type_child_node::NonDocumentTypeChildNode,
  > for crate::rust::html_video_element::HtmlVideoElement
{
}

impl crate::rust::extends::Extends<crate::rust::dom::core::parent_node::ParentNode>
  for crate::rust::html_video_element::HtmlVideoElement
{
}

impl crate::rust::extends::Extends<crate::rust::dom::core::slottable::Slottable>
  for crate::rust::html_video_element::HtmlVideoElement
{
}

/// The generated members of `HTMLVideoElement`, for every value whose type extends it. Call one by its full path
/// (`HtmlVideoElementMembers::member(&value)`), or bring the trait into scope with the prelude.
pub trait HtmlVideoElementMembers<'s>: crate::rust::member_seal::MemberSeal {
  /// `self.disablePictureInPicture` (lib.dom.d.ts line 21723).
  fn disable_picture_in_picture(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_boolean::TsBoolean>,
    crate::error::build_error::BuildError,
  >;
  /// `self.disablePictureInPicture = value;` (lib.dom.d.ts line 21723).
  fn set_disable_picture_in_picture<
    R: crate::rust::ty::Ty,
    At: crate::rust::place::Place,
    V: crate::rust::assignable::Assignable<crate::rust::ts_boolean::TsBoolean>,
  >(
    &self,
    block: &mut crate::rust::block::Block<'s, '_, R, At>,
    value: &crate::rust::ex::Ex<'s, V>,
  ) -> std::result::Result<(), crate::error::build_error::BuildError>;
  /// `self.height` (lib.dom.d.ts line 21729).
  fn height(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_number::TsNumber>,
    crate::error::build_error::BuildError,
  >;
  /// `self.height = value;` (lib.dom.d.ts line 21729).
  fn set_height<
    R: crate::rust::ty::Ty,
    At: crate::rust::place::Place,
    V: crate::rust::assignable::Assignable<crate::rust::ts_number::TsNumber>,
  >(
    &self,
    block: &mut crate::rust::block::Block<'s, '_, R, At>,
    value: &crate::rust::ex::Ex<'s, V>,
  ) -> std::result::Result<(), crate::error::build_error::BuildError>;
  /// `self.onenterpictureinpicture` (lib.dom.d.ts line 21731).
  #[cfg(feature = "dom-window")]
  fn onenterpictureinpicture(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<
      's,
      crate::rust::nullable::Nullable<
        crate::rust::fn1::Fn1<
          crate::rust::dom::window::picture_in_picture_event::PictureInPictureEvent,
          crate::rust::ts_void::TsVoid,
        >,
      >,
    >,
    crate::error::build_error::BuildError,
  >;
  /// `self.onenterpictureinpicture = value;` (lib.dom.d.ts line 21731).
  #[cfg(feature = "dom-window")]
  fn set_onenterpictureinpicture<
    R: crate::rust::ty::Ty,
    At: crate::rust::place::Place,
    V: crate::rust::assignable::Assignable<
        crate::rust::nullable::Nullable<
          crate::rust::fn1::Fn1<
            crate::rust::dom::window::picture_in_picture_event::PictureInPictureEvent,
            crate::rust::ts_void::TsVoid,
          >,
        >,
      >,
  >(
    &self,
    block: &mut crate::rust::block::Block<'s, '_, R, At>,
    value: &crate::rust::ex::Ex<'s, V>,
  ) -> std::result::Result<(), crate::error::build_error::BuildError>;
  /// `self.onleavepictureinpicture` (lib.dom.d.ts line 21733).
  #[cfg(feature = "dom-window")]
  fn onleavepictureinpicture(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<
      's,
      crate::rust::nullable::Nullable<
        crate::rust::fn1::Fn1<
          crate::rust::dom::window::picture_in_picture_event::PictureInPictureEvent,
          crate::rust::ts_void::TsVoid,
        >,
      >,
    >,
    crate::error::build_error::BuildError,
  >;
  /// `self.onleavepictureinpicture = value;` (lib.dom.d.ts line 21733).
  #[cfg(feature = "dom-window")]
  fn set_onleavepictureinpicture<
    R: crate::rust::ty::Ty,
    At: crate::rust::place::Place,
    V: crate::rust::assignable::Assignable<
        crate::rust::nullable::Nullable<
          crate::rust::fn1::Fn1<
            crate::rust::dom::window::picture_in_picture_event::PictureInPictureEvent,
            crate::rust::ts_void::TsVoid,
          >,
        >,
      >,
  >(
    &self,
    block: &mut crate::rust::block::Block<'s, '_, R, At>,
    value: &crate::rust::ex::Ex<'s, V>,
  ) -> std::result::Result<(), crate::error::build_error::BuildError>;
  /// `self.playsInline` (lib.dom.d.ts line 21734).
  fn plays_inline(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_boolean::TsBoolean>,
    crate::error::build_error::BuildError,
  >;
  /// `self.playsInline = value;` (lib.dom.d.ts line 21734).
  fn set_plays_inline<
    R: crate::rust::ty::Ty,
    At: crate::rust::place::Place,
    V: crate::rust::assignable::Assignable<crate::rust::ts_boolean::TsBoolean>,
  >(
    &self,
    block: &mut crate::rust::block::Block<'s, '_, R, At>,
    value: &crate::rust::ex::Ex<'s, V>,
  ) -> std::result::Result<(), crate::error::build_error::BuildError>;
  /// `self.poster` (lib.dom.d.ts line 21740).
  fn poster(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_string::TsString>,
    crate::error::build_error::BuildError,
  >;
  /// `self.poster = value;` (lib.dom.d.ts line 21740).
  fn set_poster<
    R: crate::rust::ty::Ty,
    At: crate::rust::place::Place,
    V: crate::rust::assignable::Assignable<crate::rust::ts_string::TsString>,
  >(
    &self,
    block: &mut crate::rust::block::Block<'s, '_, R, At>,
    value: &crate::rust::ex::Ex<'s, V>,
  ) -> std::result::Result<(), crate::error::build_error::BuildError>;
  /// `self.videoHeight` (lib.dom.d.ts line 21746).
  fn video_height(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_number::TsNumber>,
    crate::error::build_error::BuildError,
  >;
  /// `self.videoWidth` (lib.dom.d.ts line 21752).
  fn video_width(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_number::TsNumber>,
    crate::error::build_error::BuildError,
  >;
  /// `self.width` (lib.dom.d.ts line 21758).
  fn width(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_number::TsNumber>,
    crate::error::build_error::BuildError,
  >;
  /// `self.width = value;` (lib.dom.d.ts line 21758).
  fn set_width<
    R: crate::rust::ty::Ty,
    At: crate::rust::place::Place,
    V: crate::rust::assignable::Assignable<crate::rust::ts_number::TsNumber>,
  >(
    &self,
    block: &mut crate::rust::block::Block<'s, '_, R, At>,
    value: &crate::rust::ex::Ex<'s, V>,
  ) -> std::result::Result<(), crate::error::build_error::BuildError>;
  /// `self.cancelVideoFrameCallback(handle)` (lib.dom.d.ts line 21764).
  fn cancel_video_frame_callback<
    A0: crate::rust::assignable::Assignable<crate::rust::ts_number::TsNumber>,
  >(
    &self,
    handle: &crate::rust::ex::Ex<'s, A0>,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_void::TsVoid>,
    crate::error::build_error::BuildError,
  >;
  /// `self.getVideoPlaybackQuality()` (lib.dom.d.ts line 21770).
  #[cfg(feature = "dom-webcodecs")]
  fn get_video_playback_quality(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<
      's,
      crate::rust::dom::webcodecs::video_playback_quality::VideoPlaybackQuality,
    >,
    crate::error::build_error::BuildError,
  >;
  /// `self.requestPictureInPicture()` (lib.dom.d.ts line 21776).
  #[cfg(feature = "dom-window")]
  fn request_picture_in_picture(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<
      's,
      crate::rust::promise::Promise<
        crate::rust::dom::window::picture_in_picture_window::PictureInPictureWindow,
      >,
    >,
    crate::error::build_error::BuildError,
  >;
  /// `self.requestVideoFrameCallback(callback)` (lib.dom.d.ts line 21782).
  fn request_video_frame_callback<
    A0: crate::rust::assignable::Assignable<
        crate::rust::fn2::Fn2<
          crate::rust::ts_number::TsNumber,
          crate::rust::dom::core::video_frame_callback_metadata::VideoFrameCallbackMetadata,
          crate::rust::ts_void::TsVoid,
        >,
      >,
  >(
    &self,
    callback: &crate::rust::ex::Ex<'s, A0>,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_number::TsNumber>,
    crate::error::build_error::BuildError,
  >;
}

impl<'s, I: crate::rust::extends::Extends<crate::rust::html_video_element::HtmlVideoElement>>
  HtmlVideoElementMembers<'s> for crate::rust::ex::Ex<'s, I>
{
  fn disable_picture_in_picture(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_boolean::TsBoolean>,
    crate::error::build_error::BuildError,
  > {
    self.read_member("disablePictureInPicture")
  }
  fn set_disable_picture_in_picture<
    R: crate::rust::ty::Ty,
    At: crate::rust::place::Place,
    V: crate::rust::assignable::Assignable<crate::rust::ts_boolean::TsBoolean>,
  >(
    &self,
    block: &mut crate::rust::block::Block<'s, '_, R, At>,
    value: &crate::rust::ex::Ex<'s, V>,
  ) -> std::result::Result<(), crate::error::build_error::BuildError> {
    block.assign_member(self, "disablePictureInPicture", value)
  }
  fn height(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_number::TsNumber>,
    crate::error::build_error::BuildError,
  > {
    self.read_member("height")
  }
  fn set_height<
    R: crate::rust::ty::Ty,
    At: crate::rust::place::Place,
    V: crate::rust::assignable::Assignable<crate::rust::ts_number::TsNumber>,
  >(
    &self,
    block: &mut crate::rust::block::Block<'s, '_, R, At>,
    value: &crate::rust::ex::Ex<'s, V>,
  ) -> std::result::Result<(), crate::error::build_error::BuildError> {
    block.assign_member(self, "height", value)
  }
  #[cfg(feature = "dom-window")]
  fn onenterpictureinpicture(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<
      's,
      crate::rust::nullable::Nullable<
        crate::rust::fn1::Fn1<
          crate::rust::dom::window::picture_in_picture_event::PictureInPictureEvent,
          crate::rust::ts_void::TsVoid,
        >,
      >,
    >,
    crate::error::build_error::BuildError,
  > {
    self.read_member("onenterpictureinpicture")
  }
  #[cfg(feature = "dom-window")]
  fn set_onenterpictureinpicture<
    R: crate::rust::ty::Ty,
    At: crate::rust::place::Place,
    V: crate::rust::assignable::Assignable<
        crate::rust::nullable::Nullable<
          crate::rust::fn1::Fn1<
            crate::rust::dom::window::picture_in_picture_event::PictureInPictureEvent,
            crate::rust::ts_void::TsVoid,
          >,
        >,
      >,
  >(
    &self,
    block: &mut crate::rust::block::Block<'s, '_, R, At>,
    value: &crate::rust::ex::Ex<'s, V>,
  ) -> std::result::Result<(), crate::error::build_error::BuildError> {
    block.assign_member(self, "onenterpictureinpicture", value)
  }
  #[cfg(feature = "dom-window")]
  fn onleavepictureinpicture(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<
      's,
      crate::rust::nullable::Nullable<
        crate::rust::fn1::Fn1<
          crate::rust::dom::window::picture_in_picture_event::PictureInPictureEvent,
          crate::rust::ts_void::TsVoid,
        >,
      >,
    >,
    crate::error::build_error::BuildError,
  > {
    self.read_member("onleavepictureinpicture")
  }
  #[cfg(feature = "dom-window")]
  fn set_onleavepictureinpicture<
    R: crate::rust::ty::Ty,
    At: crate::rust::place::Place,
    V: crate::rust::assignable::Assignable<
        crate::rust::nullable::Nullable<
          crate::rust::fn1::Fn1<
            crate::rust::dom::window::picture_in_picture_event::PictureInPictureEvent,
            crate::rust::ts_void::TsVoid,
          >,
        >,
      >,
  >(
    &self,
    block: &mut crate::rust::block::Block<'s, '_, R, At>,
    value: &crate::rust::ex::Ex<'s, V>,
  ) -> std::result::Result<(), crate::error::build_error::BuildError> {
    block.assign_member(self, "onleavepictureinpicture", value)
  }
  fn plays_inline(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_boolean::TsBoolean>,
    crate::error::build_error::BuildError,
  > {
    self.read_member("playsInline")
  }
  fn set_plays_inline<
    R: crate::rust::ty::Ty,
    At: crate::rust::place::Place,
    V: crate::rust::assignable::Assignable<crate::rust::ts_boolean::TsBoolean>,
  >(
    &self,
    block: &mut crate::rust::block::Block<'s, '_, R, At>,
    value: &crate::rust::ex::Ex<'s, V>,
  ) -> std::result::Result<(), crate::error::build_error::BuildError> {
    block.assign_member(self, "playsInline", value)
  }
  fn poster(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_string::TsString>,
    crate::error::build_error::BuildError,
  > {
    self.read_member("poster")
  }
  fn set_poster<
    R: crate::rust::ty::Ty,
    At: crate::rust::place::Place,
    V: crate::rust::assignable::Assignable<crate::rust::ts_string::TsString>,
  >(
    &self,
    block: &mut crate::rust::block::Block<'s, '_, R, At>,
    value: &crate::rust::ex::Ex<'s, V>,
  ) -> std::result::Result<(), crate::error::build_error::BuildError> {
    block.assign_member(self, "poster", value)
  }
  fn video_height(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_number::TsNumber>,
    crate::error::build_error::BuildError,
  > {
    self.read_member("videoHeight")
  }
  fn video_width(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_number::TsNumber>,
    crate::error::build_error::BuildError,
  > {
    self.read_member("videoWidth")
  }
  fn width(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_number::TsNumber>,
    crate::error::build_error::BuildError,
  > {
    self.read_member("width")
  }
  fn set_width<
    R: crate::rust::ty::Ty,
    At: crate::rust::place::Place,
    V: crate::rust::assignable::Assignable<crate::rust::ts_number::TsNumber>,
  >(
    &self,
    block: &mut crate::rust::block::Block<'s, '_, R, At>,
    value: &crate::rust::ex::Ex<'s, V>,
  ) -> std::result::Result<(), crate::error::build_error::BuildError> {
    block.assign_member(self, "width", value)
  }
  fn cancel_video_frame_callback<
    A0: crate::rust::assignable::Assignable<crate::rust::ts_number::TsNumber>,
  >(
    &self,
    handle: &crate::rust::ex::Ex<'s, A0>,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_void::TsVoid>,
    crate::error::build_error::BuildError,
  > {
    self.call_method(
      "cancelVideoFrameCallback",
      std::vec![handle.expr().clone()],
      handle.refs(),
    )
  }
  #[cfg(feature = "dom-webcodecs")]
  fn get_video_playback_quality(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<
      's,
      crate::rust::dom::webcodecs::video_playback_quality::VideoPlaybackQuality,
    >,
    crate::error::build_error::BuildError,
  > {
    self.call_method("getVideoPlaybackQuality", std::vec::Vec::new(), &[])
  }
  #[cfg(feature = "dom-window")]
  fn request_picture_in_picture(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<
      's,
      crate::rust::promise::Promise<
        crate::rust::dom::window::picture_in_picture_window::PictureInPictureWindow,
      >,
    >,
    crate::error::build_error::BuildError,
  > {
    self.call_method("requestPictureInPicture", std::vec::Vec::new(), &[])
  }
  fn request_video_frame_callback<
    A0: crate::rust::assignable::Assignable<
        crate::rust::fn2::Fn2<
          crate::rust::ts_number::TsNumber,
          crate::rust::dom::core::video_frame_callback_metadata::VideoFrameCallbackMetadata,
          crate::rust::ts_void::TsVoid,
        >,
      >,
  >(
    &self,
    callback: &crate::rust::ex::Ex<'s, A0>,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_number::TsNumber>,
    crate::error::build_error::BuildError,
  > {
    self.call_method(
      "requestVideoFrameCallback",
      std::vec![callback.expr().clone()],
      callback.refs(),
    )
  }
}

impl crate::rust::listen_target::ListenTarget
  for crate::rust::html_video_element::HtmlVideoElement
{
  type Map = crate::rust::dom::core::html_video_element_event_map::HtmlVideoElementEventMap;
}

impl crate::rust::content_model::ContentModel
  for crate::rust::html_video_element::HtmlVideoElement
{
  type Model = crate::rust::transparent::Transparent;
}
