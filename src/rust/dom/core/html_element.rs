//! The generated members of the DOM's `HTMLElement` (lib.dom.d.ts line 17729), for the hand marker `crate::rust::html_element::HtmlElement`.
//!
//! The marker and its hand members stay hand-written; this file adds the members dom-gen generates, which every
//! subtype reaches through `Extends`. Do not edit: change dom-gen or `dom-gen/exclusions.toml`, then run
//! `cargo run --locked` in `dom-gen/`.
//!
//! Revision History
//! - 2026-11-21T14:33:06Z @AI(typewright-v1 TW-7 (c)-2, on the owner's rulings "Traits + prelude", "Exclude them too" and "Generated pub use file"): NEW, generated.
//! - 2026-11-22T00:32:26Z @AI(typewright-v1 TW-7 (c)-3, the plan's "`Assignable` and `T <: T|null`" mechanism): its members take `Assignable` arguments, generated.
//! - 2026-11-22T01:55:38Z @AI(typewright-v1 TW-7 (c)-4, the hand markers' generated ancestors): the `Extends` impls to its lib ancestors with generated markers, generated.
//! - 2026-11-25T03:53:57Z @AI(typewright-v1 TW-7 (c) optional and rest arguments, on the owner's rulings "Given or None", "Stop at first unmapped" and "Exact rest slice"): its members take optional and rest arguments, generated.
//! - 2026-11-25T20:09:15Z @AI(typewright-v1 TW-7 (c) EventIn/listen, on the owner's rulings "Two new traits", "Block::listen + ListenTarget", "capture: bool now", "Checked ledger" and "Skip them"): its `ListenTarget` impl, naming the event map its `addEventListener` is keyed by, generated.
//! - 2026-12-30T16:02:33Z @AI(typewright-v1 0.2.0 Phase D step (b), .hidden, on the owner's ruling "Generated, with duration (Recommended)"): `set_hidden`, its `hidden` written as lib's `boolean` arm only, generated.

impl
  crate::rust::extends::Extends<
    crate::rust::dom::core::element_css_inline_style::ElementCssInlineStyle,
  > for crate::rust::html_element::HtmlElement
{
}

#[cfg(feature = "dom-html")]
impl
  crate::rust::extends::Extends<
    crate::rust::dom::html::element_content_editable::ElementContentEditable,
  > for crate::rust::html_element::HtmlElement
{
}

impl
  crate::rust::extends::Extends<crate::rust::dom::core::global_event_handlers::GlobalEventHandlers>
  for crate::rust::html_element::HtmlElement
{
}

impl crate::rust::extends::Extends<crate::rust::dom::core::html_or_svg_element::HtmlOrSvgElement>
  for crate::rust::html_element::HtmlElement
{
}

impl crate::rust::extends::Extends<crate::rust::dom::core::node::Node>
  for crate::rust::html_element::HtmlElement
{
}

impl crate::rust::extends::Extends<crate::rust::dom::core::aria_mixin::AriaMixin>
  for crate::rust::html_element::HtmlElement
{
}

impl crate::rust::extends::Extends<crate::rust::dom::core::animatable::Animatable>
  for crate::rust::html_element::HtmlElement
{
}

impl crate::rust::extends::Extends<crate::rust::dom::core::child_node::ChildNode>
  for crate::rust::html_element::HtmlElement
{
}

impl
  crate::rust::extends::Extends<
    crate::rust::dom::core::non_document_type_child_node::NonDocumentTypeChildNode,
  > for crate::rust::html_element::HtmlElement
{
}

impl crate::rust::extends::Extends<crate::rust::dom::core::parent_node::ParentNode>
  for crate::rust::html_element::HtmlElement
{
}

impl crate::rust::extends::Extends<crate::rust::dom::core::slottable::Slottable>
  for crate::rust::html_element::HtmlElement
{
}

/// The generated members of `HTMLElement`, for every value whose type extends it. Call one by its full path
/// (`HtmlElementMembers::member(&value)`), or bring the trait into scope with the prelude.
pub trait HtmlElementMembers<'s>: crate::rust::member_seal::MemberSeal {
  /// `self.accessKey` (lib.dom.d.ts line 17735).
  fn access_key(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_string::TsString>,
    crate::error::build_error::BuildError,
  >;
  /// `self.accessKey = value;` (lib.dom.d.ts line 17735).
  fn set_access_key<
    R: crate::rust::ty::Ty,
    At: crate::rust::place::Place,
    V: crate::rust::assignable::Assignable<crate::rust::ts_string::TsString>,
  >(
    &self,
    block: &mut crate::rust::block::Block<'s, '_, R, At>,
    value: &crate::rust::ex::Ex<'s, V>,
  ) -> std::result::Result<(), crate::error::build_error::BuildError>;
  /// `self.accessKeyLabel` (lib.dom.d.ts line 17741).
  fn access_key_label(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_string::TsString>,
    crate::error::build_error::BuildError,
  >;
  /// `self.autocapitalize` (lib.dom.d.ts line 17747).
  fn autocapitalize(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_string::TsString>,
    crate::error::build_error::BuildError,
  >;
  /// `self.autocapitalize = value;` (lib.dom.d.ts line 17747).
  fn set_autocapitalize<
    R: crate::rust::ty::Ty,
    At: crate::rust::place::Place,
    V: crate::rust::assignable::Assignable<crate::rust::ts_string::TsString>,
  >(
    &self,
    block: &mut crate::rust::block::Block<'s, '_, R, At>,
    value: &crate::rust::ex::Ex<'s, V>,
  ) -> std::result::Result<(), crate::error::build_error::BuildError>;
  /// `self.autocorrect` (lib.dom.d.ts line 17753).
  fn autocorrect(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_boolean::TsBoolean>,
    crate::error::build_error::BuildError,
  >;
  /// `self.autocorrect = value;` (lib.dom.d.ts line 17753).
  fn set_autocorrect<
    R: crate::rust::ty::Ty,
    At: crate::rust::place::Place,
    V: crate::rust::assignable::Assignable<crate::rust::ts_boolean::TsBoolean>,
  >(
    &self,
    block: &mut crate::rust::block::Block<'s, '_, R, At>,
    value: &crate::rust::ex::Ex<'s, V>,
  ) -> std::result::Result<(), crate::error::build_error::BuildError>;
  /// `self.dir` (lib.dom.d.ts line 17759).
  fn dir(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_string::TsString>,
    crate::error::build_error::BuildError,
  >;
  /// `self.dir = value;` (lib.dom.d.ts line 17759).
  fn set_dir<
    R: crate::rust::ty::Ty,
    At: crate::rust::place::Place,
    V: crate::rust::assignable::Assignable<crate::rust::ts_string::TsString>,
  >(
    &self,
    block: &mut crate::rust::block::Block<'s, '_, R, At>,
    value: &crate::rust::ex::Ex<'s, V>,
  ) -> std::result::Result<(), crate::error::build_error::BuildError>;
  /// `self.draggable` (lib.dom.d.ts line 17765).
  fn draggable(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_boolean::TsBoolean>,
    crate::error::build_error::BuildError,
  >;
  /// `self.draggable = value;` (lib.dom.d.ts line 17765).
  fn set_draggable<
    R: crate::rust::ty::Ty,
    At: crate::rust::place::Place,
    V: crate::rust::assignable::Assignable<crate::rust::ts_boolean::TsBoolean>,
  >(
    &self,
    block: &mut crate::rust::block::Block<'s, '_, R, At>,
    value: &crate::rust::ex::Ex<'s, V>,
  ) -> std::result::Result<(), crate::error::build_error::BuildError>;
  /// `self.hidden = value;` (lib.dom.d.ts line 17771).
  fn set_hidden<
    R: crate::rust::ty::Ty,
    At: crate::rust::place::Place,
    V: crate::rust::assignable::Assignable<crate::rust::ts_boolean::TsBoolean>,
  >(
    &self,
    block: &mut crate::rust::block::Block<'s, '_, R, At>,
    value: &crate::rust::ex::Ex<'s, V>,
  ) -> std::result::Result<(), crate::error::build_error::BuildError>;
  /// `self.inert` (lib.dom.d.ts line 17777).
  fn inert(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_boolean::TsBoolean>,
    crate::error::build_error::BuildError,
  >;
  /// `self.inert = value;` (lib.dom.d.ts line 17777).
  fn set_inert<
    R: crate::rust::ty::Ty,
    At: crate::rust::place::Place,
    V: crate::rust::assignable::Assignable<crate::rust::ts_boolean::TsBoolean>,
  >(
    &self,
    block: &mut crate::rust::block::Block<'s, '_, R, At>,
    value: &crate::rust::ex::Ex<'s, V>,
  ) -> std::result::Result<(), crate::error::build_error::BuildError>;
  /// `self.innerText` (lib.dom.d.ts line 17783).
  fn inner_text(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_string::TsString>,
    crate::error::build_error::BuildError,
  >;
  /// `self.lang` (lib.dom.d.ts line 17789).
  fn lang(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_string::TsString>,
    crate::error::build_error::BuildError,
  >;
  /// `self.lang = value;` (lib.dom.d.ts line 17789).
  fn set_lang<
    R: crate::rust::ty::Ty,
    At: crate::rust::place::Place,
    V: crate::rust::assignable::Assignable<crate::rust::ts_string::TsString>,
  >(
    &self,
    block: &mut crate::rust::block::Block<'s, '_, R, At>,
    value: &crate::rust::ex::Ex<'s, V>,
  ) -> std::result::Result<(), crate::error::build_error::BuildError>;
  /// `self.offsetHeight` (lib.dom.d.ts line 17795).
  fn offset_height(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_number::TsNumber>,
    crate::error::build_error::BuildError,
  >;
  /// `self.offsetLeft` (lib.dom.d.ts line 17801).
  fn offset_left(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_number::TsNumber>,
    crate::error::build_error::BuildError,
  >;
  /// `self.offsetParent` (lib.dom.d.ts line 17807).
  fn offset_parent(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::nullable::Nullable<crate::rust::element::Element>>,
    crate::error::build_error::BuildError,
  >;
  /// `self.offsetTop` (lib.dom.d.ts line 17813).
  fn offset_top(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_number::TsNumber>,
    crate::error::build_error::BuildError,
  >;
  /// `self.offsetWidth` (lib.dom.d.ts line 17819).
  fn offset_width(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_number::TsNumber>,
    crate::error::build_error::BuildError,
  >;
  /// `self.outerText` (lib.dom.d.ts line 17825).
  fn outer_text(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_string::TsString>,
    crate::error::build_error::BuildError,
  >;
  /// `self.popover` (lib.dom.d.ts line 17831).
  fn popover(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::nullable::Nullable<crate::rust::ts_string::TsString>>,
    crate::error::build_error::BuildError,
  >;
  /// `self.popover = value;` (lib.dom.d.ts line 17831).
  fn set_popover<
    R: crate::rust::ty::Ty,
    At: crate::rust::place::Place,
    V: crate::rust::assignable::Assignable<
        crate::rust::nullable::Nullable<crate::rust::ts_string::TsString>,
      >,
  >(
    &self,
    block: &mut crate::rust::block::Block<'s, '_, R, At>,
    value: &crate::rust::ex::Ex<'s, V>,
  ) -> std::result::Result<(), crate::error::build_error::BuildError>;
  /// `self.spellcheck` (lib.dom.d.ts line 17837).
  fn spellcheck(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_boolean::TsBoolean>,
    crate::error::build_error::BuildError,
  >;
  /// `self.spellcheck = value;` (lib.dom.d.ts line 17837).
  fn set_spellcheck<
    R: crate::rust::ty::Ty,
    At: crate::rust::place::Place,
    V: crate::rust::assignable::Assignable<crate::rust::ts_boolean::TsBoolean>,
  >(
    &self,
    block: &mut crate::rust::block::Block<'s, '_, R, At>,
    value: &crate::rust::ex::Ex<'s, V>,
  ) -> std::result::Result<(), crate::error::build_error::BuildError>;
  /// `self.title` (lib.dom.d.ts line 17843).
  fn title(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_string::TsString>,
    crate::error::build_error::BuildError,
  >;
  /// `self.title = value;` (lib.dom.d.ts line 17843).
  fn set_title<
    R: crate::rust::ty::Ty,
    At: crate::rust::place::Place,
    V: crate::rust::assignable::Assignable<crate::rust::ts_string::TsString>,
  >(
    &self,
    block: &mut crate::rust::block::Block<'s, '_, R, At>,
    value: &crate::rust::ex::Ex<'s, V>,
  ) -> std::result::Result<(), crate::error::build_error::BuildError>;
  /// `self.translate` (lib.dom.d.ts line 17849).
  fn translate(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_boolean::TsBoolean>,
    crate::error::build_error::BuildError,
  >;
  /// `self.translate = value;` (lib.dom.d.ts line 17849).
  fn set_translate<
    R: crate::rust::ty::Ty,
    At: crate::rust::place::Place,
    V: crate::rust::assignable::Assignable<crate::rust::ts_boolean::TsBoolean>,
  >(
    &self,
    block: &mut crate::rust::block::Block<'s, '_, R, At>,
    value: &crate::rust::ex::Ex<'s, V>,
  ) -> std::result::Result<(), crate::error::build_error::BuildError>;
  /// `self.writingSuggestions` (lib.dom.d.ts line 17855).
  fn writing_suggestions(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_string::TsString>,
    crate::error::build_error::BuildError,
  >;
  /// `self.writingSuggestions = value;` (lib.dom.d.ts line 17855).
  fn set_writing_suggestions<
    R: crate::rust::ty::Ty,
    At: crate::rust::place::Place,
    V: crate::rust::assignable::Assignable<crate::rust::ts_string::TsString>,
  >(
    &self,
    block: &mut crate::rust::block::Block<'s, '_, R, At>,
    value: &crate::rust::ex::Ex<'s, V>,
  ) -> std::result::Result<(), crate::error::build_error::BuildError>;
  /// `self.attachInternals()` (lib.dom.d.ts line 17861).
  #[cfg(feature = "dom-html")]
  fn attach_internals(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::dom::html::element_internals::ElementInternals>,
    crate::error::build_error::BuildError,
  >;
  /// `self.click()` (lib.dom.d.ts line 17867).
  fn click(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_void::TsVoid>,
    crate::error::build_error::BuildError,
  >;
  /// `self.hidePopover()` (lib.dom.d.ts line 17873).
  fn hide_popover(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_void::TsVoid>,
    crate::error::build_error::BuildError,
  >;
  /// `self.showPopover(options?)` (lib.dom.d.ts line 17879).
  fn show_popover<
    O0: crate::rust::optional_arg::OptionalArg<
        's,
        crate::rust::dom::core::show_popover_options::ShowPopoverOptions,
      >,
  >(
    &self,
    options: O0,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_void::TsVoid>,
    crate::error::build_error::BuildError,
  >;
  /// `self.togglePopover()` (lib.dom.d.ts line 17885); it does not take `options?` yet.
  fn toggle_popover(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_boolean::TsBoolean>,
    crate::error::build_error::BuildError,
  >;
}

impl<'s, I: crate::rust::extends::Extends<crate::rust::html_element::HtmlElement>>
  HtmlElementMembers<'s> for crate::rust::ex::Ex<'s, I>
{
  fn access_key(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_string::TsString>,
    crate::error::build_error::BuildError,
  > {
    self.read_member("accessKey")
  }
  fn set_access_key<
    R: crate::rust::ty::Ty,
    At: crate::rust::place::Place,
    V: crate::rust::assignable::Assignable<crate::rust::ts_string::TsString>,
  >(
    &self,
    block: &mut crate::rust::block::Block<'s, '_, R, At>,
    value: &crate::rust::ex::Ex<'s, V>,
  ) -> std::result::Result<(), crate::error::build_error::BuildError> {
    block.assign_member(self, "accessKey", value)
  }
  fn access_key_label(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_string::TsString>,
    crate::error::build_error::BuildError,
  > {
    self.read_member("accessKeyLabel")
  }
  fn autocapitalize(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_string::TsString>,
    crate::error::build_error::BuildError,
  > {
    self.read_member("autocapitalize")
  }
  fn set_autocapitalize<
    R: crate::rust::ty::Ty,
    At: crate::rust::place::Place,
    V: crate::rust::assignable::Assignable<crate::rust::ts_string::TsString>,
  >(
    &self,
    block: &mut crate::rust::block::Block<'s, '_, R, At>,
    value: &crate::rust::ex::Ex<'s, V>,
  ) -> std::result::Result<(), crate::error::build_error::BuildError> {
    block.assign_member(self, "autocapitalize", value)
  }
  fn autocorrect(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_boolean::TsBoolean>,
    crate::error::build_error::BuildError,
  > {
    self.read_member("autocorrect")
  }
  fn set_autocorrect<
    R: crate::rust::ty::Ty,
    At: crate::rust::place::Place,
    V: crate::rust::assignable::Assignable<crate::rust::ts_boolean::TsBoolean>,
  >(
    &self,
    block: &mut crate::rust::block::Block<'s, '_, R, At>,
    value: &crate::rust::ex::Ex<'s, V>,
  ) -> std::result::Result<(), crate::error::build_error::BuildError> {
    block.assign_member(self, "autocorrect", value)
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
  fn draggable(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_boolean::TsBoolean>,
    crate::error::build_error::BuildError,
  > {
    self.read_member("draggable")
  }
  fn set_draggable<
    R: crate::rust::ty::Ty,
    At: crate::rust::place::Place,
    V: crate::rust::assignable::Assignable<crate::rust::ts_boolean::TsBoolean>,
  >(
    &self,
    block: &mut crate::rust::block::Block<'s, '_, R, At>,
    value: &crate::rust::ex::Ex<'s, V>,
  ) -> std::result::Result<(), crate::error::build_error::BuildError> {
    block.assign_member(self, "draggable", value)
  }
  fn set_hidden<
    R: crate::rust::ty::Ty,
    At: crate::rust::place::Place,
    V: crate::rust::assignable::Assignable<crate::rust::ts_boolean::TsBoolean>,
  >(
    &self,
    block: &mut crate::rust::block::Block<'s, '_, R, At>,
    value: &crate::rust::ex::Ex<'s, V>,
  ) -> std::result::Result<(), crate::error::build_error::BuildError> {
    block.assign_member(self, "hidden", value)
  }
  fn inert(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_boolean::TsBoolean>,
    crate::error::build_error::BuildError,
  > {
    self.read_member("inert")
  }
  fn set_inert<
    R: crate::rust::ty::Ty,
    At: crate::rust::place::Place,
    V: crate::rust::assignable::Assignable<crate::rust::ts_boolean::TsBoolean>,
  >(
    &self,
    block: &mut crate::rust::block::Block<'s, '_, R, At>,
    value: &crate::rust::ex::Ex<'s, V>,
  ) -> std::result::Result<(), crate::error::build_error::BuildError> {
    block.assign_member(self, "inert", value)
  }
  fn inner_text(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_string::TsString>,
    crate::error::build_error::BuildError,
  > {
    self.read_member("innerText")
  }
  fn lang(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_string::TsString>,
    crate::error::build_error::BuildError,
  > {
    self.read_member("lang")
  }
  fn set_lang<
    R: crate::rust::ty::Ty,
    At: crate::rust::place::Place,
    V: crate::rust::assignable::Assignable<crate::rust::ts_string::TsString>,
  >(
    &self,
    block: &mut crate::rust::block::Block<'s, '_, R, At>,
    value: &crate::rust::ex::Ex<'s, V>,
  ) -> std::result::Result<(), crate::error::build_error::BuildError> {
    block.assign_member(self, "lang", value)
  }
  fn offset_height(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_number::TsNumber>,
    crate::error::build_error::BuildError,
  > {
    self.read_member("offsetHeight")
  }
  fn offset_left(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_number::TsNumber>,
    crate::error::build_error::BuildError,
  > {
    self.read_member("offsetLeft")
  }
  fn offset_parent(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::nullable::Nullable<crate::rust::element::Element>>,
    crate::error::build_error::BuildError,
  > {
    self.read_member("offsetParent")
  }
  fn offset_top(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_number::TsNumber>,
    crate::error::build_error::BuildError,
  > {
    self.read_member("offsetTop")
  }
  fn offset_width(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_number::TsNumber>,
    crate::error::build_error::BuildError,
  > {
    self.read_member("offsetWidth")
  }
  fn outer_text(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_string::TsString>,
    crate::error::build_error::BuildError,
  > {
    self.read_member("outerText")
  }
  fn popover(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::nullable::Nullable<crate::rust::ts_string::TsString>>,
    crate::error::build_error::BuildError,
  > {
    self.read_member("popover")
  }
  fn set_popover<
    R: crate::rust::ty::Ty,
    At: crate::rust::place::Place,
    V: crate::rust::assignable::Assignable<
        crate::rust::nullable::Nullable<crate::rust::ts_string::TsString>,
      >,
  >(
    &self,
    block: &mut crate::rust::block::Block<'s, '_, R, At>,
    value: &crate::rust::ex::Ex<'s, V>,
  ) -> std::result::Result<(), crate::error::build_error::BuildError> {
    block.assign_member(self, "popover", value)
  }
  fn spellcheck(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_boolean::TsBoolean>,
    crate::error::build_error::BuildError,
  > {
    self.read_member("spellcheck")
  }
  fn set_spellcheck<
    R: crate::rust::ty::Ty,
    At: crate::rust::place::Place,
    V: crate::rust::assignable::Assignable<crate::rust::ts_boolean::TsBoolean>,
  >(
    &self,
    block: &mut crate::rust::block::Block<'s, '_, R, At>,
    value: &crate::rust::ex::Ex<'s, V>,
  ) -> std::result::Result<(), crate::error::build_error::BuildError> {
    block.assign_member(self, "spellcheck", value)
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
  fn translate(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_boolean::TsBoolean>,
    crate::error::build_error::BuildError,
  > {
    self.read_member("translate")
  }
  fn set_translate<
    R: crate::rust::ty::Ty,
    At: crate::rust::place::Place,
    V: crate::rust::assignable::Assignable<crate::rust::ts_boolean::TsBoolean>,
  >(
    &self,
    block: &mut crate::rust::block::Block<'s, '_, R, At>,
    value: &crate::rust::ex::Ex<'s, V>,
  ) -> std::result::Result<(), crate::error::build_error::BuildError> {
    block.assign_member(self, "translate", value)
  }
  fn writing_suggestions(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_string::TsString>,
    crate::error::build_error::BuildError,
  > {
    self.read_member("writingSuggestions")
  }
  fn set_writing_suggestions<
    R: crate::rust::ty::Ty,
    At: crate::rust::place::Place,
    V: crate::rust::assignable::Assignable<crate::rust::ts_string::TsString>,
  >(
    &self,
    block: &mut crate::rust::block::Block<'s, '_, R, At>,
    value: &crate::rust::ex::Ex<'s, V>,
  ) -> std::result::Result<(), crate::error::build_error::BuildError> {
    block.assign_member(self, "writingSuggestions", value)
  }
  #[cfg(feature = "dom-html")]
  fn attach_internals(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::dom::html::element_internals::ElementInternals>,
    crate::error::build_error::BuildError,
  > {
    self.call_method("attachInternals", std::vec::Vec::new(), &[])
  }
  fn click(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_void::TsVoid>,
    crate::error::build_error::BuildError,
  > {
    self.call_method("click", std::vec::Vec::new(), &[])
  }
  fn hide_popover(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_void::TsVoid>,
    crate::error::build_error::BuildError,
  > {
    self.call_method("hidePopover", std::vec::Vec::new(), &[])
  }
  fn show_popover<
    O0: crate::rust::optional_arg::OptionalArg<
        's,
        crate::rust::dom::core::show_popover_options::ShowPopoverOptions,
      >,
  >(
    &self,
    options: O0,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_void::TsVoid>,
    crate::error::build_error::BuildError,
  > {
    self.call_trailing(
      "showPopover",
      std::vec::Vec::new(),
      &[],
      [crate::rust::optional_parts::OptionalParts::parts(options)],
    )
  }
  fn toggle_popover(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_boolean::TsBoolean>,
    crate::error::build_error::BuildError,
  > {
    self.call_method("togglePopover", std::vec::Vec::new(), &[])
  }
}

impl crate::rust::listen_target::ListenTarget for crate::rust::html_element::HtmlElement {
  type Map = crate::rust::dom::core::html_element_event_map::HtmlElementEventMap;
}
