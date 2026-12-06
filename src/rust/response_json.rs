//! Read an untrusted JSON body.
//!
//! Revision History
//! - 2026-12-03T21:00:47Z @AI(typewright-v1 G7, on the owner's ruling "Decoder from data model (Recommended)"): Keep the JSON value unknown across the promise boundary.
//! - 2026-12-03T23:23:59Z @AI(typewright-v1 06, on the owner's ruling "Approve, retire old later (Recommended)"): Keep the checked JSON read off the lib Response marker.
//! - 2026-12-04T00:25:51Z @AI(typewright-v1 G7 DEC, on the owner's instruction to build the recommended options ("get to work on the obvious")): Accept Request and Response through the Body bound on the Block helper.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

impl<'s, R: crate::rust::ty::Ty, At: crate::rust::place::Place>
  crate::rust::block::Block<'s, '_, R, At>
{
  /// Parse a request or response body. Its shape remains unknown until a decoder validates it.
  pub fn response_json<I: crate::rust::extends::Extends<crate::rust::dom::net::body::Body>>(
    &self,
    body: &crate::rust::ex::Ex<'s, I>,
  ) -> Result<
    crate::rust::ex::Ex<'s, crate::rust::promise::Promise<crate::rust::unknown::Unknown>>,
    crate::error::build_error::BuildError,
  > {
    body.call_method("json", vec![], &[])
  }
}
