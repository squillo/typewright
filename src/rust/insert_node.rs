//! `Block::insert_node_before` and `Block::insert_node_at_end`: the content-model doors that put a text node, or an
//! element the script built from the closed `Insertable` list, into a parent (the owner's ruling "Typed content model
//! (Recommended)", and the extension page's request for element insertion).
//!
//! The raw `Node.insertBefore` stays excluded from the generated surface (`dom-gen/exclusions.toml`). These doors take a
//! parent whose `ContentModel` admits the node (`AdmitsChild<N>`): a script, an iframe or any element off the list, an
//! element found in the page, and a parent with no model or a `RawText` one, do not compile. The reference is any
//! child node, or a nullable one (`ChildReference`). Each operand is evaluated once, in order, into a temporary, and
//! the insertion runs only while the reference's `parentNode` is still the parent, by identity, or the reference is
//! `null`, which appends; a reference moved elsewhere skips the insertion, where `insertBefore` would throw.
//!
//! Revision History
//! - 2026-12-05T04:10:10Z @AI(typewright-v1 15-r3-elements, on the owner's ruling "Typed content model (Recommended)" and the consumer's request for element insertion): NEW.
//! - 2026-12-05T14:54:13Z @AI(typewright-v1 17-r3-tag, on the owner's ruling "Typed content model (Recommended)" and the consumer's request for a found section parent): the parent is any `ParentModel`: a `ContentModel` marker, or a `Tagged` element of a `FlowTag`.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-24T17:58:30Z @AI(typewright-v1 0.2.0 Phase D door, on the owner's ruling "Opaque output (Recommended)"): a `Script` constructor returns a `Program`, so this file reads one (a test that still needs the body model reads it through the transitional `module()`).

impl<'s, R: crate::rust::ty::Ty, At: crate::rust::has::Has<crate::rust::dom::Dom>>
  crate::rust::block::Block<'s, '_, R, At>
{
  /// `parent.insertBefore(node, reference)`, run only while `reference` is still a child of `parent`, or is `null`
  /// when its type is nullable.
  ///
  /// # Errors
  ///
  /// `OutOfScope` when an operand reads a declaration whose block has closed.
  pub fn insert_node_before<E, N, F>(
    &mut self,
    parent: &crate::rust::ex::Ex<'s, E>,
    node: &crate::rust::ex::Ex<'s, N>,
    reference: &crate::rust::ex::Ex<'s, F>,
  ) -> std::result::Result<(), crate::error::build_error::BuildError>
  where
    E: crate::rust::parent_model::ParentModel,
    E::Model: crate::rust::admits_child::AdmitsChild<N>,
    N: crate::rust::ty::Ty,
    F: crate::rust::child_reference::ChildReference,
  {
    let parent = self.node_operand(parent)?;
    let node = self.node_operand(node)?;
    let reference = self.node_operand(reference)?;
    let holder = reference.read_member::<crate::rust::unknown::Unknown>("parentNode")?;
    let mut still = crate::domain::ts_module::expr::Expr::binary(
      crate::domain::ts_module::binary_op::BinaryOp::StrictEquals,
      holder.expr().clone(),
      parent.expr().clone(),
    );
    if F::NULLABLE {
      still = crate::domain::ts_module::expr::Expr::binary(
        crate::domain::ts_module::binary_op::BinaryOp::Or,
        crate::domain::ts_module::expr::Expr::binary(
          crate::domain::ts_module::binary_op::BinaryOp::StrictEquals,
          reference.expr().clone(),
          crate::domain::ts_module::expr::Expr::null(),
        ),
        still,
      );
    }
    let still = crate::rust::ex::Ex::<crate::rust::ts_boolean::TsBoolean>::from_parts(
      still,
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

  /// `parent.insertBefore(node, null)`: `node` appended as the parent's last child.
  ///
  /// # Errors
  ///
  /// `OutOfScope` when an operand reads a declaration whose block has closed.
  pub fn insert_node_at_end<E, N>(
    &mut self,
    parent: &crate::rust::ex::Ex<'s, E>,
    node: &crate::rust::ex::Ex<'s, N>,
  ) -> std::result::Result<(), crate::error::build_error::BuildError>
  where
    E: crate::rust::parent_model::ParentModel,
    E::Model: crate::rust::admits_child::AdmitsChild<N>,
    N: crate::rust::ty::Ty,
  {
    let parent = self.node_operand(parent)?;
    let node = self.node_operand(node)?;
    self.run(&parent.call_method::<crate::rust::ts_void::TsVoid>(
      crate::domain::ts_module::host_member::INSERT_BEFORE,
      std::vec![
        node.expr().clone(),
        crate::domain::ts_module::expr::Expr::null()
      ],
      node.refs(),
    )?)
  }

  /// Evaluate an operand once, before the insertion reads it.
  fn node_operand<T: crate::rust::ty::Ty>(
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

#[cfg(test)]
mod tests {
  #[test]
  #[cfg(feature = "dom-html")]
  fn a_non_null_reference_is_checked_by_its_parent_alone_and_appending_has_no_check() {
    // Test: a built span inserted before another built span, a non-null reference, prints the guard
    // `reference.parentNode === parent` with no `null` arm, and `insert_node_at_end` prints `insertBefore(node, null)`.
    // Justification: only a nullable reference may be `null`; a non-null one must still be a child of the parent.
    let module = crate::rust::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::DoubleQuote,
      |b| {
        let row = b.build_element("row", crate::rust::dom::tags::DivTag)?;
        let first = b.build_element("first", crate::rust::dom::tags::SpanTag)?;
        b.insert_node_at_end(&row.element(), &first)?;
        let second = b.build_element("second", crate::rust::dom::tags::SpanTag)?;
        b.insert_node_before(&row.element(), &second, &first)
      },
    );
    let module = match module {
      std::result::Result::Ok(module) => module,
      std::result::Result::Err(error) => std::panic!("{error:?}"),
    };
    let artifact = crate::domain::compile_native::compile_native(module.module());
    std::assert!(
      artifact.js().contains(
        "  typewright$range9.insertBefore(typewright$range10, null);\n  const second = document.createElement(\"span\");\n  const typewright$range12 = row;\n  const typewright$range13 = second;\n  const typewright$range14 = first;\n  if (typewright$range14.parentNode === typewright$range12) {\n    typewright$range12.insertBefore(typewright$range13, typewright$range14);\n  }\n"
      ),
      "{}",
      artifact.js()
    );
  }
}
