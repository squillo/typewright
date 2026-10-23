//! `Ex<'s, T>`: an expression of TypeScript type `T`, in script `'s`.
//!
//! The type parameter is a phantom: the value is a body-model `Expr` plus the declarations it reads.
//! The only way to make an `Ex` is a typed builder in this crate (the constructor is crate-private),
//! and every public builder carries a typing rule in its signature, so an ill-typed expression has
//! no constructor to call. The brand `'s` is invariant and fresh per script (`Script::iife`'s
//! closure is higher-ranked over it), so a handle from one script cannot be used in another.
//!
//! Revision History
//! - 2026-10-22T14:50:00Z @AI(PRD-875-EXT TW-3): NEW. Equality, member read and method call; the
//!   per-interface members live beside each interface marker.

/// An expression of TypeScript type `T`.
pub struct Ex<'s, T: crate::domain::typed::ty::Ty> {
  expr: crate::domain::ts_module::expr::Expr,
  refs: std::vec::Vec<crate::domain::typed::decl_ref::DeclRef>,
  brand: std::marker::PhantomData<fn(&'s ()) -> &'s ()>,
  kind: std::marker::PhantomData<fn(T) -> T>,
}

impl<'s, T: crate::domain::typed::ty::Ty> Ex<'s, T> {
  /// An expression from its parts; only the typed builders call this.
  pub(crate) fn from_parts(
    expr: crate::domain::ts_module::expr::Expr,
    refs: std::vec::Vec<crate::domain::typed::decl_ref::DeclRef>,
  ) -> Ex<'s, T> {
    Ex {
      expr,
      refs,
      brand: std::marker::PhantomData,
      kind: std::marker::PhantomData,
    }
  }

  /// The body-model expression this value builds.
  pub fn expr(&self) -> &crate::domain::ts_module::expr::Expr {
    &self.expr
  }

  /// The declarations this expression reads.
  pub(crate) fn refs(&self) -> &[crate::domain::typed::decl_ref::DeclRef] {
    &self.refs
  }

  /// `self === other`, for two expressions of the SAME type.
  pub fn strict_eq(
    &self,
    other: &Ex<'s, T>,
  ) -> Ex<'s, crate::domain::typed::ts_boolean::TsBoolean> {
    self.compare(
      crate::domain::ts_module::binary_op::BinaryOp::StrictEquals,
      other,
    )
  }

  /// `self !== other`, for two expressions of the SAME type.
  pub fn strict_ne(
    &self,
    other: &Ex<'s, T>,
  ) -> Ex<'s, crate::domain::typed::ts_boolean::TsBoolean> {
    self.compare(
      crate::domain::ts_module::binary_op::BinaryOp::StrictNotEquals,
      other,
    )
  }

  /// A comparison of `self` with `other` under `op`.
  fn compare(
    &self,
    op: crate::domain::ts_module::binary_op::BinaryOp,
    other: &Ex<'s, T>,
  ) -> Ex<'s, crate::domain::typed::ts_boolean::TsBoolean> {
    Ex::from_parts(
      crate::domain::ts_module::expr::Expr::binary(op, self.expr.clone(), other.expr.clone()),
      [self.refs(), other.refs()].concat(),
    )
  }

  /// `self.property`, typed `U`; only the interface members call this.
  pub(crate) fn read_member<U: crate::domain::typed::ty::Ty>(
    &self,
    property: &str,
  ) -> std::result::Result<Ex<'s, U>, crate::error::build_error::BuildError> {
    let member = crate::domain::ts_module::member_name::MemberName::new(property)?;
    std::result::Result::Ok(Ex::from_parts(
      crate::domain::ts_module::expr::Expr::member(self.expr.clone(), member),
      self.refs.clone(),
    ))
  }

  /// `self.method(args)`, typed `U`; only the interface members call this.
  pub(crate) fn call_method<U: crate::domain::typed::ty::Ty>(
    &self,
    method: &str,
    args: std::vec::Vec<crate::domain::ts_module::expr::Expr>,
    arg_refs: &[crate::domain::typed::decl_ref::DeclRef],
  ) -> std::result::Result<Ex<'s, U>, crate::error::build_error::BuildError> {
    let member = crate::domain::ts_module::member_name::MemberName::new(method)?;
    std::result::Result::Ok(Ex::from_parts(
      crate::domain::ts_module::expr::Expr::method_call(self.expr.clone(), member, args),
      [self.refs(), arg_refs].concat(),
    ))
  }
}

impl<'s, T: crate::domain::typed::ty::Ty> std::clone::Clone for Ex<'s, T> {
  fn clone(&self) -> Ex<'s, T> {
    Ex::from_parts(self.expr.clone(), self.refs.clone())
  }
}

impl<'s, T: crate::domain::typed::ty::Ty> std::fmt::Debug for Ex<'s, T> {
  fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    formatter
      .debug_struct("Ex")
      .field("expr", &self.expr)
      .field("refs", &self.refs)
      .finish()
  }
}
