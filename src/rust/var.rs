//! `Var<'s, T>`: a declared name of TypeScript type `T`, usable wherever an `Ex<'s, T>` is.
//!
//! A `Var` is an `Ex` that reads one declaration, plus the printed name. It derefs to its `Ex`, so
//! every member of the interface `T` and every `&Ex` parameter accepts it directly. A narrowing
//! (`Block::guard_instance_of`) returns a NEW `Var` of the narrowed type with the same printed name
//! and a fresh alias id, scoped to the block that proved it.
//!
//! Revision History
//! - 2026-10-22T14:50:00Z @AI(typewright-v1 TW-3): NEW.
//! - 2026-10-23T14:25:04Z @AI(typewright-v1 production readiness): a test for Debug (it had none).
//! - 2026-11-19T14:55:20Z @AI(typewright-v1, the typed layer's move, on the owner's rulings "Move and re-pin" and "Move now, first"): `src/domain/typed` is `src/rust`, and every `domain::typed` path is `rust` (path only; no behaviour change).
//! - 2026-11-20T19:26:22Z @AI(typewright-v1 TW-9, on the owner's ruling "SingleQuote / DoubleQuote"): `PrintStyle::HouseClassic` is `PrintStyle::SingleQuote` and `PrintStyle::HouseDouble` is `PrintStyle::DoubleQuote` (names only; no printed byte and no expected value changes).
//! - 2026-11-28T22:21:01Z @AI(typewright-v1 TW-11 Unicode bindings, on the owner's ruling "A name enum per position"): carry the validated name through reads and narrowing.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-31T16:57:07Z @AI(typewright-v1 0.2.0 Phase D step (b), the typed optional chain, on the owner's ruling "Add it as x.chain(b, |v| ..) (Recommended)"): `chain`, appended last in the main block: `self?.link` for a name whose value may be missing, bounded by `MaybeMissing` in its own `where` clause so that a name whose value is never missing is refused with that trait's message, not sent to `Iterator::chain`.

/// A declared name of TypeScript type `T`.
pub struct Var<'s, T: crate::rust::ty::Ty> {
  ex: crate::rust::ex::Ex<'s, T>,
  name: crate::domain::js_literal::name::Name,
}

impl<'s, T: crate::rust::ty::Ty> Var<'s, T> {
  /// A read of declaration `id`, printed as `name`; only the scope and the guards call this.
  pub(crate) fn declared(
    name: impl Into<crate::domain::js_literal::name::Name>,
    id: crate::rust::decl_id::DeclId,
  ) -> Var<'s, T> {
    let name = name.into();
    let ex = crate::rust::ex::Ex::from_parts(
      crate::domain::ts_module::expr::Expr::ident(name.clone()),
      std::vec![crate::rust::decl_ref::DeclRef::new(id, name.clone())],
    );
    Var { ex, name }
  }

  /// The printed name.
  pub fn name(&self) -> &crate::domain::js_literal::name::Name {
    &self.name
  }

  /// `self?.link`, for a name whose value may be missing (`MaybeMissing`: a `P | null` or a `P | undefined`): `link`
  /// builds a read on a handle of `self` as a `P`, valid in `link` only, and the link on the handle prints `?.`: a
  /// member (`self?.url`), a method call (`self?.trim()`), an index (`self?.[i]`) or a call (`self?.(a)`), with the
  /// links above it as they were (`self?.trim().length`). When `self` is missing the chain gives `undefined`, so the
  /// value is typed `U | undefined` (`Chained::Out`), never a plain `U`: it is tested or given a fallback before use. A
  /// link that gives a `P | null` cannot end a chain (`Chained`). The value reads `self`'s declarations, then those the
  /// link reads besides the handle. The bound is this method's own, so a name whose value is never missing is refused
  /// with `MaybeMissing`'s message.
  ///
  /// # Errors
  ///
  /// `NotAChain` when the link does not read the handle exactly once, at its root, through members, indexes and calls;
  /// `OutOfScope` when `self` or the link reads a declaration whose block has closed.
  pub fn chain<U: crate::rust::chained::Chained, F>(
    &self,
    b: &mut crate::rust::block::Block<
      's,
      '_,
      impl crate::rust::ty::Ty,
      impl crate::rust::place::Place,
    >,
    link: F,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, <U as crate::rust::chained::Chained>::Out>,
    crate::error::build_error::BuildError,
  >
  where
    T: crate::rust::maybe_missing::MaybeMissing,
    F: FnOnce(
      &Var<'s, <T as crate::rust::maybe_missing::MaybeMissing>::Present>,
    ) -> std::result::Result<
      crate::rust::ex::Ex<'s, U>,
      crate::error::build_error::BuildError,
    >,
  {
    crate::rust::optional_link::optional_link(self, b, link)
  }
}

impl<'s, T: crate::rust::ty::Ty> std::ops::Deref for Var<'s, T> {
  type Target = crate::rust::ex::Ex<'s, T>;

  fn deref(&self) -> &crate::rust::ex::Ex<'s, T> {
    &self.ex
  }
}

impl<'s, T: crate::rust::ty::Ty> std::clone::Clone for Var<'s, T> {
  fn clone(&self) -> Var<'s, T> {
    Var {
      ex: self.ex.clone(),
      name: self.name.clone(),
    }
  }
}

impl<'s, T: crate::rust::ty::Ty> std::fmt::Debug for Var<'s, T> {
  fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    formatter
      .debug_struct("Var")
      .field("name", &self.name)
      .finish()
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn debug_names_the_variable() -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: a handle's `Debug` carries its declared name.
    // Justification: a build refusal is read by a person; a handle that formatted without its name
    // would leave them unable to tell which declaration it was.
    crate::rust::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
      |b| {
        let one = b.number(1.0);
        let handle = b.constant("counter", &one)?;
        let shown = std::format!("{handle:?}");
        std::assert!(shown.starts_with("Var {"), "{shown}");
        std::assert!(shown.contains("counter"), "{shown}");
        std::result::Result::Ok(())
      },
    )?;
    std::result::Result::Ok(())
  }
}
