//! A promise that rejects with a typed value.
//!
//! Revision History
//! - 2026-12-03T21:00:47Z @AI(typewright-v1 G7, on the owner's ruling "Decoder from data model (Recommended)"): Keep the JSON value unknown across the promise boundary.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-22T16:46:54Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Make it total (Recommended)"): `Promise.reject(reason)` reads `Promise` as the ambient name's identifier, as `global_read` did, in place of a read typed by `AnyFunction`, which is gone; it prints the same call with the same reads.

impl<'s, 'b, R: crate::rust::ty::Ty, At: crate::rust::place::Place>
  crate::rust::block::Block<'s, 'b, R, At>
{
  /// Build a rejected promise. A rejected promise never produces a fulfilment value.
  pub fn reject<T: crate::rust::ty::Ty, E: crate::rust::ty::Ty>(
    &mut self,
    reason: &crate::rust::ex::Ex<'s, E>,
  ) -> Result<
    crate::rust::ex::Ex<'s, crate::rust::promise::Promise<T>>,
    crate::error::build_error::BuildError,
  > {
    let class = self.scope.ambient("Promise")?;
    Ok(crate::rust::ex::Ex::from_parts(
      crate::domain::ts_module::expr::Expr::method_call(
        crate::domain::ts_module::expr::Expr::ident(class.name().clone()),
        crate::domain::ts_module::member_name::MemberName::new("reject")?,
        vec![reason.expr().clone()],
      ),
      reason.refs().to_vec(),
    ))
  }
}
