//! An async arrow body. Only this body can bind the value of an awaited promise.
//!
//! Revision History
//! - 2026-11-28T22:15:44Z @AI(typewright-v1 TW-11 typed async, on the owner's ruling "Expression body when it can"): NEW.
//! - 2026-11-28T22:21:01Z @AI(typewright-v1 TW-11 Unicode bindings, on the owner's ruling "A name enum per position"): accept a checked name for an awaited constant.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-22T04:12:11Z @AI(typewright-v1 0.2.0 Phase C G, on the owner's ruling "Where T | null wanted (Recommended)"): `await_const` asks that the awaited value be `Declarable`, as `Block::constant`, which declares it, does now; every awaited value is.

/// An await is emitted directly into this body. Only its checked binding can be reused in a child.
pub struct AsyncBlock<'s, 'b, R: crate::rust::ty::Ty, At: crate::rust::place::Place> {
  pub(crate) block: crate::rust::block::Block<'s, 'b, R, At>,
}

impl<'s, 'b, R: crate::rust::ty::Ty, At: crate::rust::place::Place> AsyncBlock<'s, 'b, R, At> {
  /// The ordinary builders in this body. A nested synchronous arrow gets an ordinary block.
  pub fn body(&mut self) -> &mut crate::rust::block::Block<'s, 'b, R, At> {
    &mut self.block
  }

  /// `const name = await promise;`. The handle reads the settled value by name.
  pub fn await_const<T: crate::rust::awaited::Awaited>(
    &mut self,
    name: &(impl crate::rust::binding_name::BindingName + ?Sized),
    promise: &crate::rust::ex::Ex<'s, crate::rust::promise::Promise<T>>,
  ) -> std::result::Result<crate::rust::var::Var<'s, T::Value>, crate::error::build_error::BuildError>
  where
    T::Value: crate::rust::declarable::Declarable,
  {
    let awaited = crate::rust::ex::Ex::from_parts(
      crate::domain::ts_module::expr::Expr::await_of(promise.expr().clone()),
      promise.refs().to_vec(),
    );
    self.block.constant(name, &awaited)
  }

  /// Awaits completion in this body. The settled result is discarded.
  pub fn wait<T: crate::rust::ty::Ty>(
    &mut self,
    promise: &crate::rust::ex::Ex<'s, crate::rust::promise::Promise<T>>,
  ) -> std::result::Result<(), crate::error::build_error::BuildError> {
    let value: crate::rust::ex::Ex<'s, crate::rust::unknown::Unknown> =
      crate::rust::ex::Ex::from_parts(
        crate::domain::ts_module::expr::Expr::await_of(promise.expr().clone()),
        promise.refs().to_vec(),
      );
    self.block.run(&value)
  }
}
