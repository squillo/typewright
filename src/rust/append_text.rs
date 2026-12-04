//! Append a fresh text node to a text-bearing element.
//!
//! Revision History
//! - 2026-12-03T21:03:33Z @AI(PRD-875-EXT G10, on Scott's ruling "Right after the model (Recommended)"): Append only text admitted by the receiver.

impl<'s, E: crate::rust::content_model::ContentModel> crate::rust::ex::Ex<'s, E>
where
  E::Model: crate::rust::admits::Admits<crate::rust::dom::core::text::Text>,
{
  /// Append one fresh Text node. The receiver determines whether text is admitted.
  pub fn append_text<R: crate::rust::ty::Ty, At: crate::rust::has::Has<crate::rust::dom::Dom>>(
    &self,
    b: &mut crate::rust::block::Block<'s, '_, R, At>,
    text: &crate::rust::ex::Ex<'s, crate::rust::ts_string::TsString>,
  ) -> Result<(), crate::error::build_error::BuildError> {
    let node =
      crate::rust::dom::core::document::DocumentMembers::create_text_node(&*b.document(), text)?;
    let call = self.call_method::<crate::rust::dom::core::text::Text>(
      "appendChild",
      vec![node.expr().clone()],
      node.refs(),
    )?;
    b.run(&call)
  }
}
