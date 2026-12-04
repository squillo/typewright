//! Chain a value-returning fulfilment handler.
//!
//! Revision History
//! - 2026-12-03T21:00:47Z @AI(PRD-875-EXT G7, on Scott's ruling "Decoder from data model (Recommended)"): Keep the JSON value unknown across the promise boundary.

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
