//! Read an untrusted JSON body.
//!
//! Revision History
//! - 2026-12-03T21:00:47Z @AI(PRD-875-EXT G7, on Scott's ruling "Decoder from data model (Recommended)"): Keep the JSON value unknown across the promise boundary.
//! - 2026-12-03T23:23:59Z @AI(PRD-875-EXT 06, on Scott's ruling "Approve, retire old later (Recommended)"): Keep the checked JSON read off the lib Response marker.

impl<'s, R: crate::rust::ty::Ty, At: crate::rust::place::Place>
  crate::rust::block::Block<'s, '_, R, At>
{
  /// Parse a response body. Its shape remains unknown until a decoder validates it.
  pub fn response_json(
    &self,
    response: &crate::rust::ex::Ex<'s, crate::rust::dom::net::response::Response>,
  ) -> Result<
    crate::rust::ex::Ex<'s, crate::rust::promise::Promise<crate::rust::unknown::Unknown>>,
    crate::error::build_error::BuildError,
  > {
    response.call_method("json", vec![], &[])
  }
}
