//! `ES_BOUND_TRAITS`: the sealed traits of `src/rust` that stand for an ES lib type a generic interface constrains its
//! type parameter by (the owner's ruling "Sealed WeakKey trait (Recommended)").
//!
//! The lib's `WeakSet<T extends WeakKey>` takes only objects. The hand's `WeakSet<T>` bounds its `T` by the sealed
//! trait `WeakKey`, which only a marker whose every value is an object implements, each by an impl written by hand and
//! proved by a strict-TypeScript corpus program that holds it in a `WeakSet`. A generic marker's spelling meets a
//! constraint over one of its own type parameters only where that parameter is bounded by the trait this table pairs
//! with the constraint (`generic_spelling`).
//!
//! Revision History
//! - 2026-12-30T15:10:22Z @AI(typewright-v1 0.2.0 Phase D step (b), WeakSet, on the owner's ruling "Sealed WeakKey trait (Recommended)"): NEW.

/// Each bound trait's Rust name, with the ES lib type it stands for.
pub const ES_BOUND_TRAITS: [(&str, &str); 1] = [("WeakKey", "WeakKey")];
