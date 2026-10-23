//! `this_object`: the receiver of a native method as an object, or a `TypeError`.
//!
//! Revision History
//! - 2026-10-23T15:36:36Z @AI(PRD-875-EXT P1): NEW.

/// `this` as an object; `method` names the caller in the error.
pub fn this_object(
  this: &boa_engine::JsValue,
  method: &str,
) -> boa_engine::JsResult<boa_engine::JsObject> {
  this.as_object().ok_or_else(|| {
    boa_engine::JsError::from(
      boa_engine::JsNativeError::typ()
        .with_message(std::format!("{method}: the receiver is not an object")),
    )
  })
}
