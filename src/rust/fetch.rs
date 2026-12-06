//! Fetch a URL as a promise of a response.
//!
//! Revision History
//! - 2026-12-03T21:00:47Z @AI(typewright-v1 G7, on the owner's ruling "Decoder from data model (Recommended)"): Keep the JSON value unknown across the promise boundary.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

impl<'s, 'b, R: crate::rust::ty::Ty, At: crate::rust::place::Place>
  crate::rust::block::Block<'s, 'b, R, At>
{
  /// Read a URL. The four sealed environments all provide the network capability.
  ///
  /// # Errors
  /// Refuses a shadowed global name.
  pub fn fetch(
    &mut self,
    url: &crate::rust::ex::Ex<'s, crate::rust::ts_string::TsString>,
  ) -> Result<
    crate::rust::ex::Ex<
      's,
      crate::rust::promise::Promise<crate::rust::dom::net::response::Response>,
    >,
    crate::error::build_error::BuildError,
  > {
    self.global_call("fetch", vec![url.expr().clone()], url.refs())
  }
}
