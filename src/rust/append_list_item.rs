//! Append a newly constructed list item to a checked unordered list.
//!
//! Revision History
//! - 2026-12-04T00:59:32Z @AI(typewright-v1 G10, on the owner's ruling "Fresh text, built subtrees (Recommended)"): Check that a row cannot be the list parent or the list item text.
//! - 2026-12-03T21:11:21Z @AI(typewright-v1 G10, on the owner's ruling "Right after the model (Recommended)"): Construct a list item containing text before insertion.
//! - 2026-12-03T23:16:00Z @AI(typewright-v1 06, on the owner's ruling "Approve, retire old later (Recommended)"): Take the checked list as a Block helper argument.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

impl<'s, 'b, R: crate::rust::ty::Ty, At: crate::rust::has::Has<crate::rust::dom::Dom>>
  crate::rust::block::Block<'s, 'b, R, At>
{
  /// Append a fresh li containing the supplied text. Its subtree is complete before attachment.
  ///
  /// ```compile_fail,E0308
  /// fn row_is_not_list_item_text<'s>(
  ///   b: &mut typewright::rust::block::Block<'s, '_, typewright::rust::ts_void::TsVoid, typewright::rust::in_page::InPage>,
  ///   list: &typewright::rust::ex::Ex<'s, typewright::rust::dom::html::htmlu_list_element::HtmluListElement>,
  ///   row: &typewright::rust::ex::Ex<'s, typewright::rust::dom::html::html_table_row_element::HtmlTableRowElement>,
  /// ) {
  ///   let _ = b.append_list_item(list, "entry", row);
  /// }
  /// ```
  ///
  /// ```compile_fail,E0308
  /// fn a_row_cannot_receive_a_list_item<'s>(
  ///   b: &mut typewright::rust::block::Block<'s, '_, typewright::rust::ts_void::TsVoid, typewright::rust::in_page::InPage>,
  ///   row: &typewright::rust::ex::Ex<'s, typewright::rust::dom::html::html_table_row_element::HtmlTableRowElement>,
  /// ) {
  ///   let _ = b.append_list_item(row, "entry", &b.string("text"));
  /// }
  /// ```
  pub fn append_list_item(
    &mut self,
    list: &crate::rust::ex::Ex<'s, crate::rust::dom::html::htmlu_list_element::HtmluListElement>,
    name: &(impl crate::rust::binding_name::BindingName + ?Sized),
    text: &crate::rust::ex::Ex<'s, crate::rust::ts_string::TsString>,
  ) -> Result<(), crate::error::build_error::BuildError> {
    self.scope.check(list.refs())?;
    self.scope.check(text.refs())?;
    let item = crate::rust::dom::core::document::DocumentMembers::create_element(
      &*self.document(),
      crate::rust::dom::tags::LiTag,
    )?;
    let item = self.constant(name, &item)?;
    item.set_text_content(self, text)?;
    let call = list.call_method::<crate::rust::dom::html::htmlli_element::HtmlliElement>(
      "appendChild",
      vec![item.expr().clone()],
      item.refs(),
    )?;
    self.run(&call)
  }
}
