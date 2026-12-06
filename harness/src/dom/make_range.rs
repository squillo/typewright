//! `make_range`: a new `Range` whose start is offset 0 of `start`.
//!
//! The range owns its start record. The context tracks it weakly. Selection starts at offset zero.
//! Removal can move the start to the former parent. The host tracks the new container and refuses
//! raw insertion at its unmodelled offset until the range selects contents again.
//!
//! Revision History
//! - 2026-12-01T20:39:22Z @AI(typewright-v1 tour gap G3, on the owner's ruling "Type Range now"): NEW.
//! - 2026-12-03T23:20:03Z @AI(typewright-v1 02, on the owner's ruling "Check before insert (Recommended)"): Register the range start record in its context.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// A range starting at offset 0 of `start`.
pub fn make_range(
  start: &boa_engine::JsObject,
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<boa_engine::JsObject> {
  let prototype = crate::dom::protos::entry("Range", context)?;
  let state = boa_engine::gc::Gc::new(boa_engine::JsObject::with_null_proto());
  crate::bind::hidden::set(
    &state,
    "__start",
    boa_engine::JsValue::from(start.clone()),
    context,
  )?;
  let weak = boa_engine::gc::WeakGc::new(&state);
  if let Some(ranges) = context
    .host_defined_mut()
    .get_mut::<crate::dom::live_ranges::LiveRanges>()
  {
    ranges.retain(boa_engine::gc::WeakGc::is_upgradable);
    ranges.push(weak);
  } else {
    context.insert_data(vec![weak]);
  }
  Ok(boa_engine::JsObject::from_proto_and_data(
    Some(prototype),
    state,
  ))
}
