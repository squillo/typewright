//! The seal behind the generated member traits: no type outside this crate can implement one.
//!
//! Each member trait under `rust::dom` has this trait as a supertrait, and its module is `pub(crate)`, as
//! `place_seal` is for the place markers. Its one implementor is `Ex`, in `ex.rs`, so a member trait is implemented
//! only by the blanket impl beside it. It is compiled with `dom-core`, which every `dom-*` area turns on.
//!
//! Revision History
//! - 2026-11-21T14:33:06Z @AI(PRD-875-EXT TW-7 (c)-2, on Scott's ruling "Traits + prelude"): NEW.

/// Implemented only by `Ex`.
pub trait MemberSeal {}
