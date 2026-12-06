//! Construct a detached, labelled native button.
//!
//! Revision History
//! - 2026-12-03T21:35:39Z @AI(typewright-v1 accessible construction, on the owner's ruling "Right after the model (Recommended)"): Require a nonblank label when constructing a native button.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

impl<'s, 'b, R: crate::rust::ty::Ty, At: crate::rust::has::Has<crate::rust::dom::Dom>>
  crate::rust::block::Block<'s, 'b, R, At>
{
  /// Create a native button, set its type, and supply its visible name before returning the handle.
  ///
  /// ```compile_fail,E0308
  /// fn invalid<'s>(b:&mut typewright::rust::block::Block<'s,'_,typewright::rust::ts_void::TsVoid,typewright::rust::in_page::InPage>) {
  ///   let _ = b.named_button("save", "");
  /// }
  /// ```
  pub fn named_button(
    &mut self,
    name: &(impl crate::rust::binding_name::BindingName + ?Sized),
    label: &crate::rust::button_label::ButtonLabel,
  ) -> Result<
    crate::rust::var::Var<'s, crate::rust::dom::html::html_button_element::HtmlButtonElement>,
    crate::error::build_error::BuildError,
  > {
    let node = crate::rust::dom::core::document::DocumentMembers::create_element(
      &*self.document(),
      crate::rust::dom::tags::ButtonTag,
    )?;
    let button = self.constant(name, &node)?;
    let button_type = button.call_method::<crate::rust::ts_void::TsVoid>(
      "setAttribute",
      vec![
        crate::domain::ts_module::expr::Expr::string("type"),
        crate::domain::ts_module::expr::Expr::string("button"),
      ],
      &[],
    )?;
    self.run(&button_type)?;
    button.set_text_content(self, &self.string(label.text()))?;
    Ok(button)
  }
}
