//! Weak references to the range boundary records in this Boa context.
//!
//! Revision History
//! - 2026-12-03T23:20:03Z @AI(typewright-v1 02, on the owner's ruling "Check before insert (Recommended)"): Track live range starts without keeping discarded ranges alive.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

pub(crate) type LiveRanges = Vec<boa_engine::gc::WeakGc<boa_engine::JsObject>>;
