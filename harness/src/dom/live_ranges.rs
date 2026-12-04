//! Weak references to the range boundary records in this Boa context.
//!
//! Revision History
//! - 2026-12-03T23:20:03Z @AI(PRD-875-EXT 02, on Scott's ruling "Check before insert (Recommended)"): Track live range starts without keeping discarded ranges alive.

pub(crate) type LiveRanges = Vec<boa_engine::gc::WeakGc<boa_engine::JsObject>>;
