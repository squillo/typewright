//! `Place`: where a typed script runs, as a type (TW-10 E3).
//!
//! Each of the four environments (`domain::environment::target_environment::Environment`) has one place marker,
//! fixed by the `Script` constructor that builds the script, and every `Block` of that script carries it. What a
//! place may reach is said by `Has`, so a builder that needs the DOM exists only in a block whose place has it.
//!
//! Revision History
//! - 2026-11-20T06:29:23Z @AI(PRD-875-EXT TW-10 E3, the typed environment typestate, per the ENV-BIFURCATION plan §3.1 guard 1): NEW.

/// A place a typed script runs in: `InPage`, `InContentScript`, `InServiceWorker` or `InWorker`.
pub trait Place: crate::rust::place_seal::PlaceSeal {}
