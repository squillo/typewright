//! A promise that rejects with a typed value.
//!
//! Revision History
//! - 2026-12-03T21:00:47Z @AI(typewright-v1 G7, on the owner's ruling "Decoder from data model (Recommended)"): Keep the JSON value unknown across the promise boundary.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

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
    let class = self.global_read::<crate::rust::any_function::AnyFunction>("Promise")?;
    class.call_method("reject", vec![reason.expr().clone()], reason.refs())
  }
}
