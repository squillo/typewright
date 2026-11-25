//! The seal behind the event and tag keys and their maps: no type outside this crate can be one.
//!
//! `EventMap`, `EventName`, `TagMap` and `TagName` have this trait as a supertrait, and its module is `pub(crate)`,
//! as `member_seal` is for the member traits. It is a seal of its own, not `Seal`, so the 211 generated event keys,
//! the tag keys and the 85 maps never join `Seal`'s implementors, which the pinned `forge_a_type` diagnostic lists,
//! and no stderr pin moves with the `dom-*` features (plan §6). It is compiled with `dom-core`, which every `dom-*`
//! area turns on, because only the generated files and the five hand event keys' generated impls implement it.
//!
//! Revision History
//! - 2026-11-25T20:09:15Z @AI(PRD-875-EXT TW-7 (c) EventIn/listen, on Scott's rulings "Two new traits", "Block::listen + ListenTarget", "capture: bool now", "Checked ledger" and "Skip them"): NEW.

/// Implemented only by the generated event and tag keys and maps, and the five hand event keys.
pub trait KeySeal {}
