//! `Block::build_element`: `const name = document.createElement(tag);`, typed as a `Made` element.
//!
//! Revision History
//! - 2026-12-05T04:10:10Z @AI(PRD-875-EXT 15-r3-elements, on Scott's ruling "Typed content model (Recommended)" and the consumer's request for element insertion): NEW.

impl<'s, R: crate::rust::ty::Ty, At: crate::rust::has::Has<crate::rust::dom::Dom>>
  crate::rust::block::Block<'s, '_, R, At>
{
  /// `const name = document.createElement(tag);`: a new, empty element of the tag's marker, held as a `Made`
  /// element so the insertion doors admit it when its marker is `Insertable`.
  ///
  /// # Errors
  ///
  /// `Redeclared` when `name` is taken.
  pub fn build_element<
    K: crate::rust::tag_in::TagIn<
        crate::rust::dom::core::html_element_tag_name_map::HtmlElementTagNameMap,
      >,
  >(
    &mut self,
    name: &(impl crate::rust::binding_name::BindingName + ?Sized),
    tag: K,
  ) -> std::result::Result<
    crate::rust::var::Var<
      's,
      crate::rust::made::Made<
        <K as crate::rust::tag_in::TagIn<
          crate::rust::dom::core::html_element_tag_name_map::HtmlElementTagNameMap,
        >>::Element,
      >,
    >,
    crate::error::build_error::BuildError,
  > {
    let made =
      crate::rust::dom::core::document::DocumentMembers::create_element(&*self.document(), tag)?;
    let built = crate::rust::ex::Ex::from_parts(made.expr().clone(), made.refs().to_vec());
    self.constant(name, &built)
  }
}
