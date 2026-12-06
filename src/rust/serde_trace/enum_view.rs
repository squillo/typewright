//! Match checked enum payloads inside their narrowing scope.
//!
//! Revision History
//! - 2026-12-03T23:19:02Z @AI(typewright-v1 G7 DEC, on the owner's instruction to build the recommended options ("get to work on the obvious")): Match checked enum payloads inside their narrowing scope.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The Rust view of one checked external tag. Each field read is checked against serde's trace.
pub trait EnumView: crate::rust::serde_trace::schema::Schema {
  /// A variant's typed payload inside the branch that proved its tag.
  type Variant<'s>;

  /// Build the view for a variant at its declaration position.
  #[doc(hidden)]
  fn variant<'s>(
    index: usize,
    fields: &mut crate::rust::serde_trace::field_reads::FieldReads<'s>,
  ) -> Option<Result<Self::Variant<'s>, crate::error::build_error::BuildError>>;
}

impl<'s, E: EnumView> crate::rust::var::Var<'s, crate::rust::serde_trace::data::Data<E>> {
  /// Emit a guarded branch for each variant. The callback matches the Rust view exhaustively.
  pub fn match_variants<R: crate::rust::ty::Ty, P: crate::rust::place::Place>(
    &self,
    block: &mut crate::rust::block::Block<'s, '_, R, P>,
    mut branch: impl FnMut(
      &mut crate::rust::block::Block<'s, '_, R, P>,
      E::Variant<'s>,
    ) -> Result<(), crate::error::build_error::BuildError>,
  ) -> Result<(), crate::error::build_error::BuildError> {
    type D = crate::domain::data_model::data_variant::DataVariant;
    type X = crate::domain::ts_module::expr::Expr;
    type Op = crate::domain::ts_module::binary_op::BinaryOp;
    let rust = std::any::type_name::<E>();
    let mismatch = || crate::error::build_error::BuildError::Data {
      rust: rust.into(),
      reason: "enum view disagrees with its serde declaration".into(),
    };
    let root = crate::rust::serde_trace::data::Data::<E>::type_name()?;
    let decl = crate::rust::serde_trace::data::Data::<E>::declarations()?
      .into_iter()
      .find(|decl| decl.name == root)
      .ok_or_else(mismatch)?;
    let crate::domain::data_model::data_shape::DataShape::Enum(variants) = decl.shape else {
      return Err(mismatch());
    };
    for (index, variant) in variants.into_iter().enumerate() {
      let value = self.expr();
      let tag = X::string(variant.wire());
      let test = match &variant {
        D::Unit(_) => X::binary(Op::StrictEquals, value.clone(), tag),
        D::Newtype(member, _) | D::Struct(member, _) => X::binary(
          Op::And,
          X::binary(
            Op::StrictEquals,
            X::type_of(value.clone()),
            X::string("object"),
          ),
          X::binary(
            Op::And,
            X::method_call(
              X::ident(block.scope.object_ref().name().clone()),
              crate::domain::ts_module::member_name::MemberName::fixed("hasOwn"),
              vec![value.clone(), tag.clone()],
            ),
            X::binary(
              Op::And,
              X::binary(Op::In, tag, value.clone()),
              // Object's inherited methods also appear in TypeScript's structural types.
              X::binary(
                Op::StrictNotEquals,
                X::type_of(X::member(value.clone(), member.clone())),
                X::string("function"),
              ),
            ),
          ),
        ),
      };
      let test = crate::rust::ex::Ex::from_parts(test, self.refs().to_vec());
      block.if_(&test, |inner| {
        let (object, fields) = match variant {
          D::Unit(_) => (value.clone(), vec![]),
          D::Newtype(tag, ty) => (
            value.clone(),
            vec![crate::domain::data_model::data_field::DataField::new(
              tag, ty,
            )],
          ),
          D::Struct(tag, fields) => (X::member(value.clone(), tag), fields),
        };
        let alias = crate::rust::decl_ref::DeclRef::new(inner.scope.alias(), self.name().clone());
        let mut reads = crate::rust::serde_trace::field_reads::FieldReads::over(
          object,
          vec![alias],
          rust,
          fields,
        );
        let view = E::variant(index, &mut reads).ok_or_else(mismatch)??;
        reads.finish()?;
        branch(inner, view)
      })?;
    }
    Ok(())
  }
}

impl<T: crate::rust::serde_trace::wire::Wire, E: crate::rust::serde_trace::wire::Wire>
  crate::rust::serde_trace::schema::Schema for Result<T, E>
{
  fn trace_fields(
    trace: crate::rust::serde_trace::data_trace::DataTrace,
  ) -> Result<
    crate::rust::serde_trace::data_trace::DataTrace,
    crate::error::serde_trace_error::SerdeTraceError,
  > {
    E::trace_nested(T::trace_nested(trace)?)
  }
}

impl<T: crate::rust::serde_trace::wire::Wire, E: crate::rust::serde_trace::wire::Wire> EnumView
  for Result<T, E>
{
  type Variant<'s> = Result<crate::rust::ex::Ex<'s, T::Marker>, crate::rust::ex::Ex<'s, E::Marker>>;
  fn variant<'s>(
    index: usize,
    fields: &mut crate::rust::serde_trace::field_reads::FieldReads<'s>,
  ) -> Option<Result<Self::Variant<'s>, crate::error::build_error::BuildError>> {
    match index {
      0 => Some(fields.next_field::<T>().map(Ok)),
      1 => Some(fields.next_field::<E>().map(Err)),
      _ => None,
    }
  }
}
