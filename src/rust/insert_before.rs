//! `Block::insert_before`: the content-model door for `insertBefore` (the owner's ruling "Typed content model
//! (Recommended)", and the extension page's request for `insertBefore`).
//!
//! The raw `Node.insertBefore` stays excluded from the generated surface (`dom-gen/exclusions.toml`): it puts any
//! node into any parent, a script element included. This door takes a parent whose `ContentModel` admits the node
//! (`Admits<N>`, the bound of `append_text` and the typed range), so a node no model admits, an element among them,
//! and a parent with no model or a `RawText` one, do not compile. The reference is a node of the same admitted type,
//! or none: none appends at the end. Like the typed range, each operand is evaluated once, in order, into a
//! temporary, and the insertion runs only while the reference's `parentNode` is still the parent, by identity; a
//! reference moved elsewhere skips the insertion, where `insertBefore` would throw.
//!
//! Revision History
//! - 2026-12-05T02:28:10Z @AI(typewright-v1 14-stc-consumer, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"; and "Typed content model (Recommended)"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

impl<'s, R: crate::rust::ty::Ty, At: crate::rust::has::Has<crate::rust::dom::Dom>>
  crate::rust::block::Block<'s, '_, R, At>
{
  /// `parent.insertBefore(node, reference)`, run only while `reference` is still a child of `parent`;
  /// `parent.insertBefore(node, null)`, which appends, when `reference` is `None`.
  ///
  /// # Errors
  ///
  /// `OutOfScope` when an operand reads a declaration whose block has closed.
  pub fn insert_before<E, N>(
    &mut self,
    parent: &crate::rust::ex::Ex<'s, E>,
    node: &crate::rust::ex::Ex<'s, N>,
    reference: std::option::Option<&crate::rust::ex::Ex<'s, N>>,
  ) -> std::result::Result<(), crate::error::build_error::BuildError>
  where
    E: crate::rust::content_model::ContentModel,
    E::Model: crate::rust::admits::Admits<N>,
    N: crate::rust::ty::Ty,
  {
    let parent = self.insertion_operand(parent)?;
    let node = self.insertion_operand(node)?;
    match reference {
      std::option::Option::Some(reference) => {
        let reference = self.insertion_operand(reference)?;
        let holder = reference.read_member::<crate::rust::unknown::Unknown>("parentNode")?;
        let still = crate::rust::ex::Ex::<crate::rust::ts_boolean::TsBoolean>::from_parts(
          crate::domain::ts_module::expr::Expr::binary(
            crate::domain::ts_module::binary_op::BinaryOp::StrictEquals,
            holder.expr().clone(),
            parent.expr().clone(),
          ),
          [holder.refs(), parent.refs()].concat(),
        );
        self.if_(&still, |inner| {
          inner.run(&parent.call_method::<crate::rust::ts_void::TsVoid>(
            crate::domain::ts_module::host_member::INSERT_BEFORE,
            std::vec![node.expr().clone(), reference.expr().clone()],
            &[node.refs(), reference.refs()].concat(),
          )?)
        })
      }
      std::option::Option::None => self.run(&parent.call_method::<crate::rust::ts_void::TsVoid>(
        crate::domain::ts_module::host_member::INSERT_BEFORE,
        std::vec![
          node.expr().clone(),
          crate::domain::ts_module::expr::Expr::null()
        ],
        node.refs(),
      )?),
    }
  }

  /// Evaluate an operand once, before the insertion reads it.
  fn insertion_operand<T: crate::rust::ty::Ty>(
    &mut self,
    value: &crate::rust::ex::Ex<'s, T>,
  ) -> std::result::Result<crate::rust::var::Var<'s, T>, crate::error::build_error::BuildError> {
    self.scope.check(value.refs())?;
    let (name, id) = self
      .scope
      .declare_resolved(self.scope.range_temporary().into())?;
    self.push(
      crate::domain::ts_module::stmt::Stmt::Const {
        binding: crate::domain::ts_module::binding::Binding::inferred(name.clone(), T::ts_type()),
        init: value.expr().clone(),
      },
      value.refs(),
    )?;
    std::result::Result::Ok(crate::rust::var::Var::declared(name, id))
  }
}
