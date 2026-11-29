//! The generated members of the DOM's `Element` (lib.dom.d.ts line 13508), for the hand marker `crate::rust::element::Element`.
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
//! - 2026-11-23T00:44:05Z @AI(PRD-875-EXT TW-7 (c) dictionaries, on Scott's rulings "Plan's builder", "Read trait", "Extends edges" and "Skip unmapped"): it names dictionary markers (members that take or return one, or their modules), generated.
//! - 2026-11-23T14:07:39Z @AI(PRD-875-EXT TW-7 (c) literal enums, on Scott's rulings "Enum is the marker" and "N prefix, Empty"): it names literal types, or dictionaries they made buildable or moved (members that take or give one, or their modules), generated.
//! - 2026-11-25T03:53:57Z @AI(PRD-875-EXT TW-7 (c) optional and rest arguments, on Scott's rulings "Given or None", "Stop at first unmapped" and "Exact rest slice"): its members take optional and rest arguments, generated.
//! - 2026-11-25T16:58:35Z @AI(PRD-875-EXT TW-7 (c) Promise spelling and `then`): its members take or give promises (`Promise<T>`), generated.
//! - 2026-11-25T20:09:15Z @AI(PRD-875-EXT TW-7 (c) EventIn/listen, on Scott's rulings "Two new traits", "Block::listen + ListenTarget", "capture: bool now", "Checked ledger" and "Skip them"): its `ListenTarget` impl, naming the event map its `addEventListener` is keyed by, generated.
//! - 2026-11-25T20:09:15Z @AI(PRD-875-EXT TW-7 (c) TagKey, on Scott's rulings "`TagIn<M>` + first-wins TagKey", "Checked ledger" and "Required-parameter shapes"): its members keyed by a tag (`TagIn` for one map, `TagKey` for a lookup), generated.
//! - 2026-11-26T14:23:42Z @AI(PRD-875-EXT TW-7 (c) arrays, on Scott's rulings "Make it NonNull", "New `TsReadonlyArray<T>`" and "Exact element only"): it names arrays (`TsArray<T>`, `TsReadonlyArray<T>`), dictionaries they made buildable, or dictionaries and literal types they moved (members that take or give one, or their modules), or it is one they moved, or its marker widens through one, generated.
//! - 2026-11-27T23:08:51Z @AI(PRD-875-EXT security landing SEC-9, on Scott's ruling "Exclude in dom-gen"): no member whose name `MemberName` refuses (`HTML_SINK_NAMES`) is generated here, generated.
//! - 2026-11-29T03:00:49Z @AI(PRD-875-EXT TW-7 general unions, on Scott's ruling "Structural name (Recommended)"): its unions of a primitive and a named DOM type, generated.
//! - 2026-11-29T19:22:28Z @AI(PRD-875-EXT TW-7 collections, on Scott's ruling "One tree, checked"): its generic DOM collections, generated.
//! - 2026-11-29T20:12:31Z @AI(PRD-875-EXT TW-7 overloads, on Scott's ruling "Supplied JS arguments (Recommended)"): finite overloads by supplied width, generated.

impl crate::rust::extends::Extends<crate::rust::dom::core::node::Node>
  for crate::rust::element::Element
{
}

impl crate::rust::extends::Extends<crate::rust::dom::core::aria_mixin::AriaMixin>
  for crate::rust::element::Element
{
}

impl crate::rust::extends::Extends<crate::rust::dom::core::animatable::Animatable>
  for crate::rust::element::Element
{
}

impl crate::rust::extends::Extends<crate::rust::dom::core::child_node::ChildNode>
  for crate::rust::element::Element
{
}

impl
  crate::rust::extends::Extends<
    crate::rust::dom::core::non_document_type_child_node::NonDocumentTypeChildNode,
  > for crate::rust::element::Element
{
}

impl crate::rust::extends::Extends<crate::rust::dom::core::parent_node::ParentNode>
  for crate::rust::element::Element
{
}

impl crate::rust::extends::Extends<crate::rust::dom::core::slottable::Slottable>
  for crate::rust::element::Element
{
}

/// The generated members of `Element`, for every value whose type extends it. Call one by its full path
/// (`ElementMembers::member(&value)`), or bring the trait into scope with the prelude.
pub trait ElementMembers<'s>: crate::rust::member_seal::MemberSeal {
  /// `self.attributes` (lib.dom.d.ts line 13514).
  fn attributes(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::dom::core::named_node_map::NamedNodeMap>,
    crate::error::build_error::BuildError,
  >;
  /// `self.classList` (lib.dom.d.ts line 13520).
  fn class_list(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::dom::core::dom_token_list::DomTokenList>,
    crate::error::build_error::BuildError,
  >;
  /// `self.classList = value;` (lib.dom.d.ts line 13520).
  fn set_class_list<
    R: crate::rust::ty::Ty,
    At: crate::rust::place::Place,
    V: crate::rust::assignable::Assignable<crate::rust::ts_string::TsString>,
  >(
    &self,
    block: &mut crate::rust::block::Block<'s, '_, R, At>,
    value: &crate::rust::ex::Ex<'s, V>,
  ) -> std::result::Result<(), crate::error::build_error::BuildError>;
  /// `self.className` (lib.dom.d.ts line 13527).
  fn class_name(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_string::TsString>,
    crate::error::build_error::BuildError,
  >;
  /// `self.className = value;` (lib.dom.d.ts line 13527).
  fn set_class_name<
    R: crate::rust::ty::Ty,
    At: crate::rust::place::Place,
    V: crate::rust::assignable::Assignable<crate::rust::ts_string::TsString>,
  >(
    &self,
    block: &mut crate::rust::block::Block<'s, '_, R, At>,
    value: &crate::rust::ex::Ex<'s, V>,
  ) -> std::result::Result<(), crate::error::build_error::BuildError>;
  /// `self.clientHeight` (lib.dom.d.ts line 13533).
  fn client_height(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_number::TsNumber>,
    crate::error::build_error::BuildError,
  >;
  /// `self.clientLeft` (lib.dom.d.ts line 13539).
  fn client_left(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_number::TsNumber>,
    crate::error::build_error::BuildError,
  >;
  /// `self.clientTop` (lib.dom.d.ts line 13545).
  fn client_top(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_number::TsNumber>,
    crate::error::build_error::BuildError,
  >;
  /// `self.clientWidth` (lib.dom.d.ts line 13551).
  fn client_width(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_number::TsNumber>,
    crate::error::build_error::BuildError,
  >;
  /// `self.currentCSSZoom` (lib.dom.d.ts line 13557).
  fn current_css_zoom(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_number::TsNumber>,
    crate::error::build_error::BuildError,
  >;
  /// `self.customElementRegistry` (lib.dom.d.ts line 13558).
  #[cfg(feature = "dom-html")]
  fn custom_element_registry(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<
      's,
      crate::rust::nullable::Nullable<
        crate::rust::dom::html::custom_element_registry::CustomElementRegistry,
      >,
    >,
    crate::error::build_error::BuildError,
  >;
  /// `self.id` (lib.dom.d.ts line 13564).
  fn id(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_string::TsString>,
    crate::error::build_error::BuildError,
  >;
  /// `self.id = value;` (lib.dom.d.ts line 13564).
  fn set_id<
    R: crate::rust::ty::Ty,
    At: crate::rust::place::Place,
    V: crate::rust::assignable::Assignable<crate::rust::ts_string::TsString>,
  >(
    &self,
    block: &mut crate::rust::block::Block<'s, '_, R, At>,
    value: &crate::rust::ex::Ex<'s, V>,
  ) -> std::result::Result<(), crate::error::build_error::BuildError>;
  /// `self.localName` (lib.dom.d.ts line 13576).
  fn local_name(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_string::TsString>,
    crate::error::build_error::BuildError,
  >;
  /// `self.namespaceURI` (lib.dom.d.ts line 13582).
  fn namespace_uri(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::nullable::Nullable<crate::rust::ts_string::TsString>>,
    crate::error::build_error::BuildError,
  >;
  /// `self.onfullscreenchange` (lib.dom.d.ts line 13584).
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
  /// `self.onfullscreenchange = value;` (lib.dom.d.ts line 13584).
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
  /// `self.onfullscreenerror` (lib.dom.d.ts line 13586).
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
  /// `self.onfullscreenerror = value;` (lib.dom.d.ts line 13586).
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
  /// `self.ownerDocument` (lib.dom.d.ts line 13593).
  fn owner_document(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::document::Document>,
    crate::error::build_error::BuildError,
  >;
  /// `self.part` (lib.dom.d.ts line 13599).
  fn part(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::dom::core::dom_token_list::DomTokenList>,
    crate::error::build_error::BuildError,
  >;
  /// `self.part = value;` (lib.dom.d.ts line 13599).
  fn set_part<
    R: crate::rust::ty::Ty,
    At: crate::rust::place::Place,
    V: crate::rust::assignable::Assignable<crate::rust::ts_string::TsString>,
  >(
    &self,
    block: &mut crate::rust::block::Block<'s, '_, R, At>,
    value: &crate::rust::ex::Ex<'s, V>,
  ) -> std::result::Result<(), crate::error::build_error::BuildError>;
  /// `self.prefix` (lib.dom.d.ts line 13606).
  fn prefix(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::nullable::Nullable<crate::rust::ts_string::TsString>>,
    crate::error::build_error::BuildError,
  >;
  /// `self.scrollHeight` (lib.dom.d.ts line 13612).
  fn scroll_height(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_number::TsNumber>,
    crate::error::build_error::BuildError,
  >;
  /// `self.scrollLeft` (lib.dom.d.ts line 13618).
  fn scroll_left(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_number::TsNumber>,
    crate::error::build_error::BuildError,
  >;
  /// `self.scrollLeft = value;` (lib.dom.d.ts line 13618).
  fn set_scroll_left<
    R: crate::rust::ty::Ty,
    At: crate::rust::place::Place,
    V: crate::rust::assignable::Assignable<crate::rust::ts_number::TsNumber>,
  >(
    &self,
    block: &mut crate::rust::block::Block<'s, '_, R, At>,
    value: &crate::rust::ex::Ex<'s, V>,
  ) -> std::result::Result<(), crate::error::build_error::BuildError>;
  /// `self.scrollTop` (lib.dom.d.ts line 13624).
  fn scroll_top(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_number::TsNumber>,
    crate::error::build_error::BuildError,
  >;
  /// `self.scrollTop = value;` (lib.dom.d.ts line 13624).
  fn set_scroll_top<
    R: crate::rust::ty::Ty,
    At: crate::rust::place::Place,
    V: crate::rust::assignable::Assignable<crate::rust::ts_number::TsNumber>,
  >(
    &self,
    block: &mut crate::rust::block::Block<'s, '_, R, At>,
    value: &crate::rust::ex::Ex<'s, V>,
  ) -> std::result::Result<(), crate::error::build_error::BuildError>;
  /// `self.scrollWidth` (lib.dom.d.ts line 13630).
  fn scroll_width(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_number::TsNumber>,
    crate::error::build_error::BuildError,
  >;
  /// `self.shadowRoot` (lib.dom.d.ts line 13636).
  fn shadow_root(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<
      's,
      crate::rust::nullable::Nullable<crate::rust::dom::core::shadow_root::ShadowRoot>,
    >,
    crate::error::build_error::BuildError,
  >;
  /// `self.slot` (lib.dom.d.ts line 13642).
  fn slot(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_string::TsString>,
    crate::error::build_error::BuildError,
  >;
  /// `self.slot = value;` (lib.dom.d.ts line 13642).
  fn set_slot<
    R: crate::rust::ty::Ty,
    At: crate::rust::place::Place,
    V: crate::rust::assignable::Assignable<crate::rust::ts_string::TsString>,
  >(
    &self,
    block: &mut crate::rust::block::Block<'s, '_, R, At>,
    value: &crate::rust::ex::Ex<'s, V>,
  ) -> std::result::Result<(), crate::error::build_error::BuildError>;
  /// `self.tagName` (lib.dom.d.ts line 13648).
  fn tag_name(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_string::TsString>,
    crate::error::build_error::BuildError,
  >;
  /// `self.attachShadow(init)` (lib.dom.d.ts line 13654).
  fn attach_shadow<
    A0: crate::rust::assignable::Assignable<crate::rust::dom::core::shadow_root_init::ShadowRootInit>,
  >(
    &self,
    init: &crate::rust::ex::Ex<'s, A0>,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::dom::core::shadow_root::ShadowRoot>,
    crate::error::build_error::BuildError,
  >;
  /// `self.checkVisibility(options?)` (lib.dom.d.ts line 13660).
  fn check_visibility<
    O0: crate::rust::optional_arg::OptionalArg<
        's,
        crate::rust::dom::core::check_visibility_options::CheckVisibilityOptions,
      >,
  >(
    &self,
    options: O0,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_boolean::TsBoolean>,
    crate::error::build_error::BuildError,
  >;
  /// `self.closest(selector)`, keyed by a tag (lib.dom.d.ts line 13666).
  fn closest<K: crate::rust::tag_key::TagKey>(
    &self,
    _key: K,
  ) -> std::result::Result<
    crate::rust::ex::Ex<
      's,
      crate::rust::nullable::Nullable<<K as crate::rust::tag_key::TagKey>::Element>,
    >,
    crate::error::build_error::BuildError,
  >;
  /// `self.computedStyleMap()` (lib.dom.d.ts line 13675).
  #[cfg(feature = "dom-css")]
  fn computed_style_map(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<
      's,
      crate::rust::dom::css::style_property_map_read_only::StylePropertyMapReadOnly,
    >,
    crate::error::build_error::BuildError,
  >;
  /// `self.getAttribute(qualified_name)` (lib.dom.d.ts line 13681).
  fn get_attribute<A0: crate::rust::assignable::Assignable<crate::rust::ts_string::TsString>>(
    &self,
    qualified_name: &crate::rust::ex::Ex<'s, A0>,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::nullable::Nullable<crate::rust::ts_string::TsString>>,
    crate::error::build_error::BuildError,
  >;
  /// `self.getAttributeNS(namespace, local_name)` (lib.dom.d.ts line 13687).
  fn get_attribute_ns<
    A0: crate::rust::assignable::Assignable<
        crate::rust::nullable::Nullable<crate::rust::ts_string::TsString>,
      >,
    A1: crate::rust::assignable::Assignable<crate::rust::ts_string::TsString>,
  >(
    &self,
    namespace: &crate::rust::ex::Ex<'s, A0>,
    local_name: &crate::rust::ex::Ex<'s, A1>,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::nullable::Nullable<crate::rust::ts_string::TsString>>,
    crate::error::build_error::BuildError,
  >;
  /// `self.getAttributeNames()` (lib.dom.d.ts line 13693).
  fn get_attribute_names(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_array::TsArray<crate::rust::ts_string::TsString>>,
    crate::error::build_error::BuildError,
  >;
  /// `self.getAttributeNode(qualified_name)` (lib.dom.d.ts line 13699).
  fn get_attribute_node<A0: crate::rust::assignable::Assignable<crate::rust::ts_string::TsString>>(
    &self,
    qualified_name: &crate::rust::ex::Ex<'s, A0>,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::nullable::Nullable<crate::rust::dom::core::attr::Attr>>,
    crate::error::build_error::BuildError,
  >;
  /// `self.getAttributeNodeNS(namespace, local_name)` (lib.dom.d.ts line 13705).
  fn get_attribute_node_ns<
    A0: crate::rust::assignable::Assignable<
        crate::rust::nullable::Nullable<crate::rust::ts_string::TsString>,
      >,
    A1: crate::rust::assignable::Assignable<crate::rust::ts_string::TsString>,
  >(
    &self,
    namespace: &crate::rust::ex::Ex<'s, A0>,
    local_name: &crate::rust::ex::Ex<'s, A1>,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::nullable::Nullable<crate::rust::dom::core::attr::Attr>>,
    crate::error::build_error::BuildError,
  >;
  /// `self.getBoundingClientRect()` (lib.dom.d.ts line 13711).
  fn get_bounding_client_rect(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::dom::core::dom_rect::DomRect>,
    crate::error::build_error::BuildError,
  >;
  /// `self.getClientRects()` (lib.dom.d.ts line 13717).
  fn get_client_rects(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::dom::core::dom_rect_list::DomRectList>,
    crate::error::build_error::BuildError,
  >;
  /// `self.getElementsByClassName(class_names)` (lib.dom.d.ts line 13723).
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
  /// `self.getHTML(options?)` (lib.dom.d.ts line 13749).
  fn get_html<
    O0: crate::rust::optional_arg::OptionalArg<
        's,
        crate::rust::dom::core::get_html_options::GetHtmlOptions,
      >,
  >(
    &self,
    options: O0,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_string::TsString>,
    crate::error::build_error::BuildError,
  >;
  /// `self.hasAttribute(qualified_name)` (lib.dom.d.ts line 13755).
  fn has_attribute<A0: crate::rust::assignable::Assignable<crate::rust::ts_string::TsString>>(
    &self,
    qualified_name: &crate::rust::ex::Ex<'s, A0>,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_boolean::TsBoolean>,
    crate::error::build_error::BuildError,
  >;
  /// `self.hasAttributeNS(namespace, local_name)` (lib.dom.d.ts line 13761).
  fn has_attribute_ns<
    A0: crate::rust::assignable::Assignable<
        crate::rust::nullable::Nullable<crate::rust::ts_string::TsString>,
      >,
    A1: crate::rust::assignable::Assignable<crate::rust::ts_string::TsString>,
  >(
    &self,
    namespace: &crate::rust::ex::Ex<'s, A0>,
    local_name: &crate::rust::ex::Ex<'s, A1>,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_boolean::TsBoolean>,
    crate::error::build_error::BuildError,
  >;
  /// `self.hasAttributes()` (lib.dom.d.ts line 13767).
  fn has_attributes(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_boolean::TsBoolean>,
    crate::error::build_error::BuildError,
  >;
  /// `self.hasPointerCapture(pointer_id)` (lib.dom.d.ts line 13773).
  fn has_pointer_capture<
    A0: crate::rust::assignable::Assignable<crate::rust::ts_number::TsNumber>,
  >(
    &self,
    pointer_id: &crate::rust::ex::Ex<'s, A0>,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_boolean::TsBoolean>,
    crate::error::build_error::BuildError,
  >;
  /// `self.insertAdjacentElement(where_, element)` (lib.dom.d.ts line 13779).
  fn insert_adjacent_element<
    A0: crate::rust::assignable::Assignable<crate::rust::dom::core::insert_position::InsertPosition>,
    A1: crate::rust::assignable::Assignable<crate::rust::element::Element>,
  >(
    &self,
    where_: &crate::rust::ex::Ex<'s, A0>,
    element: &crate::rust::ex::Ex<'s, A1>,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::nullable::Nullable<crate::rust::element::Element>>,
    crate::error::build_error::BuildError,
  >;
  /// `self.releasePointerCapture(pointer_id)` (lib.dom.d.ts line 13806).
  fn release_pointer_capture<
    A0: crate::rust::assignable::Assignable<crate::rust::ts_number::TsNumber>,
  >(
    &self,
    pointer_id: &crate::rust::ex::Ex<'s, A0>,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_void::TsVoid>,
    crate::error::build_error::BuildError,
  >;
  /// `self.removeAttribute(qualified_name)` (lib.dom.d.ts line 13812).
  fn remove_attribute<A0: crate::rust::assignable::Assignable<crate::rust::ts_string::TsString>>(
    &self,
    qualified_name: &crate::rust::ex::Ex<'s, A0>,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_void::TsVoid>,
    crate::error::build_error::BuildError,
  >;
  /// `self.removeAttributeNS(namespace, local_name)` (lib.dom.d.ts line 13818).
  fn remove_attribute_ns<
    A0: crate::rust::assignable::Assignable<
        crate::rust::nullable::Nullable<crate::rust::ts_string::TsString>,
      >,
    A1: crate::rust::assignable::Assignable<crate::rust::ts_string::TsString>,
  >(
    &self,
    namespace: &crate::rust::ex::Ex<'s, A0>,
    local_name: &crate::rust::ex::Ex<'s, A1>,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_void::TsVoid>,
    crate::error::build_error::BuildError,
  >;
  /// `self.removeAttributeNode(attr)` (lib.dom.d.ts line 13824).
  fn remove_attribute_node<
    A0: crate::rust::assignable::Assignable<crate::rust::dom::core::attr::Attr>,
  >(
    &self,
    attr: &crate::rust::ex::Ex<'s, A0>,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::dom::core::attr::Attr>,
    crate::error::build_error::BuildError,
  >;
  /// `self.requestFullscreen(options?)` (lib.dom.d.ts line 13830).
  fn request_fullscreen<
    O0: crate::rust::optional_arg::OptionalArg<
        's,
        crate::rust::dom::core::fullscreen_options::FullscreenOptions,
      >,
  >(
    &self,
    options: O0,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::promise::Promise<crate::rust::ts_void::TsVoid>>,
    crate::error::build_error::BuildError,
  >;
  /// `self.requestPointerLock(options?)` (lib.dom.d.ts line 13836).
  fn request_pointer_lock<
    O0: crate::rust::optional_arg::OptionalArg<
        's,
        crate::rust::dom::core::pointer_lock_options::PointerLockOptions,
      >,
  >(
    &self,
    options: O0,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::promise::Promise<crate::rust::ts_void::TsVoid>>,
    crate::error::build_error::BuildError,
  >;
  /// `self.scroll()` (lib.dom.d.ts line 13842). Supplied-width overload.
  fn scroll_0(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_void::TsVoid>,
    crate::error::build_error::BuildError,
  >;
  /// `self.scroll(options)` (lib.dom.d.ts line 13842). Supplied-width overload.
  fn scroll_1<
    A0: crate::rust::assignable::Assignable<crate::rust::dom::core::scroll_to_options::ScrollToOptions>,
  >(
    &self,
    options: &crate::rust::ex::Ex<'s, A0>,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_void::TsVoid>,
    crate::error::build_error::BuildError,
  >;
  /// `self.scroll(x, y)` (lib.dom.d.ts line 13843). Supplied-width overload.
  fn scroll_2<
    A0: crate::rust::assignable::Assignable<crate::rust::ts_number::TsNumber>,
    A1: crate::rust::assignable::Assignable<crate::rust::ts_number::TsNumber>,
  >(
    &self,
    x: &crate::rust::ex::Ex<'s, A0>,
    y: &crate::rust::ex::Ex<'s, A1>,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_void::TsVoid>,
    crate::error::build_error::BuildError,
  >;
  /// `self.scrollBy()` (lib.dom.d.ts line 13849). Supplied-width overload.
  fn scroll_by_0(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_void::TsVoid>,
    crate::error::build_error::BuildError,
  >;
  /// `self.scrollBy(options)` (lib.dom.d.ts line 13849). Supplied-width overload.
  fn scroll_by_1<
    A0: crate::rust::assignable::Assignable<crate::rust::dom::core::scroll_to_options::ScrollToOptions>,
  >(
    &self,
    options: &crate::rust::ex::Ex<'s, A0>,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_void::TsVoid>,
    crate::error::build_error::BuildError,
  >;
  /// `self.scrollBy(x, y)` (lib.dom.d.ts line 13850). Supplied-width overload.
  fn scroll_by_2<
    A0: crate::rust::assignable::Assignable<crate::rust::ts_number::TsNumber>,
    A1: crate::rust::assignable::Assignable<crate::rust::ts_number::TsNumber>,
  >(
    &self,
    x: &crate::rust::ex::Ex<'s, A0>,
    y: &crate::rust::ex::Ex<'s, A1>,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_void::TsVoid>,
    crate::error::build_error::BuildError,
  >;
  /// `self.scrollIntoView(arg?)` (lib.dom.d.ts line 13856).
  fn scroll_into_view<
    O0: crate::rust::optional_arg::OptionalArg<
        's,
        crate::rust::value_or_boolean::ValueOrBoolean<
          crate::rust::dom::core::scroll_into_view_options::ScrollIntoViewOptions,
        >,
      >,
  >(
    &self,
    arg: O0,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_void::TsVoid>,
    crate::error::build_error::BuildError,
  >;
  /// `self.scrollTo()` (lib.dom.d.ts line 13862). Supplied-width overload.
  fn scroll_to_0(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_void::TsVoid>,
    crate::error::build_error::BuildError,
  >;
  /// `self.scrollTo(options)` (lib.dom.d.ts line 13862). Supplied-width overload.
  fn scroll_to_1<
    A0: crate::rust::assignable::Assignable<crate::rust::dom::core::scroll_to_options::ScrollToOptions>,
  >(
    &self,
    options: &crate::rust::ex::Ex<'s, A0>,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_void::TsVoid>,
    crate::error::build_error::BuildError,
  >;
  /// `self.scrollTo(x, y)` (lib.dom.d.ts line 13863). Supplied-width overload.
  fn scroll_to_2<
    A0: crate::rust::assignable::Assignable<crate::rust::ts_number::TsNumber>,
    A1: crate::rust::assignable::Assignable<crate::rust::ts_number::TsNumber>,
  >(
    &self,
    x: &crate::rust::ex::Ex<'s, A0>,
    y: &crate::rust::ex::Ex<'s, A1>,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_void::TsVoid>,
    crate::error::build_error::BuildError,
  >;
  /// `self.setPointerCapture(pointer_id)` (lib.dom.d.ts line 13899).
  fn set_pointer_capture<
    A0: crate::rust::assignable::Assignable<crate::rust::ts_number::TsNumber>,
  >(
    &self,
    pointer_id: &crate::rust::ex::Ex<'s, A0>,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_void::TsVoid>,
    crate::error::build_error::BuildError,
  >;
  /// `self.textContent` (lib.dom.d.ts line 13913).
  fn text_content(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_string::TsString>,
    crate::error::build_error::BuildError,
  >;
}

impl<'s, I: crate::rust::extends::Extends<crate::rust::element::Element>> ElementMembers<'s>
  for crate::rust::ex::Ex<'s, I>
{
  fn attributes(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::dom::core::named_node_map::NamedNodeMap>,
    crate::error::build_error::BuildError,
  > {
    self.read_member("attributes")
  }
  fn class_list(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::dom::core::dom_token_list::DomTokenList>,
    crate::error::build_error::BuildError,
  > {
    self.read_member("classList")
  }
  fn set_class_list<
    R: crate::rust::ty::Ty,
    At: crate::rust::place::Place,
    V: crate::rust::assignable::Assignable<crate::rust::ts_string::TsString>,
  >(
    &self,
    block: &mut crate::rust::block::Block<'s, '_, R, At>,
    value: &crate::rust::ex::Ex<'s, V>,
  ) -> std::result::Result<(), crate::error::build_error::BuildError> {
    block.assign_member(self, "classList", value)
  }
  fn class_name(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_string::TsString>,
    crate::error::build_error::BuildError,
  > {
    self.read_member("className")
  }
  fn set_class_name<
    R: crate::rust::ty::Ty,
    At: crate::rust::place::Place,
    V: crate::rust::assignable::Assignable<crate::rust::ts_string::TsString>,
  >(
    &self,
    block: &mut crate::rust::block::Block<'s, '_, R, At>,
    value: &crate::rust::ex::Ex<'s, V>,
  ) -> std::result::Result<(), crate::error::build_error::BuildError> {
    block.assign_member(self, "className", value)
  }
  fn client_height(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_number::TsNumber>,
    crate::error::build_error::BuildError,
  > {
    self.read_member("clientHeight")
  }
  fn client_left(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_number::TsNumber>,
    crate::error::build_error::BuildError,
  > {
    self.read_member("clientLeft")
  }
  fn client_top(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_number::TsNumber>,
    crate::error::build_error::BuildError,
  > {
    self.read_member("clientTop")
  }
  fn client_width(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_number::TsNumber>,
    crate::error::build_error::BuildError,
  > {
    self.read_member("clientWidth")
  }
  fn current_css_zoom(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_number::TsNumber>,
    crate::error::build_error::BuildError,
  > {
    self.read_member("currentCSSZoom")
  }
  #[cfg(feature = "dom-html")]
  fn custom_element_registry(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<
      's,
      crate::rust::nullable::Nullable<
        crate::rust::dom::html::custom_element_registry::CustomElementRegistry,
      >,
    >,
    crate::error::build_error::BuildError,
  > {
    self.read_member("customElementRegistry")
  }
  fn id(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_string::TsString>,
    crate::error::build_error::BuildError,
  > {
    self.read_member("id")
  }
  fn set_id<
    R: crate::rust::ty::Ty,
    At: crate::rust::place::Place,
    V: crate::rust::assignable::Assignable<crate::rust::ts_string::TsString>,
  >(
    &self,
    block: &mut crate::rust::block::Block<'s, '_, R, At>,
    value: &crate::rust::ex::Ex<'s, V>,
  ) -> std::result::Result<(), crate::error::build_error::BuildError> {
    block.assign_member(self, "id", value)
  }
  fn local_name(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_string::TsString>,
    crate::error::build_error::BuildError,
  > {
    self.read_member("localName")
  }
  fn namespace_uri(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::nullable::Nullable<crate::rust::ts_string::TsString>>,
    crate::error::build_error::BuildError,
  > {
    self.read_member("namespaceURI")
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
  fn owner_document(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::document::Document>,
    crate::error::build_error::BuildError,
  > {
    self.read_member("ownerDocument")
  }
  fn part(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::dom::core::dom_token_list::DomTokenList>,
    crate::error::build_error::BuildError,
  > {
    self.read_member("part")
  }
  fn set_part<
    R: crate::rust::ty::Ty,
    At: crate::rust::place::Place,
    V: crate::rust::assignable::Assignable<crate::rust::ts_string::TsString>,
  >(
    &self,
    block: &mut crate::rust::block::Block<'s, '_, R, At>,
    value: &crate::rust::ex::Ex<'s, V>,
  ) -> std::result::Result<(), crate::error::build_error::BuildError> {
    block.assign_member(self, "part", value)
  }
  fn prefix(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::nullable::Nullable<crate::rust::ts_string::TsString>>,
    crate::error::build_error::BuildError,
  > {
    self.read_member("prefix")
  }
  fn scroll_height(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_number::TsNumber>,
    crate::error::build_error::BuildError,
  > {
    self.read_member("scrollHeight")
  }
  fn scroll_left(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_number::TsNumber>,
    crate::error::build_error::BuildError,
  > {
    self.read_member("scrollLeft")
  }
  fn set_scroll_left<
    R: crate::rust::ty::Ty,
    At: crate::rust::place::Place,
    V: crate::rust::assignable::Assignable<crate::rust::ts_number::TsNumber>,
  >(
    &self,
    block: &mut crate::rust::block::Block<'s, '_, R, At>,
    value: &crate::rust::ex::Ex<'s, V>,
  ) -> std::result::Result<(), crate::error::build_error::BuildError> {
    block.assign_member(self, "scrollLeft", value)
  }
  fn scroll_top(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_number::TsNumber>,
    crate::error::build_error::BuildError,
  > {
    self.read_member("scrollTop")
  }
  fn set_scroll_top<
    R: crate::rust::ty::Ty,
    At: crate::rust::place::Place,
    V: crate::rust::assignable::Assignable<crate::rust::ts_number::TsNumber>,
  >(
    &self,
    block: &mut crate::rust::block::Block<'s, '_, R, At>,
    value: &crate::rust::ex::Ex<'s, V>,
  ) -> std::result::Result<(), crate::error::build_error::BuildError> {
    block.assign_member(self, "scrollTop", value)
  }
  fn scroll_width(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_number::TsNumber>,
    crate::error::build_error::BuildError,
  > {
    self.read_member("scrollWidth")
  }
  fn shadow_root(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<
      's,
      crate::rust::nullable::Nullable<crate::rust::dom::core::shadow_root::ShadowRoot>,
    >,
    crate::error::build_error::BuildError,
  > {
    self.read_member("shadowRoot")
  }
  fn slot(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_string::TsString>,
    crate::error::build_error::BuildError,
  > {
    self.read_member("slot")
  }
  fn set_slot<
    R: crate::rust::ty::Ty,
    At: crate::rust::place::Place,
    V: crate::rust::assignable::Assignable<crate::rust::ts_string::TsString>,
  >(
    &self,
    block: &mut crate::rust::block::Block<'s, '_, R, At>,
    value: &crate::rust::ex::Ex<'s, V>,
  ) -> std::result::Result<(), crate::error::build_error::BuildError> {
    block.assign_member(self, "slot", value)
  }
  fn tag_name(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_string::TsString>,
    crate::error::build_error::BuildError,
  > {
    self.read_member("tagName")
  }
  fn attach_shadow<
    A0: crate::rust::assignable::Assignable<crate::rust::dom::core::shadow_root_init::ShadowRootInit>,
  >(
    &self,
    init: &crate::rust::ex::Ex<'s, A0>,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::dom::core::shadow_root::ShadowRoot>,
    crate::error::build_error::BuildError,
  > {
    self.call_method("attachShadow", std::vec![init.expr().clone()], init.refs())
  }
  fn check_visibility<
    O0: crate::rust::optional_arg::OptionalArg<
        's,
        crate::rust::dom::core::check_visibility_options::CheckVisibilityOptions,
      >,
  >(
    &self,
    options: O0,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_boolean::TsBoolean>,
    crate::error::build_error::BuildError,
  > {
    self.call_trailing(
      "checkVisibility",
      std::vec::Vec::new(),
      &[],
      [crate::rust::optional_parts::OptionalParts::parts(options)],
    )
  }
  fn closest<K: crate::rust::tag_key::TagKey>(
    &self,
    _key: K,
  ) -> std::result::Result<
    crate::rust::ex::Ex<
      's,
      crate::rust::nullable::Nullable<<K as crate::rust::tag_key::TagKey>::Element>,
    >,
    crate::error::build_error::BuildError,
  > {
    self.call_method(
      "closest",
      std::vec![crate::domain::ts_module::expr::Expr::string(
        <K as crate::rust::tag_name::TagName>::NAME
      )],
      &[],
    )
  }
  #[cfg(feature = "dom-css")]
  fn computed_style_map(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<
      's,
      crate::rust::dom::css::style_property_map_read_only::StylePropertyMapReadOnly,
    >,
    crate::error::build_error::BuildError,
  > {
    self.call_method("computedStyleMap", std::vec::Vec::new(), &[])
  }
  fn get_attribute<A0: crate::rust::assignable::Assignable<crate::rust::ts_string::TsString>>(
    &self,
    qualified_name: &crate::rust::ex::Ex<'s, A0>,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::nullable::Nullable<crate::rust::ts_string::TsString>>,
    crate::error::build_error::BuildError,
  > {
    self.call_method(
      "getAttribute",
      std::vec![qualified_name.expr().clone()],
      qualified_name.refs(),
    )
  }
  fn get_attribute_ns<
    A0: crate::rust::assignable::Assignable<
        crate::rust::nullable::Nullable<crate::rust::ts_string::TsString>,
      >,
    A1: crate::rust::assignable::Assignable<crate::rust::ts_string::TsString>,
  >(
    &self,
    namespace: &crate::rust::ex::Ex<'s, A0>,
    local_name: &crate::rust::ex::Ex<'s, A1>,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::nullable::Nullable<crate::rust::ts_string::TsString>>,
    crate::error::build_error::BuildError,
  > {
    self.call_method(
      "getAttributeNS",
      std::vec![namespace.expr().clone(), local_name.expr().clone()],
      &[namespace.refs(), local_name.refs()].concat(),
    )
  }
  fn get_attribute_names(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_array::TsArray<crate::rust::ts_string::TsString>>,
    crate::error::build_error::BuildError,
  > {
    self.call_method("getAttributeNames", std::vec::Vec::new(), &[])
  }
  fn get_attribute_node<
    A0: crate::rust::assignable::Assignable<crate::rust::ts_string::TsString>,
  >(
    &self,
    qualified_name: &crate::rust::ex::Ex<'s, A0>,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::nullable::Nullable<crate::rust::dom::core::attr::Attr>>,
    crate::error::build_error::BuildError,
  > {
    self.call_method(
      "getAttributeNode",
      std::vec![qualified_name.expr().clone()],
      qualified_name.refs(),
    )
  }
  fn get_attribute_node_ns<
    A0: crate::rust::assignable::Assignable<
        crate::rust::nullable::Nullable<crate::rust::ts_string::TsString>,
      >,
    A1: crate::rust::assignable::Assignable<crate::rust::ts_string::TsString>,
  >(
    &self,
    namespace: &crate::rust::ex::Ex<'s, A0>,
    local_name: &crate::rust::ex::Ex<'s, A1>,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::nullable::Nullable<crate::rust::dom::core::attr::Attr>>,
    crate::error::build_error::BuildError,
  > {
    self.call_method(
      "getAttributeNodeNS",
      std::vec![namespace.expr().clone(), local_name.expr().clone()],
      &[namespace.refs(), local_name.refs()].concat(),
    )
  }
  fn get_bounding_client_rect(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::dom::core::dom_rect::DomRect>,
    crate::error::build_error::BuildError,
  > {
    self.call_method("getBoundingClientRect", std::vec::Vec::new(), &[])
  }
  fn get_client_rects(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::dom::core::dom_rect_list::DomRectList>,
    crate::error::build_error::BuildError,
  > {
    self.call_method("getClientRects", std::vec::Vec::new(), &[])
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
  fn get_html<
    O0: crate::rust::optional_arg::OptionalArg<
        's,
        crate::rust::dom::core::get_html_options::GetHtmlOptions,
      >,
  >(
    &self,
    options: O0,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_string::TsString>,
    crate::error::build_error::BuildError,
  > {
    self.call_trailing(
      "getHTML",
      std::vec::Vec::new(),
      &[],
      [crate::rust::optional_parts::OptionalParts::parts(options)],
    )
  }
  fn has_attribute<A0: crate::rust::assignable::Assignable<crate::rust::ts_string::TsString>>(
    &self,
    qualified_name: &crate::rust::ex::Ex<'s, A0>,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_boolean::TsBoolean>,
    crate::error::build_error::BuildError,
  > {
    self.call_method(
      "hasAttribute",
      std::vec![qualified_name.expr().clone()],
      qualified_name.refs(),
    )
  }
  fn has_attribute_ns<
    A0: crate::rust::assignable::Assignable<
        crate::rust::nullable::Nullable<crate::rust::ts_string::TsString>,
      >,
    A1: crate::rust::assignable::Assignable<crate::rust::ts_string::TsString>,
  >(
    &self,
    namespace: &crate::rust::ex::Ex<'s, A0>,
    local_name: &crate::rust::ex::Ex<'s, A1>,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_boolean::TsBoolean>,
    crate::error::build_error::BuildError,
  > {
    self.call_method(
      "hasAttributeNS",
      std::vec![namespace.expr().clone(), local_name.expr().clone()],
      &[namespace.refs(), local_name.refs()].concat(),
    )
  }
  fn has_attributes(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_boolean::TsBoolean>,
    crate::error::build_error::BuildError,
  > {
    self.call_method("hasAttributes", std::vec::Vec::new(), &[])
  }
  fn has_pointer_capture<
    A0: crate::rust::assignable::Assignable<crate::rust::ts_number::TsNumber>,
  >(
    &self,
    pointer_id: &crate::rust::ex::Ex<'s, A0>,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_boolean::TsBoolean>,
    crate::error::build_error::BuildError,
  > {
    self.call_method(
      "hasPointerCapture",
      std::vec![pointer_id.expr().clone()],
      pointer_id.refs(),
    )
  }
  fn insert_adjacent_element<
    A0: crate::rust::assignable::Assignable<crate::rust::dom::core::insert_position::InsertPosition>,
    A1: crate::rust::assignable::Assignable<crate::rust::element::Element>,
  >(
    &self,
    where_: &crate::rust::ex::Ex<'s, A0>,
    element: &crate::rust::ex::Ex<'s, A1>,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::nullable::Nullable<crate::rust::element::Element>>,
    crate::error::build_error::BuildError,
  > {
    self.call_method(
      "insertAdjacentElement",
      std::vec![where_.expr().clone(), element.expr().clone()],
      &[where_.refs(), element.refs()].concat(),
    )
  }
  fn release_pointer_capture<
    A0: crate::rust::assignable::Assignable<crate::rust::ts_number::TsNumber>,
  >(
    &self,
    pointer_id: &crate::rust::ex::Ex<'s, A0>,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_void::TsVoid>,
    crate::error::build_error::BuildError,
  > {
    self.call_method(
      "releasePointerCapture",
      std::vec![pointer_id.expr().clone()],
      pointer_id.refs(),
    )
  }
  fn remove_attribute<A0: crate::rust::assignable::Assignable<crate::rust::ts_string::TsString>>(
    &self,
    qualified_name: &crate::rust::ex::Ex<'s, A0>,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_void::TsVoid>,
    crate::error::build_error::BuildError,
  > {
    self.call_method(
      "removeAttribute",
      std::vec![qualified_name.expr().clone()],
      qualified_name.refs(),
    )
  }
  fn remove_attribute_ns<
    A0: crate::rust::assignable::Assignable<
        crate::rust::nullable::Nullable<crate::rust::ts_string::TsString>,
      >,
    A1: crate::rust::assignable::Assignable<crate::rust::ts_string::TsString>,
  >(
    &self,
    namespace: &crate::rust::ex::Ex<'s, A0>,
    local_name: &crate::rust::ex::Ex<'s, A1>,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_void::TsVoid>,
    crate::error::build_error::BuildError,
  > {
    self.call_method(
      "removeAttributeNS",
      std::vec![namespace.expr().clone(), local_name.expr().clone()],
      &[namespace.refs(), local_name.refs()].concat(),
    )
  }
  fn remove_attribute_node<
    A0: crate::rust::assignable::Assignable<crate::rust::dom::core::attr::Attr>,
  >(
    &self,
    attr: &crate::rust::ex::Ex<'s, A0>,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::dom::core::attr::Attr>,
    crate::error::build_error::BuildError,
  > {
    self.call_method(
      "removeAttributeNode",
      std::vec![attr.expr().clone()],
      attr.refs(),
    )
  }
  fn request_fullscreen<
    O0: crate::rust::optional_arg::OptionalArg<
        's,
        crate::rust::dom::core::fullscreen_options::FullscreenOptions,
      >,
  >(
    &self,
    options: O0,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::promise::Promise<crate::rust::ts_void::TsVoid>>,
    crate::error::build_error::BuildError,
  > {
    self.call_trailing(
      "requestFullscreen",
      std::vec::Vec::new(),
      &[],
      [crate::rust::optional_parts::OptionalParts::parts(options)],
    )
  }
  fn request_pointer_lock<
    O0: crate::rust::optional_arg::OptionalArg<
        's,
        crate::rust::dom::core::pointer_lock_options::PointerLockOptions,
      >,
  >(
    &self,
    options: O0,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::promise::Promise<crate::rust::ts_void::TsVoid>>,
    crate::error::build_error::BuildError,
  > {
    self.call_trailing(
      "requestPointerLock",
      std::vec::Vec::new(),
      &[],
      [crate::rust::optional_parts::OptionalParts::parts(options)],
    )
  }
  fn scroll_0(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_void::TsVoid>,
    crate::error::build_error::BuildError,
  > {
    self.call_method("scroll", std::vec::Vec::new(), &[])
  }
  fn scroll_1<
    A0: crate::rust::assignable::Assignable<crate::rust::dom::core::scroll_to_options::ScrollToOptions>,
  >(
    &self,
    options: &crate::rust::ex::Ex<'s, A0>,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_void::TsVoid>,
    crate::error::build_error::BuildError,
  > {
    self.call_method("scroll", std::vec![options.expr().clone()], options.refs())
  }
  fn scroll_2<
    A0: crate::rust::assignable::Assignable<crate::rust::ts_number::TsNumber>,
    A1: crate::rust::assignable::Assignable<crate::rust::ts_number::TsNumber>,
  >(
    &self,
    x: &crate::rust::ex::Ex<'s, A0>,
    y: &crate::rust::ex::Ex<'s, A1>,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_void::TsVoid>,
    crate::error::build_error::BuildError,
  > {
    self.call_method(
      "scroll",
      std::vec![x.expr().clone(), y.expr().clone()],
      &[x.refs(), y.refs()].concat(),
    )
  }
  fn scroll_by_0(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_void::TsVoid>,
    crate::error::build_error::BuildError,
  > {
    self.call_method("scrollBy", std::vec::Vec::new(), &[])
  }
  fn scroll_by_1<
    A0: crate::rust::assignable::Assignable<crate::rust::dom::core::scroll_to_options::ScrollToOptions>,
  >(
    &self,
    options: &crate::rust::ex::Ex<'s, A0>,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_void::TsVoid>,
    crate::error::build_error::BuildError,
  > {
    self.call_method(
      "scrollBy",
      std::vec![options.expr().clone()],
      options.refs(),
    )
  }
  fn scroll_by_2<
    A0: crate::rust::assignable::Assignable<crate::rust::ts_number::TsNumber>,
    A1: crate::rust::assignable::Assignable<crate::rust::ts_number::TsNumber>,
  >(
    &self,
    x: &crate::rust::ex::Ex<'s, A0>,
    y: &crate::rust::ex::Ex<'s, A1>,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_void::TsVoid>,
    crate::error::build_error::BuildError,
  > {
    self.call_method(
      "scrollBy",
      std::vec![x.expr().clone(), y.expr().clone()],
      &[x.refs(), y.refs()].concat(),
    )
  }
  fn scroll_into_view<
    O0: crate::rust::optional_arg::OptionalArg<
        's,
        crate::rust::value_or_boolean::ValueOrBoolean<
          crate::rust::dom::core::scroll_into_view_options::ScrollIntoViewOptions,
        >,
      >,
  >(
    &self,
    arg: O0,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_void::TsVoid>,
    crate::error::build_error::BuildError,
  > {
    self.call_trailing(
      "scrollIntoView",
      std::vec::Vec::new(),
      &[],
      [crate::rust::optional_parts::OptionalParts::parts(arg)],
    )
  }
  fn scroll_to_0(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_void::TsVoid>,
    crate::error::build_error::BuildError,
  > {
    self.call_method("scrollTo", std::vec::Vec::new(), &[])
  }
  fn scroll_to_1<
    A0: crate::rust::assignable::Assignable<crate::rust::dom::core::scroll_to_options::ScrollToOptions>,
  >(
    &self,
    options: &crate::rust::ex::Ex<'s, A0>,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_void::TsVoid>,
    crate::error::build_error::BuildError,
  > {
    self.call_method(
      "scrollTo",
      std::vec![options.expr().clone()],
      options.refs(),
    )
  }
  fn scroll_to_2<
    A0: crate::rust::assignable::Assignable<crate::rust::ts_number::TsNumber>,
    A1: crate::rust::assignable::Assignable<crate::rust::ts_number::TsNumber>,
  >(
    &self,
    x: &crate::rust::ex::Ex<'s, A0>,
    y: &crate::rust::ex::Ex<'s, A1>,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_void::TsVoid>,
    crate::error::build_error::BuildError,
  > {
    self.call_method(
      "scrollTo",
      std::vec![x.expr().clone(), y.expr().clone()],
      &[x.refs(), y.refs()].concat(),
    )
  }
  fn set_pointer_capture<
    A0: crate::rust::assignable::Assignable<crate::rust::ts_number::TsNumber>,
  >(
    &self,
    pointer_id: &crate::rust::ex::Ex<'s, A0>,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_void::TsVoid>,
    crate::error::build_error::BuildError,
  > {
    self.call_method(
      "setPointerCapture",
      std::vec![pointer_id.expr().clone()],
      pointer_id.refs(),
    )
  }
  fn text_content(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_string::TsString>,
    crate::error::build_error::BuildError,
  > {
    self.read_member("textContent")
  }
}

impl<'s> crate::rust::ex::Ex<'s, crate::rust::element::Element> {
  /// `self.ownerDocument` (lib.dom.d.ts line 13593).
  ///
  /// Offered by `Element` and `Node`; this settles which one a method call means.
  pub fn owner_document(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::document::Document>,
    crate::error::build_error::BuildError,
  > {
    self.read_member("ownerDocument")
  }
  /// `self.textContent` (lib.dom.d.ts line 13913).
  ///
  /// Offered by `Element` and `Node`; this settles which one a method call means.
  pub fn text_content(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_string::TsString>,
    crate::error::build_error::BuildError,
  > {
    self.read_member("textContent")
  }
}

impl crate::rust::listen_target::ListenTarget for crate::rust::element::Element {
  type Map = crate::rust::dom::core::element_event_map::ElementEventMap;
}
