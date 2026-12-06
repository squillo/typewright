//! Chain a value-returning fulfilment handler.
//!
//! Revision History
//! - 2026-12-03T21:00:47Z @AI(typewright-v1 G7, on the owner's ruling "Decoder from data model (Recommended)"): Keep the JSON value unknown across the promise boundary.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

impl<'s, T: crate::rust::awaited::Awaited<Value = T>>
  crate::rust::ex::Ex<'s, crate::rust::promise::Promise<T>>
{
  /// Deliver the settled value to a handler and adopt the returned value.
  pub fn then_value<U: crate::rust::awaited::Awaited>(
    &self,
    handler: &crate::rust::ex::Ex<'s, crate::rust::fn1::Fn1<T, U>>,
  ) -> Result<
    crate::rust::ex::Ex<'s, crate::rust::promise::Promise<U::Value>>,
    crate::error::build_error::BuildError,
  > {
    self.call_method(
      crate::domain::ts_module::host_member::PROMISE_THEN,
      vec![handler.expr().clone()],
      handler.refs(),
    )
  }
}
