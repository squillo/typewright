//! `range_receiver`: `this` as a `Range` of this host and the node it starts in, or an "Illegal invocation"
//! `TypeError`.
//!
//! The methods of `Range.prototype` are shared by every range, so a call with another receiver (a node, a plain
//! object, the prototype itself) is refused, the brand check `node_receiver` makes for nodes.
//!
//! Revision History
//! - 2026-12-01T20:39:22Z @AI(PRD-875-EXT tour gap G3, on Scott's ruling "Type Range now"): NEW.
//! - 2026-12-03T23:20:03Z @AI(PRD-875-EXT 02, on Scott's ruling "Check before insert (Recommended)"): Read the native range boundary record.

/// The boundary record of `this` and the node it starts in.
pub fn range_receiver(
  this: &boa_engine::JsValue,
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<(boa_engine::JsObject, boa_engine::JsObject)> {
  let range = this
    .as_object()
    .ok_or_else(|| crate::host::type_error::type_error("Illegal invocation"))?;
  let state = range
    .downcast_ref::<boa_engine::gc::Gc<boa_engine::JsObject>>()
    .ok_or_else(|| crate::host::type_error::type_error("Illegal invocation"))?;
  let start = crate::bind::hidden::get_object(&state, "__start", context)
    .ok_or_else(|| crate::host::type_error::type_error("Illegal invocation"))?;
  std::result::Result::Ok(((**state).clone(), start))
}
