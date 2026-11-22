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
//! - 2026-10-23T14:25:04Z @AI(PRD-875-EXT production readiness): tests for strict_eq/strict_ne and Debug (strict_eq had none).
//! - 2026-11-19T14:55:20Z @AI(PRD-875-EXT, the typed layer's move, on Scott's rulings "Move and re-pin" and "Move now, first"): `src/domain/typed` is `src/rust`, and every `domain::typed` path is `rust` (path only; no behaviour change).
//! - 2026-11-20T19:26:22Z @AI(PRD-875-EXT TW-9, on Scott's ruling "SingleQuote / DoubleQuote"): `PrintStyle::HouseClassic` is `PrintStyle::SingleQuote` and `PrintStyle::HouseDouble` is `PrintStyle::DoubleQuote` (names only; no printed byte and no expected value changes).
//! - 2026-11-21T14:33:06Z @AI(PRD-875-EXT TW-7 (c)-2, on Scott's ruling "Traits + prelude"): `Ex` implements `MemberSeal`, the seal of the generated member traits.

/// An expression of TypeScript type `T`.
pub struct Ex<'s, T: crate::rust::ty::Ty> {
  expr: crate::domain::ts_module::expr::Expr,
  refs: std::vec::Vec<crate::rust::decl_ref::DeclRef>,
  brand: std::marker::PhantomData<fn(&'s ()) -> &'s ()>,
  kind: std::marker::PhantomData<fn(T) -> T>,
}

impl<'s, T: crate::rust::ty::Ty> Ex<'s, T> {
  /// An expression from its parts; only the typed builders call this.
  pub(crate) fn from_parts(
    expr: crate::domain::ts_module::expr::Expr,
    refs: std::vec::Vec<crate::rust::decl_ref::DeclRef>,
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
  pub(crate) fn refs(&self) -> &[crate::rust::decl_ref::DeclRef] {
    &self.refs
  }

  /// `self === other`, for two expressions of the SAME type.
  pub fn strict_eq(&self, other: &Ex<'s, T>) -> Ex<'s, crate::rust::ts_boolean::TsBoolean> {
    self.compare(
      crate::domain::ts_module::binary_op::BinaryOp::StrictEquals,
      other,
    )
  }

  /// `self !== other`, for two expressions of the SAME type.
  pub fn strict_ne(&self, other: &Ex<'s, T>) -> Ex<'s, crate::rust::ts_boolean::TsBoolean> {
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
  ) -> Ex<'s, crate::rust::ts_boolean::TsBoolean> {
    Ex::from_parts(
      crate::domain::ts_module::expr::Expr::binary(op, self.expr.clone(), other.expr.clone()),
      [self.refs(), other.refs()].concat(),
    )
  }

  /// `self.property`, typed `U`; only the interface members call this.
  pub(crate) fn read_member<U: crate::rust::ty::Ty>(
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
  pub(crate) fn call_method<U: crate::rust::ty::Ty>(
    &self,
    method: &str,
    args: std::vec::Vec<crate::domain::ts_module::expr::Expr>,
    arg_refs: &[crate::rust::decl_ref::DeclRef],
  ) -> std::result::Result<Ex<'s, U>, crate::error::build_error::BuildError> {
    let member = crate::domain::ts_module::member_name::MemberName::new(method)?;
    std::result::Result::Ok(Ex::from_parts(
      crate::domain::ts_module::expr::Expr::method_call(self.expr.clone(), member, args),
      [self.refs(), arg_refs].concat(),
    ))
  }
}

#[cfg(feature = "dom-core")]
impl<'s, T: crate::rust::ty::Ty> crate::rust::member_seal::MemberSeal for Ex<'s, T> {}

impl<'s, T: crate::rust::ty::Ty> std::clone::Clone for Ex<'s, T> {
  fn clone(&self) -> Ex<'s, T> {
    Ex::from_parts(self.expr.clone(), self.refs.clone())
  }
}

impl<'s, T: crate::rust::ty::Ty> std::fmt::Debug for Ex<'s, T> {
  fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    formatter
      .debug_struct("Ex")
      .field("expr", &self.expr)
      .field("refs", &self.refs)
      .finish()
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn strict_equality_and_inequality_print_their_own_operators()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: `strict_eq` prints `===` and `strict_ne` prints `!==`, left operand first.
    // Justification: `strict_eq` had no test at all; the two share one builder and differ in the
    // operator, and the guards TypeScript narrows on are written with them.
    let module = crate::rust::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
      |b| {
        let one = b.number(1.0);
        let two = b.number(2.0);
        b.constant("same", &one.strict_eq(&two))?;
        b.constant("differs", &one.strict_ne(&two))?;
        std::result::Result::Ok(())
      },
    )?;
    std::assert_eq!(
      crate::domain::compile_native::compile_native(&module).js(),
      "(function () {\n  const same = 1 === 2;\n  const differs = 1 !== 2;\n})();\n"
    );
    std::result::Result::Ok(())
  }

  #[test]
  fn debug_shows_the_expression_and_the_declarations_it_reads()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: an expression's `Debug` names its type, its expression and its reads.
    // Justification: a build refusal is read by a person; an expression that formatted as nothing would
    // leave them with a handle they cannot identify.
    crate::rust::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
      |b| {
        let one = b.number(1.0);
        let shown = std::format!("{one:?}");
        std::assert!(shown.starts_with("Ex {"), "{shown}");
        std::assert!(shown.contains("expr"), "{shown}");
        std::assert!(shown.contains("refs"), "{shown}");
        std::result::Result::Ok(())
      },
    )?;
    std::result::Result::Ok(())
  }
}
