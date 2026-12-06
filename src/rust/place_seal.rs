//! The seal behind the place markers: a type this crate did not mint cannot be a place a typed script runs in.
//!
//! `Place` has this trait as a supertrait and its module is `pub(crate)`, as `seal` is for the type markers. It
//! is a seal of its own, so the place markers never join the implementor list a type marker's diagnostic prints.
//!
//! Revision History
//! - 2026-11-20T06:29:23Z @AI(typewright-v1 TW-10 E3, the typed environment typestate, per the ENV-BIFURCATION plan §3.1 guard 1): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Implemented only by this crate's place markers.
pub trait PlaceSeal {}
