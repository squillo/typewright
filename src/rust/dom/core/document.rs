//! The generated members of the DOM's `Document` (lib.dom.d.ts line 12554), for the hand marker `crate::rust::document::Document`.
//!
//! The marker and its hand members stay hand-written; this file adds the members dom-gen generates, which every
//! subtype reaches through `Extends`. Do not edit: change dom-gen or `dom-gen/exclusions.toml`, then run
//! `cargo run --locked` in `dom-gen/`.
//!
//! Revision History
//! - 2026-11-21T14:33:06Z @AI(PRD-875-EXT TW-7 (c)-2, on Scott's rulings "Traits + prelude", "Exclude them too" and "Generated pub use file"): NEW, generated.
//! - 2026-11-22T00:32:26Z @AI(PRD-875-EXT TW-7 (c)-3, the plan's "`Assignable` and `T <: T|null`" mechanism): its members take `Assignable` arguments, generated.
//! - 2026-11-22T01:55:38Z @AI(PRD-875-EXT TW-7 (c)-4, the hand markers' generated ancestors): the `Extends` impls to its lib ancestors with generated markers, generated.
//! - 2026-11-22T22:19:00Z @AI(PRD-875-EXT TW-7 (c) FnN, on Scott's rulings "Exact type only", "Fn1 through Fn5 now", "Void returns only" and "Map structurally"): its members take or return functions (`Fn0` to `Fn5`), generated.
//! - 2026-11-23T14:07:39Z @AI(PRD-875-EXT TW-7 (c) literal enums, on Scott's rulings "Enum is the marker" and "N prefix, Empty"): it names literal types, or dictionaries they made buildable or moved (members that take or give one, or their modules), generated.
//! - 2026-11-25T03:53:57Z @AI(PRD-875-EXT TW-7 (c) optional and rest arguments, on Scott's rulings "Given or None", "Stop at first unmapped" and "Exact rest slice"): its members take optional and rest arguments, generated.
//! - 2026-11-25T16:58:35Z @AI(PRD-875-EXT TW-7 (c) Promise spelling and `then`): its members take or give promises (`Promise<T>`), generated.
//! - 2026-11-25T20:09:15Z @AI(PRD-875-EXT TW-7 (c) EventIn/listen, on Scott's rulings "Two new traits", "Block::listen + ListenTarget", "capture: bool now", "Checked ledger" and "Skip them"): its `ListenTarget` impl, naming the event map its `addEventListener` is keyed by, generated.
//! - 2026-11-25T20:09:15Z @AI(PRD-875-EXT TW-7 (c) TagKey, on Scott's rulings "`TagIn<M>` + first-wins TagKey", "Checked ledger" and "Required-parameter shapes"): its members keyed by a tag (`TagIn` for one map, `TagKey` for a lookup), generated.
//! - 2026-11-29T19:22:28Z @AI(PRD-875-EXT TW-7 collections, on Scott's ruling "One tree, checked"): its generic DOM collections, generated.

impl crate::rust::extends::Extends<crate::rust::dom::core::node::Node>
  for crate::rust::document::Document
{
}

impl
  crate::rust::extends::Extends<
    crate::rust::dom::core::document_or_shadow_root::DocumentOrShadowRoot,
  > for crate::rust::document::Document
{
}

impl crate::rust::extends::Extends<crate::rust::dom::core::font_face_source::FontFaceSource>
  for crate::rust::document::Document
{
}

impl
  crate::rust::extends::Extends<crate::rust::dom::core::global_event_handlers::GlobalEventHandlers>
  for crate::rust::document::Document
{
}

impl
  crate::rust::extends::Extends<
    crate::rust::dom::core::non_element_parent_node::NonElementParentNode,
  > for crate::rust::document::Document
{
}

impl crate::rust::extends::Extends<crate::rust::dom::core::parent_node::ParentNode>
  for crate::rust::document::Document
{
}

impl
  crate::rust::extends::Extends<crate::rust::dom::core::x_path_evaluator_base::XPathEvaluatorBase>
  for crate::rust::document::Document
{
}

/// The generated members of `Document`, for every value whose type extends it. Call one by its full path
/// (`DocumentMembers::member(&value)`), or bring the trait into scope with the prelude.
pub trait DocumentMembers<'s>: crate::rust::member_seal::MemberSeal {
  /// `self.URL` (lib.dom.d.ts line 12560).
  fn url(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_string::TsString>,
    crate::error::build_error::BuildError,
  >;
  /// `self.activeViewTransition` (lib.dom.d.ts line 12566).
  #[cfg(feature = "dom-animation")]
  fn active_view_transition(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<
      's,
      crate::rust::nullable::Nullable<crate::rust::dom::animation::view_transition::ViewTransition>,
    >,
    crate::error::build_error::BuildError,
  >;
  /// `self.body` (lib.dom.d.ts line 12607).
  fn body(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::html_element::HtmlElement>,
    crate::error::build_error::BuildError,
  >;
  /// `self.body = value;` (lib.dom.d.ts line 12607).
  fn set_body<
    R: crate::rust::ty::Ty,
    At: crate::rust::place::Place,
    V: crate::rust::assignable::Assignable<crate::rust::html_element::HtmlElement>,
  >(
    &self,
    block: &mut crate::rust::block::Block<'s, '_, R, At>,
    value: &crate::rust::ex::Ex<'s, V>,
  ) -> std::result::Result<(), crate::error::build_error::BuildError>;
  /// `self.characterSet` (lib.dom.d.ts line 12613).
  fn character_set(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_string::TsString>,
    crate::error::build_error::BuildError,
  >;
  /// `self.compatMode` (lib.dom.d.ts line 12625).
  fn compat_mode(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_string::TsString>,
    crate::error::build_error::BuildError,
  >;
  /// `self.contentType` (lib.dom.d.ts line 12631).
  fn content_type(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_string::TsString>,
    crate::error::build_error::BuildError,
  >;
  /// `self.cookie` (lib.dom.d.ts line 12637).
  fn cookie(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_string::TsString>,
    crate::error::build_error::BuildError,
  >;
  /// `self.cookie = value;` (lib.dom.d.ts line 12637).
  fn set_cookie<
    R: crate::rust::ty::Ty,
    At: crate::rust::place::Place,
    V: crate::rust::assignable::Assignable<crate::rust::ts_string::TsString>,
  >(
    &self,
    block: &mut crate::rust::block::Block<'s, '_, R, At>,
    value: &crate::rust::ex::Ex<'s, V>,
  ) -> std::result::Result<(), crate::error::build_error::BuildError>;
  /// `self.designMode` (lib.dom.d.ts line 12655).
  fn design_mode(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_string::TsString>,
    crate::error::build_error::BuildError,
  >;
  /// `self.designMode = value;` (lib.dom.d.ts line 12655).
  fn set_design_mode<
    R: crate::rust::ty::Ty,
    At: crate::rust::place::Place,
    V: crate::rust::assignable::Assignable<crate::rust::ts_string::TsString>,
  >(
    &self,
    block: &mut crate::rust::block::Block<'s, '_, R, At>,
    value: &crate::rust::ex::Ex<'s, V>,
  ) -> std::result::Result<(), crate::error::build_error::BuildError>;
  /// `self.dir` (lib.dom.d.ts line 12661).
  fn dir(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_string::TsString>,
    crate::error::build_error::BuildError,
  >;
  /// `self.dir = value;` (lib.dom.d.ts line 12661).
  fn set_dir<
    R: crate::rust::ty::Ty,
    At: crate::rust::place::Place,
    V: crate::rust::assignable::Assignable<crate::rust::ts_string::TsString>,
  >(
    &self,
    block: &mut crate::rust::block::Block<'s, '_, R, At>,
    value: &crate::rust::ex::Ex<'s, V>,
  ) -> std::result::Result<(), crate::error::build_error::BuildError>;
  /// `self.doctype` (lib.dom.d.ts line 12667).
  fn doctype(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<
      's,
      crate::rust::nullable::Nullable<crate::rust::dom::core::document_type::DocumentType>,
    >,
    crate::error::build_error::BuildError,
  >;
  /// `self.documentElement` (lib.dom.d.ts line 12673).
  fn document_element(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::html_element::HtmlElement>,
    crate::error::build_error::BuildError,
  >;
  /// `self.documentURI` (lib.dom.d.ts line 12679).
  fn document_uri(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_string::TsString>,
    crate::error::build_error::BuildError,
  >;
  /// `self.embeds` (lib.dom.d.ts line 12692).
  #[cfg(feature = "dom-html")]
  fn embeds(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<
      's,
      crate::rust::dom::core::html_collection_of::HtmlCollectionOf<
        crate::rust::dom::html::html_embed_element::HtmlEmbedElement,
      >,
    >,
    crate::error::build_error::BuildError,
  >;
  /// `self.forms` (lib.dom.d.ts line 12705).
  #[cfg(feature = "dom-html")]
  fn forms(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<
      's,
      crate::rust::dom::core::html_collection_of::HtmlCollectionOf<
        crate::rust::dom::html::html_form_element::HtmlFormElement,
      >,
    >,
    crate::error::build_error::BuildError,
  >;
  /// `self.fragmentDirective` (lib.dom.d.ts line 12711).
  #[cfg(feature = "dom-window")]
  fn fragment_directive(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::dom::window::fragment_directive::FragmentDirective>,
    crate::error::build_error::BuildError,
  >;
  /// `self.fullscreenEnabled` (lib.dom.d.ts line 12724).
  fn fullscreen_enabled(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_boolean::TsBoolean>,
    crate::error::build_error::BuildError,
  >;
  /// `self.head` (lib.dom.d.ts line 12730).
  #[cfg(feature = "dom-html")]
  fn head(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::dom::html::html_head_element::HtmlHeadElement>,
    crate::error::build_error::BuildError,
  >;
  /// `self.hidden` (lib.dom.d.ts line 12736).
  fn hidden(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_boolean::TsBoolean>,
    crate::error::build_error::BuildError,
  >;
  /// `self.images` (lib.dom.d.ts line 12742).
  #[cfg(feature = "dom-html")]
  fn images(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<
      's,
      crate::rust::dom::core::html_collection_of::HtmlCollectionOf<
        crate::rust::dom::html::html_image_element::HtmlImageElement,
      >,
    >,
    crate::error::build_error::BuildError,
  >;
  /// `self.implementation` (lib.dom.d.ts line 12748).
  fn implementation(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::dom::core::dom_implementation::DomImplementation>,
    crate::error::build_error::BuildError,
  >;
  /// `self.lastModified` (lib.dom.d.ts line 12760).
  fn last_modified(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_string::TsString>,
    crate::error::build_error::BuildError,
  >;
  /// `self.location` (lib.dom.d.ts line 12779).
  #[cfg(feature = "dom-window")]
  fn location(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::dom::window::location::Location>,
    crate::error::build_error::BuildError,
  >;
  /// `self.onfullscreenchange` (lib.dom.d.ts line 12782).
  fn onfullscreenchange(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<
      's,
      crate::rust::nullable::Nullable<
        crate::rust::fn1::Fn1<crate::rust::event::Event, crate::rust::ts_void::TsVoid>,
      >,
    >,
    crate::error::build_error::BuildError,
  >;
  /// `self.onfullscreenchange = value;` (lib.dom.d.ts line 12782).
  fn set_onfullscreenchange<
    R: crate::rust::ty::Ty,
    At: crate::rust::place::Place,
    V: crate::rust::assignable::Assignable<
        crate::rust::nullable::Nullable<
          crate::rust::fn1::Fn1<crate::rust::event::Event, crate::rust::ts_void::TsVoid>,
        >,
      >,
  >(
    &self,
    block: &mut crate::rust::block::Block<'s, '_, R, At>,
    value: &crate::rust::ex::Ex<'s, V>,
  ) -> std::result::Result<(), crate::error::build_error::BuildError>;
  /// `self.onfullscreenerror` (lib.dom.d.ts line 12784).
  fn onfullscreenerror(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<
      's,
      crate::rust::nullable::Nullable<
        crate::rust::fn1::Fn1<crate::rust::event::Event, crate::rust::ts_void::TsVoid>,
      >,
    >,
    crate::error::build_error::BuildError,
  >;
  /// `self.onfullscreenerror = value;` (lib.dom.d.ts line 12784).
  fn set_onfullscreenerror<
    R: crate::rust::ty::Ty,
    At: crate::rust::place::Place,
    V: crate::rust::assignable::Assignable<
        crate::rust::nullable::Nullable<
          crate::rust::fn1::Fn1<crate::rust::event::Event, crate::rust::ts_void::TsVoid>,
        >,
      >,
  >(
    &self,
    block: &mut crate::rust::block::Block<'s, '_, R, At>,
    value: &crate::rust::ex::Ex<'s, V>,
  ) -> std::result::Result<(), crate::error::build_error::BuildError>;
  /// `self.onpointerlockchange` (lib.dom.d.ts line 12786).
  fn onpointerlockchange(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<
      's,
      crate::rust::nullable::Nullable<
        crate::rust::fn1::Fn1<crate::rust::event::Event, crate::rust::ts_void::TsVoid>,
      >,
    >,
    crate::error::build_error::BuildError,
  >;
  /// `self.onpointerlockchange = value;` (lib.dom.d.ts line 12786).
  fn set_onpointerlockchange<
    R: crate::rust::ty::Ty,
    At: crate::rust::place::Place,
    V: crate::rust::assignable::Assignable<
        crate::rust::nullable::Nullable<
          crate::rust::fn1::Fn1<crate::rust::event::Event, crate::rust::ts_void::TsVoid>,
        >,
      >,
  >(
    &self,
    block: &mut crate::rust::block::Block<'s, '_, R, At>,
    value: &crate::rust::ex::Ex<'s, V>,
  ) -> std::result::Result<(), crate::error::build_error::BuildError>;
  /// `self.onpointerlockerror` (lib.dom.d.ts line 12788).
  fn onpointerlockerror(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<
      's,
      crate::rust::nullable::Nullable<
        crate::rust::fn1::Fn1<crate::rust::event::Event, crate::rust::ts_void::TsVoid>,
      >,
    >,
    crate::error::build_error::BuildError,
  >;
  /// `self.onpointerlockerror = value;` (lib.dom.d.ts line 12788).
  fn set_onpointerlockerror<
    R: crate::rust::ty::Ty,
    At: crate::rust::place::Place,
    V: crate::rust::assignable::Assignable<
        crate::rust::nullable::Nullable<
          crate::rust::fn1::Fn1<crate::rust::event::Event, crate::rust::ts_void::TsVoid>,
        >,
      >,
  >(
    &self,
    block: &mut crate::rust::block::Block<'s, '_, R, At>,
    value: &crate::rust::ex::Ex<'s, V>,
  ) -> std::result::Result<(), crate::error::build_error::BuildError>;
  /// `self.onreadystatechange` (lib.dom.d.ts line 12790).
  fn onreadystatechange(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<
      's,
      crate::rust::nullable::Nullable<
        crate::rust::fn1::Fn1<crate::rust::event::Event, crate::rust::ts_void::TsVoid>,
      >,
    >,
    crate::error::build_error::BuildError,
  >;
  /// `self.onreadystatechange = value;` (lib.dom.d.ts line 12790).
  fn set_onreadystatechange<
    R: crate::rust::ty::Ty,
    At: crate::rust::place::Place,
    V: crate::rust::assignable::Assignable<
        crate::rust::nullable::Nullable<
          crate::rust::fn1::Fn1<crate::rust::event::Event, crate::rust::ts_void::TsVoid>,
        >,
      >,
  >(
    &self,
    block: &mut crate::rust::block::Block<'s, '_, R, At>,
    value: &crate::rust::ex::Ex<'s, V>,
  ) -> std::result::Result<(), crate::error::build_error::BuildError>;
  /// `self.onvisibilitychange` (lib.dom.d.ts line 12792).
  fn onvisibilitychange(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<
      's,
      crate::rust::nullable::Nullable<
        crate::rust::fn1::Fn1<crate::rust::event::Event, crate::rust::ts_void::TsVoid>,
      >,
    >,
    crate::error::build_error::BuildError,
  >;
  /// `self.onvisibilitychange = value;` (lib.dom.d.ts line 12792).
  fn set_onvisibilitychange<
    R: crate::rust::ty::Ty,
    At: crate::rust::place::Place,
    V: crate::rust::assignable::Assignable<
        crate::rust::nullable::Nullable<
          crate::rust::fn1::Fn1<crate::rust::event::Event, crate::rust::ts_void::TsVoid>,
        >,
      >,
  >(
    &self,
    block: &mut crate::rust::block::Block<'s, '_, R, At>,
    value: &crate::rust::ex::Ex<'s, V>,
  ) -> std::result::Result<(), crate::error::build_error::BuildError>;
  /// `self.pictureInPictureEnabled` (lib.dom.d.ts line 12799).
  fn picture_in_picture_enabled(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_boolean::TsBoolean>,
    crate::error::build_error::BuildError,
  >;
  /// `self.plugins` (lib.dom.d.ts line 12805).
  #[cfg(feature = "dom-html")]
  fn plugins(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<
      's,
      crate::rust::dom::core::html_collection_of::HtmlCollectionOf<
        crate::rust::dom::html::html_embed_element::HtmlEmbedElement,
      >,
    >,
    crate::error::build_error::BuildError,
  >;
  /// `self.readyState` (lib.dom.d.ts line 12811).
  fn ready_state(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::dom::core::document_ready_state::DocumentReadyState>,
    crate::error::build_error::BuildError,
  >;
  /// `self.referrer` (lib.dom.d.ts line 12817).
  fn referrer(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_string::TsString>,
    crate::error::build_error::BuildError,
  >;
  /// `self.scripts` (lib.dom.d.ts line 12830).
  #[cfg(feature = "dom-html")]
  fn scripts(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<
      's,
      crate::rust::dom::core::html_collection_of::HtmlCollectionOf<
        crate::rust::dom::html::html_script_element::HtmlScriptElement,
      >,
    >,
    crate::error::build_error::BuildError,
  >;
  /// `self.scrollingElement` (lib.dom.d.ts line 12836).
  fn scrolling_element(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::nullable::Nullable<crate::rust::element::Element>>,
    crate::error::build_error::BuildError,
  >;
  /// `self.timeline` (lib.dom.d.ts line 12842).
  #[cfg(feature = "dom-animation")]
  fn timeline(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::dom::animation::document_timeline::DocumentTimeline>,
    crate::error::build_error::BuildError,
  >;
  /// `self.title` (lib.dom.d.ts line 12848).
  fn title(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_string::TsString>,
    crate::error::build_error::BuildError,
  >;
  /// `self.title = value;` (lib.dom.d.ts line 12848).
  fn set_title<
    R: crate::rust::ty::Ty,
    At: crate::rust::place::Place,
    V: crate::rust::assignable::Assignable<crate::rust::ts_string::TsString>,
  >(
    &self,
    block: &mut crate::rust::block::Block<'s, '_, R, At>,
    value: &crate::rust::ex::Ex<'s, V>,
  ) -> std::result::Result<(), crate::error::build_error::BuildError>;
  /// `self.visibilityState` (lib.dom.d.ts line 12854).
  fn visibility_state(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<
      's,
      crate::rust::dom::core::document_visibility_state::DocumentVisibilityState,
    >,
    crate::error::build_error::BuildError,
  >;
  /// `self.caretPositionFromPoint(x, y, options?)` (lib.dom.d.ts line 12875).
  fn caret_position_from_point<
    A0: crate::rust::assignable::Assignable<crate::rust::ts_number::TsNumber>,
    A1: crate::rust::assignable::Assignable<crate::rust::ts_number::TsNumber>,
    O0: crate::rust::optional_arg::OptionalArg<
        's,
        crate::rust::dom::core::caret_position_from_point_options::CaretPositionFromPointOptions,
      >,
  >(
    &self,
    x: &crate::rust::ex::Ex<'s, A0>,
    y: &crate::rust::ex::Ex<'s, A1>,
    options: O0,
  ) -> std::result::Result<
    crate::rust::ex::Ex<
      's,
      crate::rust::nullable::Nullable<crate::rust::dom::core::caret_position::CaretPosition>,
    >,
    crate::error::build_error::BuildError,
  >;
  /// `self.close()` (lib.dom.d.ts line 12893).
  fn close(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_void::TsVoid>,
    crate::error::build_error::BuildError,
  >;
  /// `self.createAttribute(local_name)` (lib.dom.d.ts line 12899).
  fn create_attribute<A0: crate::rust::assignable::Assignable<crate::rust::ts_string::TsString>>(
    &self,
    local_name: &crate::rust::ex::Ex<'s, A0>,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::dom::core::attr::Attr>,
    crate::error::build_error::BuildError,
  >;
  /// `self.createAttributeNS(namespace, qualified_name)` (lib.dom.d.ts line 12905).
  fn create_attribute_ns<
    A0: crate::rust::assignable::Assignable<
        crate::rust::nullable::Nullable<crate::rust::ts_string::TsString>,
      >,
    A1: crate::rust::assignable::Assignable<crate::rust::ts_string::TsString>,
  >(
    &self,
    namespace: &crate::rust::ex::Ex<'s, A0>,
    qualified_name: &crate::rust::ex::Ex<'s, A1>,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::dom::core::attr::Attr>,
    crate::error::build_error::BuildError,
  >;
  /// `self.createCDATASection(data)` (lib.dom.d.ts line 12911).
  fn create_cdata_section<
    A0: crate::rust::assignable::Assignable<crate::rust::ts_string::TsString>,
  >(
    &self,
    data: &crate::rust::ex::Ex<'s, A0>,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::dom::core::cdata_section::CdataSection>,
    crate::error::build_error::BuildError,
  >;
  /// `self.createComment(data)` (lib.dom.d.ts line 12917).
  fn create_comment<A0: crate::rust::assignable::Assignable<crate::rust::ts_string::TsString>>(
    &self,
    data: &crate::rust::ex::Ex<'s, A0>,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::dom::core::comment::Comment>,
    crate::error::build_error::BuildError,
  >;
  /// `self.createDocumentFragment()` (lib.dom.d.ts line 12923).
  fn create_document_fragment(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::dom::core::document_fragment::DocumentFragment>,
    crate::error::build_error::BuildError,
  >;
  /// `self.createElement(tag_name)`, keyed by a tag (lib.dom.d.ts line 12929).
  fn create_element<
    K: crate::rust::tag_in::TagIn<
        crate::rust::dom::core::html_element_tag_name_map::HtmlElementTagNameMap,
      >,
  >(
    &self,
    _key: K,
  ) -> std::result::Result<
    crate::rust::ex::Ex<
      's,
      <K as crate::rust::tag_in::TagIn<
        crate::rust::dom::core::html_element_tag_name_map::HtmlElementTagNameMap,
      >>::Element,
    >,
    crate::error::build_error::BuildError,
  >;
  /// `self.createNodeIterator(root, what_to_show?)` (lib.dom.d.ts line 13029); it does not take `filter?` yet.
  fn create_node_iterator<
    A0: crate::rust::assignable::Assignable<crate::rust::dom::core::node::Node>,
    O0: crate::rust::optional_arg::OptionalArg<'s, crate::rust::ts_number::TsNumber>,
  >(
    &self,
    root: &crate::rust::ex::Ex<'s, A0>,
    what_to_show: O0,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::dom::core::node_iterator::NodeIterator>,
    crate::error::build_error::BuildError,
  >;
  /// `self.createProcessingInstruction(target, data)` (lib.dom.d.ts line 13035).
  fn create_processing_instruction<
    A0: crate::rust::assignable::Assignable<crate::rust::ts_string::TsString>,
    A1: crate::rust::assignable::Assignable<crate::rust::ts_string::TsString>,
  >(
    &self,
    target: &crate::rust::ex::Ex<'s, A0>,
    data: &crate::rust::ex::Ex<'s, A1>,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::dom::core::processing_instruction::ProcessingInstruction>,
    crate::error::build_error::BuildError,
  >;
  /// `self.createRange()` (lib.dom.d.ts line 13041).
  fn create_range(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::dom::core::range::Range>,
    crate::error::build_error::BuildError,
  >;
  /// `self.createTextNode(data)` (lib.dom.d.ts line 13047).
  fn create_text_node<A0: crate::rust::assignable::Assignable<crate::rust::ts_string::TsString>>(
    &self,
    data: &crate::rust::ex::Ex<'s, A0>,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::dom::core::text::Text>,
    crate::error::build_error::BuildError,
  >;
  /// `self.createTreeWalker(root, what_to_show?)` (lib.dom.d.ts line 13053); it does not take `filter?` yet.
  fn create_tree_walker<
    A0: crate::rust::assignable::Assignable<crate::rust::dom::core::node::Node>,
    O0: crate::rust::optional_arg::OptionalArg<'s, crate::rust::ts_number::TsNumber>,
  >(
    &self,
    root: &crate::rust::ex::Ex<'s, A0>,
    what_to_show: O0,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::dom::core::tree_walker::TreeWalker>,
    crate::error::build_error::BuildError,
  >;
  /// `self.exitFullscreen()` (lib.dom.d.ts line 13066).
  fn exit_fullscreen(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::promise::Promise<crate::rust::ts_void::TsVoid>>,
    crate::error::build_error::BuildError,
  >;
  /// `self.exitPictureInPicture()` (lib.dom.d.ts line 13072).
  fn exit_picture_in_picture(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::promise::Promise<crate::rust::ts_void::TsVoid>>,
    crate::error::build_error::BuildError,
  >;
  /// `self.exitPointerLock()` (lib.dom.d.ts line 13078).
  fn exit_pointer_lock(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_void::TsVoid>,
    crate::error::build_error::BuildError,
  >;
  /// `self.getElementById(element_id)` (lib.dom.d.ts line 13080).
  fn get_element_by_id<A0: crate::rust::assignable::Assignable<crate::rust::ts_string::TsString>>(
    &self,
    element_id: &crate::rust::ex::Ex<'s, A0>,
  ) -> std::result::Result<
    crate::rust::ex::Ex<
      's,
      crate::rust::nullable::Nullable<crate::rust::html_element::HtmlElement>,
    >,
    crate::error::build_error::BuildError,
  >;
  /// `self.getElementsByClassName(class_names)` (lib.dom.d.ts line 13086).
  fn get_elements_by_class_name<
    A0: crate::rust::assignable::Assignable<crate::rust::ts_string::TsString>,
  >(
    &self,
    class_names: &crate::rust::ex::Ex<'s, A0>,
  ) -> std::result::Result<
    crate::rust::ex::Ex<
      's,
      crate::rust::dom::core::html_collection_of::HtmlCollectionOf<crate::rust::element::Element>,
    >,
    crate::error::build_error::BuildError,
  >;
  /// `self.getElementsByName(element_name)` (lib.dom.d.ts line 13092).
  fn get_elements_by_name<
    A0: crate::rust::assignable::Assignable<crate::rust::ts_string::TsString>,
  >(
    &self,
    element_name: &crate::rust::ex::Ex<'s, A0>,
  ) -> std::result::Result<
    crate::rust::ex::Ex<
      's,
      crate::rust::dom::core::node_list_of::NodeListOf<crate::rust::html_element::HtmlElement>,
    >,
    crate::error::build_error::BuildError,
  >;
  /// `self.getSelection()` (lib.dom.d.ts line 13118).
  fn get_selection(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<
      's,
      crate::rust::nullable::Nullable<crate::rust::dom::core::selection::Selection>,
    >,
    crate::error::build_error::BuildError,
  >;
  /// `self.hasFocus()` (lib.dom.d.ts line 13124).
  fn has_focus(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_boolean::TsBoolean>,
    crate::error::build_error::BuildError,
  >;
  /// `self.hasStorageAccess()` (lib.dom.d.ts line 13130).
  fn has_storage_access(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::promise::Promise<crate::rust::ts_boolean::TsBoolean>>,
    crate::error::build_error::BuildError,
  >;
  /// `self.requestStorageAccess()` (lib.dom.d.ts line 13176).
  fn request_storage_access(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::promise::Promise<crate::rust::ts_void::TsVoid>>,
    crate::error::build_error::BuildError,
  >;
  /// `self.startViewTransition()` (lib.dom.d.ts line 13182); it does not take `callback_options?` yet.
  #[cfg(feature = "dom-animation")]
  fn start_view_transition(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::dom::animation::view_transition::ViewTransition>,
    crate::error::build_error::BuildError,
  >;
}

impl<'s, I: crate::rust::extends::Extends<crate::rust::document::Document>> DocumentMembers<'s>
  for crate::rust::ex::Ex<'s, I>
{
  fn url(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_string::TsString>,
    crate::error::build_error::BuildError,
  > {
    self.read_member("URL")
  }
  #[cfg(feature = "dom-animation")]
  fn active_view_transition(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<
      's,
      crate::rust::nullable::Nullable<crate::rust::dom::animation::view_transition::ViewTransition>,
    >,
    crate::error::build_error::BuildError,
  > {
    self.read_member("activeViewTransition")
  }
  fn body(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::html_element::HtmlElement>,
    crate::error::build_error::BuildError,
  > {
    self.read_member("body")
  }
  fn set_body<
    R: crate::rust::ty::Ty,
    At: crate::rust::place::Place,
    V: crate::rust::assignable::Assignable<crate::rust::html_element::HtmlElement>,
  >(
    &self,
    block: &mut crate::rust::block::Block<'s, '_, R, At>,
    value: &crate::rust::ex::Ex<'s, V>,
  ) -> std::result::Result<(), crate::error::build_error::BuildError> {
    block.assign_member(self, "body", value)
  }
  fn character_set(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_string::TsString>,
    crate::error::build_error::BuildError,
  > {
    self.read_member("characterSet")
  }
  fn compat_mode(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_string::TsString>,
    crate::error::build_error::BuildError,
  > {
    self.read_member("compatMode")
  }
  fn content_type(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_string::TsString>,
    crate::error::build_error::BuildError,
  > {
    self.read_member("contentType")
  }
  fn cookie(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_string::TsString>,
    crate::error::build_error::BuildError,
  > {
    self.read_member("cookie")
  }
  fn set_cookie<
    R: crate::rust::ty::Ty,
    At: crate::rust::place::Place,
    V: crate::rust::assignable::Assignable<crate::rust::ts_string::TsString>,
  >(
    &self,
    block: &mut crate::rust::block::Block<'s, '_, R, At>,
    value: &crate::rust::ex::Ex<'s, V>,
  ) -> std::result::Result<(), crate::error::build_error::BuildError> {
    block.assign_member(self, "cookie", value)
  }
  fn design_mode(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_string::TsString>,
    crate::error::build_error::BuildError,
  > {
    self.read_member("designMode")
  }
  fn set_design_mode<
    R: crate::rust::ty::Ty,
    At: crate::rust::place::Place,
    V: crate::rust::assignable::Assignable<crate::rust::ts_string::TsString>,
  >(
    &self,
    block: &mut crate::rust::block::Block<'s, '_, R, At>,
    value: &crate::rust::ex::Ex<'s, V>,
  ) -> std::result::Result<(), crate::error::build_error::BuildError> {
    block.assign_member(self, "designMode", value)
  }
  fn dir(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_string::TsString>,
    crate::error::build_error::BuildError,
  > {
    self.read_member("dir")
  }
  fn set_dir<
    R: crate::rust::ty::Ty,
    At: crate::rust::place::Place,
    V: crate::rust::assignable::Assignable<crate::rust::ts_string::TsString>,
  >(
    &self,
    block: &mut crate::rust::block::Block<'s, '_, R, At>,
    value: &crate::rust::ex::Ex<'s, V>,
  ) -> std::result::Result<(), crate::error::build_error::BuildError> {
    block.assign_member(self, "dir", value)
  }
  fn doctype(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<
      's,
      crate::rust::nullable::Nullable<crate::rust::dom::core::document_type::DocumentType>,
    >,
    crate::error::build_error::BuildError,
  > {
    self.read_member("doctype")
  }
  fn document_element(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::html_element::HtmlElement>,
    crate::error::build_error::BuildError,
  > {
    self.read_member("documentElement")
  }
  fn document_uri(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_string::TsString>,
    crate::error::build_error::BuildError,
  > {
    self.read_member("documentURI")
  }
  #[cfg(feature = "dom-html")]
  fn embeds(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<
      's,
      crate::rust::dom::core::html_collection_of::HtmlCollectionOf<
        crate::rust::dom::html::html_embed_element::HtmlEmbedElement,
      >,
    >,
    crate::error::build_error::BuildError,
  > {
    self.read_member("embeds")
  }
  #[cfg(feature = "dom-html")]
  fn forms(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<
      's,
      crate::rust::dom::core::html_collection_of::HtmlCollectionOf<
        crate::rust::dom::html::html_form_element::HtmlFormElement,
      >,
    >,
    crate::error::build_error::BuildError,
  > {
    self.read_member("forms")
  }
  #[cfg(feature = "dom-window")]
  fn fragment_directive(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::dom::window::fragment_directive::FragmentDirective>,
    crate::error::build_error::BuildError,
  > {
    self.read_member("fragmentDirective")
  }
  fn fullscreen_enabled(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_boolean::TsBoolean>,
    crate::error::build_error::BuildError,
  > {
    self.read_member("fullscreenEnabled")
  }
  #[cfg(feature = "dom-html")]
  fn head(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::dom::html::html_head_element::HtmlHeadElement>,
    crate::error::build_error::BuildError,
  > {
    self.read_member("head")
  }
  fn hidden(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_boolean::TsBoolean>,
    crate::error::build_error::BuildError,
  > {
    self.read_member("hidden")
  }
  #[cfg(feature = "dom-html")]
  fn images(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<
      's,
      crate::rust::dom::core::html_collection_of::HtmlCollectionOf<
        crate::rust::dom::html::html_image_element::HtmlImageElement,
      >,
    >,
    crate::error::build_error::BuildError,
  > {
    self.read_member("images")
  }
  fn implementation(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::dom::core::dom_implementation::DomImplementation>,
    crate::error::build_error::BuildError,
  > {
    self.read_member("implementation")
  }
  fn last_modified(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_string::TsString>,
    crate::error::build_error::BuildError,
  > {
    self.read_member("lastModified")
  }
  #[cfg(feature = "dom-window")]
  fn location(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::dom::window::location::Location>,
    crate::error::build_error::BuildError,
  > {
    self.read_member("location")
  }
  fn onfullscreenchange(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<
      's,
      crate::rust::nullable::Nullable<
        crate::rust::fn1::Fn1<crate::rust::event::Event, crate::rust::ts_void::TsVoid>,
      >,
    >,
    crate::error::build_error::BuildError,
  > {
    self.read_member("onfullscreenchange")
  }
  fn set_onfullscreenchange<
    R: crate::rust::ty::Ty,
    At: crate::rust::place::Place,
    V: crate::rust::assignable::Assignable<
        crate::rust::nullable::Nullable<
          crate::rust::fn1::Fn1<crate::rust::event::Event, crate::rust::ts_void::TsVoid>,
        >,
      >,
  >(
    &self,
    block: &mut crate::rust::block::Block<'s, '_, R, At>,
    value: &crate::rust::ex::Ex<'s, V>,
  ) -> std::result::Result<(), crate::error::build_error::BuildError> {
    block.assign_member(self, "onfullscreenchange", value)
  }
  fn onfullscreenerror(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<
      's,
      crate::rust::nullable::Nullable<
        crate::rust::fn1::Fn1<crate::rust::event::Event, crate::rust::ts_void::TsVoid>,
      >,
    >,
    crate::error::build_error::BuildError,
  > {
    self.read_member("onfullscreenerror")
  }
  fn set_onfullscreenerror<
    R: crate::rust::ty::Ty,
    At: crate::rust::place::Place,
    V: crate::rust::assignable::Assignable<
        crate::rust::nullable::Nullable<
          crate::rust::fn1::Fn1<crate::rust::event::Event, crate::rust::ts_void::TsVoid>,
        >,
      >,
  >(
    &self,
    block: &mut crate::rust::block::Block<'s, '_, R, At>,
    value: &crate::rust::ex::Ex<'s, V>,
  ) -> std::result::Result<(), crate::error::build_error::BuildError> {
    block.assign_member(self, "onfullscreenerror", value)
  }
  fn onpointerlockchange(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<
      's,
      crate::rust::nullable::Nullable<
        crate::rust::fn1::Fn1<crate::rust::event::Event, crate::rust::ts_void::TsVoid>,
      >,
    >,
    crate::error::build_error::BuildError,
  > {
    self.read_member("onpointerlockchange")
  }
  fn set_onpointerlockchange<
    R: crate::rust::ty::Ty,
    At: crate::rust::place::Place,
    V: crate::rust::assignable::Assignable<
        crate::rust::nullable::Nullable<
          crate::rust::fn1::Fn1<crate::rust::event::Event, crate::rust::ts_void::TsVoid>,
        >,
      >,
  >(
    &self,
    block: &mut crate::rust::block::Block<'s, '_, R, At>,
    value: &crate::rust::ex::Ex<'s, V>,
  ) -> std::result::Result<(), crate::error::build_error::BuildError> {
    block.assign_member(self, "onpointerlockchange", value)
  }
  fn onpointerlockerror(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<
      's,
      crate::rust::nullable::Nullable<
        crate::rust::fn1::Fn1<crate::rust::event::Event, crate::rust::ts_void::TsVoid>,
      >,
    >,
    crate::error::build_error::BuildError,
  > {
    self.read_member("onpointerlockerror")
  }
  fn set_onpointerlockerror<
    R: crate::rust::ty::Ty,
    At: crate::rust::place::Place,
    V: crate::rust::assignable::Assignable<
        crate::rust::nullable::Nullable<
          crate::rust::fn1::Fn1<crate::rust::event::Event, crate::rust::ts_void::TsVoid>,
        >,
      >,
  >(
    &self,
    block: &mut crate::rust::block::Block<'s, '_, R, At>,
    value: &crate::rust::ex::Ex<'s, V>,
  ) -> std::result::Result<(), crate::error::build_error::BuildError> {
    block.assign_member(self, "onpointerlockerror", value)
  }
  fn onreadystatechange(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<
      's,
      crate::rust::nullable::Nullable<
        crate::rust::fn1::Fn1<crate::rust::event::Event, crate::rust::ts_void::TsVoid>,
      >,
    >,
    crate::error::build_error::BuildError,
  > {
    self.read_member("onreadystatechange")
  }
  fn set_onreadystatechange<
    R: crate::rust::ty::Ty,
    At: crate::rust::place::Place,
    V: crate::rust::assignable::Assignable<
        crate::rust::nullable::Nullable<
          crate::rust::fn1::Fn1<crate::rust::event::Event, crate::rust::ts_void::TsVoid>,
        >,
      >,
  >(
    &self,
    block: &mut crate::rust::block::Block<'s, '_, R, At>,
    value: &crate::rust::ex::Ex<'s, V>,
  ) -> std::result::Result<(), crate::error::build_error::BuildError> {
    block.assign_member(self, "onreadystatechange", value)
  }
  fn onvisibilitychange(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<
      's,
      crate::rust::nullable::Nullable<
        crate::rust::fn1::Fn1<crate::rust::event::Event, crate::rust::ts_void::TsVoid>,
      >,
    >,
    crate::error::build_error::BuildError,
  > {
    self.read_member("onvisibilitychange")
  }
  fn set_onvisibilitychange<
    R: crate::rust::ty::Ty,
    At: crate::rust::place::Place,
    V: crate::rust::assignable::Assignable<
        crate::rust::nullable::Nullable<
          crate::rust::fn1::Fn1<crate::rust::event::Event, crate::rust::ts_void::TsVoid>,
        >,
      >,
  >(
    &self,
    block: &mut crate::rust::block::Block<'s, '_, R, At>,
    value: &crate::rust::ex::Ex<'s, V>,
  ) -> std::result::Result<(), crate::error::build_error::BuildError> {
    block.assign_member(self, "onvisibilitychange", value)
  }
  fn picture_in_picture_enabled(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_boolean::TsBoolean>,
    crate::error::build_error::BuildError,
  > {
    self.read_member("pictureInPictureEnabled")
  }
  #[cfg(feature = "dom-html")]
  fn plugins(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<
      's,
      crate::rust::dom::core::html_collection_of::HtmlCollectionOf<
        crate::rust::dom::html::html_embed_element::HtmlEmbedElement,
      >,
    >,
    crate::error::build_error::BuildError,
  > {
    self.read_member("plugins")
  }
  fn ready_state(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::dom::core::document_ready_state::DocumentReadyState>,
    crate::error::build_error::BuildError,
  > {
    self.read_member("readyState")
  }
  fn referrer(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_string::TsString>,
    crate::error::build_error::BuildError,
  > {
    self.read_member("referrer")
  }
  #[cfg(feature = "dom-html")]
  fn scripts(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<
      's,
      crate::rust::dom::core::html_collection_of::HtmlCollectionOf<
        crate::rust::dom::html::html_script_element::HtmlScriptElement,
      >,
    >,
    crate::error::build_error::BuildError,
  > {
    self.read_member("scripts")
  }
  fn scrolling_element(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::nullable::Nullable<crate::rust::element::Element>>,
    crate::error::build_error::BuildError,
  > {
    self.read_member("scrollingElement")
  }
  #[cfg(feature = "dom-animation")]
  fn timeline(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::dom::animation::document_timeline::DocumentTimeline>,
    crate::error::build_error::BuildError,
  > {
    self.read_member("timeline")
  }
  fn title(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_string::TsString>,
    crate::error::build_error::BuildError,
  > {
    self.read_member("title")
  }
  fn set_title<
    R: crate::rust::ty::Ty,
    At: crate::rust::place::Place,
    V: crate::rust::assignable::Assignable<crate::rust::ts_string::TsString>,
  >(
    &self,
    block: &mut crate::rust::block::Block<'s, '_, R, At>,
    value: &crate::rust::ex::Ex<'s, V>,
  ) -> std::result::Result<(), crate::error::build_error::BuildError> {
    block.assign_member(self, "title", value)
  }
  fn visibility_state(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<
      's,
      crate::rust::dom::core::document_visibility_state::DocumentVisibilityState,
    >,
    crate::error::build_error::BuildError,
  > {
    self.read_member("visibilityState")
  }
  fn caret_position_from_point<
    A0: crate::rust::assignable::Assignable<crate::rust::ts_number::TsNumber>,
    A1: crate::rust::assignable::Assignable<crate::rust::ts_number::TsNumber>,
    O0: crate::rust::optional_arg::OptionalArg<
        's,
        crate::rust::dom::core::caret_position_from_point_options::CaretPositionFromPointOptions,
      >,
  >(
    &self,
    x: &crate::rust::ex::Ex<'s, A0>,
    y: &crate::rust::ex::Ex<'s, A1>,
    options: O0,
  ) -> std::result::Result<
    crate::rust::ex::Ex<
      's,
      crate::rust::nullable::Nullable<crate::rust::dom::core::caret_position::CaretPosition>,
    >,
    crate::error::build_error::BuildError,
  > {
    self.call_trailing(
      "caretPositionFromPoint",
      std::vec![x.expr().clone(), y.expr().clone()],
      &[x.refs(), y.refs()].concat(),
      [crate::rust::optional_parts::OptionalParts::parts(options)],
    )
  }
  fn close(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_void::TsVoid>,
    crate::error::build_error::BuildError,
  > {
    self.call_method("close", std::vec::Vec::new(), &[])
  }
  fn create_attribute<A0: crate::rust::assignable::Assignable<crate::rust::ts_string::TsString>>(
    &self,
    local_name: &crate::rust::ex::Ex<'s, A0>,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::dom::core::attr::Attr>,
    crate::error::build_error::BuildError,
  > {
    self.call_method(
      "createAttribute",
      std::vec![local_name.expr().clone()],
      local_name.refs(),
    )
  }
  fn create_attribute_ns<
    A0: crate::rust::assignable::Assignable<
        crate::rust::nullable::Nullable<crate::rust::ts_string::TsString>,
      >,
    A1: crate::rust::assignable::Assignable<crate::rust::ts_string::TsString>,
  >(
    &self,
    namespace: &crate::rust::ex::Ex<'s, A0>,
    qualified_name: &crate::rust::ex::Ex<'s, A1>,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::dom::core::attr::Attr>,
    crate::error::build_error::BuildError,
  > {
    self.call_method(
      "createAttributeNS",
      std::vec![namespace.expr().clone(), qualified_name.expr().clone()],
      &[namespace.refs(), qualified_name.refs()].concat(),
    )
  }
  fn create_cdata_section<
    A0: crate::rust::assignable::Assignable<crate::rust::ts_string::TsString>,
  >(
    &self,
    data: &crate::rust::ex::Ex<'s, A0>,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::dom::core::cdata_section::CdataSection>,
    crate::error::build_error::BuildError,
  > {
    self.call_method(
      "createCDATASection",
      std::vec![data.expr().clone()],
      data.refs(),
    )
  }
  fn create_comment<A0: crate::rust::assignable::Assignable<crate::rust::ts_string::TsString>>(
    &self,
    data: &crate::rust::ex::Ex<'s, A0>,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::dom::core::comment::Comment>,
    crate::error::build_error::BuildError,
  > {
    self.call_method("createComment", std::vec![data.expr().clone()], data.refs())
  }
  fn create_document_fragment(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::dom::core::document_fragment::DocumentFragment>,
    crate::error::build_error::BuildError,
  > {
    self.call_method("createDocumentFragment", std::vec::Vec::new(), &[])
  }
  fn create_element<
    K: crate::rust::tag_in::TagIn<
        crate::rust::dom::core::html_element_tag_name_map::HtmlElementTagNameMap,
      >,
  >(
    &self,
    _key: K,
  ) -> std::result::Result<
    crate::rust::ex::Ex<
      's,
      <K as crate::rust::tag_in::TagIn<
        crate::rust::dom::core::html_element_tag_name_map::HtmlElementTagNameMap,
      >>::Element,
    >,
    crate::error::build_error::BuildError,
  > {
    self.call_method(
      "createElement",
      std::vec![crate::domain::ts_module::expr::Expr::string(
        <K as crate::rust::tag_name::TagName>::NAME
      )],
      &[],
    )
  }
  fn create_node_iterator<
    A0: crate::rust::assignable::Assignable<crate::rust::dom::core::node::Node>,
    O0: crate::rust::optional_arg::OptionalArg<'s, crate::rust::ts_number::TsNumber>,
  >(
    &self,
    root: &crate::rust::ex::Ex<'s, A0>,
    what_to_show: O0,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::dom::core::node_iterator::NodeIterator>,
    crate::error::build_error::BuildError,
  > {
    self.call_trailing(
      "createNodeIterator",
      std::vec![root.expr().clone()],
      root.refs(),
      [crate::rust::optional_parts::OptionalParts::parts(
        what_to_show,
      )],
    )
  }
  fn create_processing_instruction<
    A0: crate::rust::assignable::Assignable<crate::rust::ts_string::TsString>,
    A1: crate::rust::assignable::Assignable<crate::rust::ts_string::TsString>,
  >(
    &self,
    target: &crate::rust::ex::Ex<'s, A0>,
    data: &crate::rust::ex::Ex<'s, A1>,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::dom::core::processing_instruction::ProcessingInstruction>,
    crate::error::build_error::BuildError,
  > {
    self.call_method(
      "createProcessingInstruction",
      std::vec![target.expr().clone(), data.expr().clone()],
      &[target.refs(), data.refs()].concat(),
    )
  }
  fn create_range(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::dom::core::range::Range>,
    crate::error::build_error::BuildError,
  > {
    self.call_method("createRange", std::vec::Vec::new(), &[])
  }
  fn create_text_node<A0: crate::rust::assignable::Assignable<crate::rust::ts_string::TsString>>(
    &self,
    data: &crate::rust::ex::Ex<'s, A0>,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::dom::core::text::Text>,
    crate::error::build_error::BuildError,
  > {
    self.call_method(
      "createTextNode",
      std::vec![data.expr().clone()],
      data.refs(),
    )
  }
  fn create_tree_walker<
    A0: crate::rust::assignable::Assignable<crate::rust::dom::core::node::Node>,
    O0: crate::rust::optional_arg::OptionalArg<'s, crate::rust::ts_number::TsNumber>,
  >(
    &self,
    root: &crate::rust::ex::Ex<'s, A0>,
    what_to_show: O0,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::dom::core::tree_walker::TreeWalker>,
    crate::error::build_error::BuildError,
  > {
    self.call_trailing(
      "createTreeWalker",
      std::vec![root.expr().clone()],
      root.refs(),
      [crate::rust::optional_parts::OptionalParts::parts(
        what_to_show,
      )],
    )
  }
  fn exit_fullscreen(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::promise::Promise<crate::rust::ts_void::TsVoid>>,
    crate::error::build_error::BuildError,
  > {
    self.call_method("exitFullscreen", std::vec::Vec::new(), &[])
  }
  fn exit_picture_in_picture(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::promise::Promise<crate::rust::ts_void::TsVoid>>,
    crate::error::build_error::BuildError,
  > {
    self.call_method("exitPictureInPicture", std::vec::Vec::new(), &[])
  }
  fn exit_pointer_lock(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_void::TsVoid>,
    crate::error::build_error::BuildError,
  > {
    self.call_method("exitPointerLock", std::vec::Vec::new(), &[])
  }
  fn get_element_by_id<
    A0: crate::rust::assignable::Assignable<crate::rust::ts_string::TsString>,
  >(
    &self,
    element_id: &crate::rust::ex::Ex<'s, A0>,
  ) -> std::result::Result<
    crate::rust::ex::Ex<
      's,
      crate::rust::nullable::Nullable<crate::rust::html_element::HtmlElement>,
    >,
    crate::error::build_error::BuildError,
  > {
    self.call_method(
      "getElementById",
      std::vec![element_id.expr().clone()],
      element_id.refs(),
    )
  }
  fn get_elements_by_class_name<
    A0: crate::rust::assignable::Assignable<crate::rust::ts_string::TsString>,
  >(
    &self,
    class_names: &crate::rust::ex::Ex<'s, A0>,
  ) -> std::result::Result<
    crate::rust::ex::Ex<
      's,
      crate::rust::dom::core::html_collection_of::HtmlCollectionOf<crate::rust::element::Element>,
    >,
    crate::error::build_error::BuildError,
  > {
    self.call_method(
      "getElementsByClassName",
      std::vec![class_names.expr().clone()],
      class_names.refs(),
    )
  }
  fn get_elements_by_name<
    A0: crate::rust::assignable::Assignable<crate::rust::ts_string::TsString>,
  >(
    &self,
    element_name: &crate::rust::ex::Ex<'s, A0>,
  ) -> std::result::Result<
    crate::rust::ex::Ex<
      's,
      crate::rust::dom::core::node_list_of::NodeListOf<crate::rust::html_element::HtmlElement>,
    >,
    crate::error::build_error::BuildError,
  > {
    self.call_method(
      "getElementsByName",
      std::vec![element_name.expr().clone()],
      element_name.refs(),
    )
  }
  fn get_selection(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<
      's,
      crate::rust::nullable::Nullable<crate::rust::dom::core::selection::Selection>,
    >,
    crate::error::build_error::BuildError,
  > {
    self.call_method("getSelection", std::vec::Vec::new(), &[])
  }
  fn has_focus(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_boolean::TsBoolean>,
    crate::error::build_error::BuildError,
  > {
    self.call_method("hasFocus", std::vec::Vec::new(), &[])
  }
  fn has_storage_access(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::promise::Promise<crate::rust::ts_boolean::TsBoolean>>,
    crate::error::build_error::BuildError,
  > {
    self.call_method("hasStorageAccess", std::vec::Vec::new(), &[])
  }
  fn request_storage_access(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::promise::Promise<crate::rust::ts_void::TsVoid>>,
    crate::error::build_error::BuildError,
  > {
    self.call_method("requestStorageAccess", std::vec::Vec::new(), &[])
  }
  #[cfg(feature = "dom-animation")]
  fn start_view_transition(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::dom::animation::view_transition::ViewTransition>,
    crate::error::build_error::BuildError,
  > {
    self.call_method("startViewTransition", std::vec::Vec::new(), &[])
  }
}

impl<'s> crate::rust::ex::Ex<'s, crate::rust::document::Document> {
  /// `self.getElementById(element_id)` (lib.dom.d.ts line 13080).
  ///
  /// Offered by `Document` and `NonElementParentNode`; this settles which one a method call means.
  pub fn get_element_by_id<
    A0: crate::rust::assignable::Assignable<crate::rust::ts_string::TsString>,
  >(
    &self,
    element_id: &crate::rust::ex::Ex<'s, A0>,
  ) -> std::result::Result<
    crate::rust::ex::Ex<
      's,
      crate::rust::nullable::Nullable<crate::rust::html_element::HtmlElement>,
    >,
    crate::error::build_error::BuildError,
  > {
    self.call_method(
      "getElementById",
      std::vec![element_id.expr().clone()],
      element_id.refs(),
    )
  }
}

impl crate::rust::listen_target::ListenTarget for crate::rust::document::Document {
  type Map = crate::rust::dom::core::document_event_map::DocumentEventMap;
}
