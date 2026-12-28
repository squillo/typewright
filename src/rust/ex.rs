//! `Ex<'s, T>`: an expression of TypeScript type `T`, in script `'s`.
//!
//! The type parameter is a phantom: the value is a body-model `Expr` plus the declarations it reads.
//! The only way to make an `Ex` is a typed builder in this crate (the constructor is crate-private),
//! and every public builder carries a typing rule in its signature, so an ill-typed expression has
//! no constructor to call. The brand `'s` is invariant and fresh per script (`Script::iife`'s
//! closure is higher-ranked over it), so a handle from one script cannot be used in another.
//!
//! Revision History
//! - 2026-10-22T14:50:00Z @AI(typewright-v1 TW-3): NEW. Equality, member read and method call; the
//!   per-interface members live beside each interface marker.
//! - 2026-10-23T14:25:04Z @AI(typewright-v1 production readiness): tests for strict_eq/strict_ne and Debug (strict_eq had none).
//! - 2026-11-19T14:55:20Z @AI(typewright-v1, the typed layer's move, on the owner's rulings "Move and re-pin" and "Move now, first"): `src/domain/typed` is `src/rust`, and every `domain::typed` path is `rust` (path only; no behaviour change).
//! - 2026-11-20T19:26:22Z @AI(typewright-v1 TW-9, on the owner's ruling "SingleQuote / DoubleQuote"): `PrintStyle::HouseClassic` is `PrintStyle::SingleQuote` and `PrintStyle::HouseDouble` is `PrintStyle::DoubleQuote` (names only; no printed byte and no expected value changes).
//! - 2026-11-21T14:33:06Z @AI(typewright-v1 TW-7 (c)-2, on the owner's ruling "Traits + prelude"): `Ex` implements `MemberSeal`, the seal of the generated member traits.
//! - 2026-11-25T03:53:57Z @AI(typewright-v1 TW-7 (c) optional and rest arguments, on the owner's rulings "Given or None" and "Stop at first unmapped"): `call_trailing`, appended LAST with `dom-core`: a call's trailing arguments, `undefined` for one left out before a later one given, nothing for those left out at the end; its test, appended LAST.
//! - 2026-11-25T03:53:57Z @AI(typewright-v1 TW-7 (c) index reads, on the owner's ruling "Plain Ex, like TsArray"): `read_index`, appended LAST with `dom-core`: `self[index]` typed `OrUndefined<P>`; its test, appended LAST.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-22T19:19:41Z @AI(typewright-v1 0.2.0 Phase C G, on the owner's ruling "Convert all, re-pin (Recommended)"): `strict_eq`'s and `strict_ne`'s operand, and `compare`'s, is a `&dyn Given<'s, T>`, so a `P | null` is compared with a bare `null`; an operand of exactly `T` passes as before, a value of another type is refused as `E0277` (`tests/ui/typed/eq_different_types.rs`, re-pinned) where it was `E0308`, and the printed comparison is unchanged.
//! - 2026-12-24T17:58:30Z @AI(typewright-v1 0.2.0 Phase D door, on the owner's ruling "Opaque output (Recommended)"): a `Script` constructor returns a `Program`, so this file reads one (a test that still needs the body model reads it through the transitional `module()`).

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

  /// `self === other`: `other` is given where a `T` is wanted (`Given`), a value of the SAME type, or a bare `null`
  /// where `T` is `P | null`.
  pub fn strict_eq(
    &self,
    other: &dyn crate::rust::given::Given<'s, T>,
  ) -> Ex<'s, crate::rust::ts_boolean::TsBoolean> {
    self.compare(
      crate::domain::ts_module::binary_op::BinaryOp::StrictEquals,
      other,
    )
  }

  /// `self !== other`: `other` is given where a `T` is wanted (`Given`), a value of the SAME type, or a bare `null`
  /// where `T` is `P | null`.
  pub fn strict_ne(
    &self,
    other: &dyn crate::rust::given::Given<'s, T>,
  ) -> Ex<'s, crate::rust::ts_boolean::TsBoolean> {
    self.compare(
      crate::domain::ts_module::binary_op::BinaryOp::StrictNotEquals,
      other,
    )
  }

  /// A comparison of `self` with `other` under `op`.
  fn compare(
    &self,
    op: crate::domain::ts_module::binary_op::BinaryOp,
    other: &dyn crate::rust::given::Given<'s, T>,
  ) -> Ex<'s, crate::rust::ts_boolean::TsBoolean> {
    Ex::from_parts(
      crate::domain::ts_module::expr::Expr::binary(op, self.expr.clone(), other.expr().clone()),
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

  /// `self.method(args, trailing…)`, typed `U`; only the generated members with optional or rest parameters call
  /// this. Each `trailing` argument follows `args` at its place: a given one prints with its reads, one left out
  /// before a later given one prints `undefined` (the parameter not passed), and those left out at the end print
  /// nothing.
  #[cfg(feature = "dom-core")]
  pub(crate) fn call_trailing<
    U: crate::rust::ty::Ty,
    I: std::iter::IntoIterator<
        Item = std::option::Option<(
          crate::domain::ts_module::expr::Expr,
          std::vec::Vec<crate::rust::decl_ref::DeclRef>,
        )>,
      >,
  >(
    &self,
    method: &str,
    mut args: std::vec::Vec<crate::domain::ts_module::expr::Expr>,
    arg_refs: &[crate::rust::decl_ref::DeclRef],
    trailing: I,
  ) -> std::result::Result<Ex<'s, U>, crate::error::build_error::BuildError> {
    let mut trailing: std::vec::Vec<_> = trailing.into_iter().collect();
    while let std::option::Option::Some(std::option::Option::None) = trailing.last() {
      trailing.pop();
    }
    let mut refs = arg_refs.to_vec();
    for argument in trailing {
      match argument {
        std::option::Option::Some((expr, reads)) => {
          args.push(expr);
          refs.extend(reads);
        }
        std::option::Option::None => args.push(crate::domain::ts_module::expr::Expr::undefined()),
      }
    }
    self.call_method(method, args, &refs)
  }

  /// `self[index]`, typed `P | undefined`; only the generated index reads call this. The index may be past the end,
  /// negative or fractional, so the value may be absent, as `TsArray::index` reads it.
  #[cfg(feature = "dom-core")]
  pub(crate) fn read_index<P: crate::rust::non_null::NonNull>(
    &self,
    index: &Ex<'s, crate::rust::ts_number::TsNumber>,
  ) -> Ex<'s, crate::rust::or_undefined::OrUndefined<P>> {
    Ex::from_parts(
      crate::domain::ts_module::expr::Expr::index(
        self.expr.clone(),
        crate::domain::ts_module::index_key::IndexKey::computed(index.expr().clone()),
      ),
      [self.refs(), index.refs()].concat(),
    )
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
      crate::domain::compile_native::compile_native(module.module()).js(),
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

  #[cfg(feature = "dom-core")]
  #[test]
  fn a_trailing_argument_left_out_holds_its_place_before_a_given_one_and_prints_nothing_at_the_end()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: on the constant `x`, `f` with trailing arguments left out, given (`x`), left out and left out prints
    // `x.f(undefined, x)` and reads `x` twice, the receiver and the argument; `g` with the required `1` and two
    // trailing arguments left out prints `x.g(1)`.
    // Justification: an optional parameter is passed by position, so one left out before a given one must hold its
    // place with `undefined`, and those left out at the end print nothing, as a script would write the call; a given
    // argument's reads must reach the statement, or a value from a closed scope would pass the scope check.
    let module = crate::rust::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
      |b| {
        let two = b.number(2.0);
        let x = b.constant("x", &two)?;
        let f = x.call_trailing::<crate::rust::ts_void::TsVoid, _>(
          "f",
          std::vec::Vec::new(),
          &[],
          [
            std::option::Option::None,
            std::option::Option::Some((x.expr().clone(), x.refs().to_vec())),
            std::option::Option::None,
            std::option::Option::None,
          ],
        )?;
        std::assert_eq!(f.refs().len(), 2, "{f:?}");
        b.run(&f)?;
        let one = b.number(1.0);
        let g = x.call_trailing::<crate::rust::ts_void::TsVoid, _>(
          "g",
          std::vec![one.expr().clone()],
          one.refs(),
          [std::option::Option::None, std::option::Option::None],
        )?;
        b.run(&g)?;
        std::result::Result::Ok(())
      },
    )?;
    std::assert_eq!(
      crate::domain::compile_native::compile_native(module.module()).js(),
      "(function () {\n  const x = 2;\n  x.f(undefined, x);\n  x.g(1);\n})();\n"
    );
    std::result::Result::Ok(())
  }

  #[cfg(feature = "dom-core")]
  #[test]
  fn an_index_read_reads_the_receiver_and_the_index()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: the constant `x` read at the constant `i` prints `x[i]` and reads both.
    // Justification: an index read is a computed member read, so printing `x.i` would read a property named `i`;
    // and its reads must carry the index's, or an index from a closed scope would pass the scope check.
    let module = crate::rust::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
      |b| {
        let two = b.number(2.0);
        let x = b.constant("x", &two)?;
        let zero = b.number(0.0);
        let i = b.constant("i", &zero)?;
        let read = x.read_index::<crate::rust::ts_string::TsString>(&i);
        std::assert_eq!(read.refs().len(), 2, "{read:?}");
        b.constant("item", &read)?;
        std::result::Result::Ok(())
      },
    )?;
    std::assert_eq!(
      crate::domain::compile_native::compile_native(module.module()).js(),
      "(function () {\n  const x = 2;\n  const i = 0;\n  const item = x[i];\n})();\n"
    );
    std::result::Result::Ok(())
  }
}
