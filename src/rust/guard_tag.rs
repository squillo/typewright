//! `Block::guard_tag`: a found element checked to be an `HTMLElement` of one tag.
//!
//! Revision History
//! - 2026-12-05T14:54:13Z @AI(PRD-875-EXT 17-r3-tag, on Scott's ruling "Typed content model (Recommended)" and the consumer's request for a found section parent): NEW.

impl<'s, At: crate::rust::has::Has<crate::rust::dom::Dom>>
  crate::rust::block::Block<'s, '_, crate::rust::ts_void::TsVoid, At>
{
  /// `if (!(subject instanceof HTMLElement)) { return; }` and `if (subject.localName !== "tag") { return; }`,
  /// then `subject` as a `Tagged<K>`, valid in this block only. It degrades as `guard_instance_of` does: a value
  /// of another class or another tag returns from the block.
  ///
  /// # Errors
  ///
  /// `Redeclared` while the script holds `HTMLElement`; `OutOfScope` when `subject` reads a closed declaration.
  pub fn guard_tag<P, K>(
    &mut self,
    subject: &crate::rust::var::Var<'s, crate::rust::nullable::Nullable<P>>,
  ) -> std::result::Result<
    crate::rust::var::Var<'s, crate::rust::tagged::Tagged<K>>,
    crate::error::build_error::BuildError,
  >
  where
    P: crate::rust::non_null::NonNull,
    crate::rust::html_element::HtmlElement: crate::rust::extends::Extends<P>,
    K: crate::rust::tag_name::TagName + 'static,
  {
    let element = self.guard_instance_of::<P, crate::rust::html_element::HtmlElement>(subject)?;
    let local = element.read_member::<crate::rust::ts_string::TsString>("localName")?;
    self.push_early_return(
      crate::domain::ts_module::expr::Expr::binary(
        crate::domain::ts_module::binary_op::BinaryOp::StrictNotEquals,
        local.expr().clone(),
        crate::domain::ts_module::expr::Expr::string(K::NAME),
      ),
      element.refs(),
    )?;
    let alias = self.scope.alias();
    std::result::Result::Ok(crate::rust::var::Var::declared(
      element.name().clone(),
      alias,
    ))
  }
}
