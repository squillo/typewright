//! `type_error`: a `TypeError` carrying `message`, as the host raises one.
//!
//! Revision History
//! - 2026-10-24T03:00:00Z @AI(PRD-875-EXT P1): NEW.

/// A `TypeError` with `message`.
pub fn type_error(message: &str) -> boa_engine::JsError {
  boa_engine::JsError::from(boa_engine::JsNativeError::typ().with_message(message.to_string()))
}
