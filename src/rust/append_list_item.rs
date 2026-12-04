//! Append a newly constructed list item to a checked unordered list.
//!
//! Revision History
//! - 2026-12-03T21:11:21Z @AI(PRD-875-EXT G10, on Scott's ruling "Right after the model (Recommended)"): Construct a list item containing text before insertion.
//! - 2026-12-03T23:16:00Z @AI(PRD-875-EXT 06, on Scott's ruling "Approve, retire old later (Recommended)"): Take the checked list as a Block helper argument.

impl<'s, 'b, R: crate::rust::ty::Ty, At: crate::rust::has::Has<crate::rust::dom::Dom>>
  crate::rust::block::Block<'s, 'b, R, At>
{
  /// Append a fresh li containing the supplied text. Its subtree is complete before attachment.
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
