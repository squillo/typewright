//! `walk_path`: a `GlobalPath` resolved from the global object, one property at a time.
//!
//! A read can never become code: the path is typed identifiers, walked with property gets, never
//! evaluated as text. A missing member anywhere along the path is `undefined`.
//!
//! Revision History
//! - 2026-10-23T15:00:47Z @AI(typewright-v1 P1): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The value at `path`, or `undefined` when any step is missing or reaches a non-object.
pub fn walk_path(
  path: &typewright::domain::vectors::global_path::GlobalPath,
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<boa_engine::JsValue> {
  let mut current = boa_engine::JsValue::from(context.global_object());
  for segment in path.segments() {
    let object = match current.as_object() {
      std::option::Option::Some(object) => object,
      std::option::Option::None => return std::result::Result::Ok(boa_engine::JsValue::undefined()),
    };
    current = object.get(boa_engine::JsString::from(segment.as_str()), context)?;
  }
  std::result::Result::Ok(current)
}
