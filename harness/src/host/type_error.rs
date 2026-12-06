//! `type_error`: a `TypeError` carrying `message`, as the host raises one.
//!
//! Revision History
//! - 2026-10-24T03:00:00Z @AI(typewright-v1 P1): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// A `TypeError` with `message`.
pub fn type_error(message: &str) -> boa_engine::JsError {
  boa_engine::JsError::from(boa_engine::JsNativeError::typ().with_message(message.to_string()))
}
