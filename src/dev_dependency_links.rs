//! The library test target links the integration suite's proptest and trybuild dependencies.
//!
//! Revision History
//! - 2026-10-15T05:00:00Z @AI(typewright-v1 W0-A review fix): NEW. Two test-only links.
//! - 2026-10-22T14:50:00Z @AI(typewright-v1 TW-3): a third test-only link, `trybuild`, for the typed
//!   layer's compile-fail suite (`tests/typed_compile_fail.rs`).
//! - 2026-11-27T23:50:33Z @AI(typewright-v1 SPD-4, on the owner's ruling "Root tests into one binary"): the test files its comments name moved to `tests/suite/`, each a module of the crate's one test binary; comments only.
//! - 2026-12-03T23:16:00Z @AI(typewright-v1 10, on the owner's ruling "Move to the consumer (Recommended)"): Drop the consumer-owned guard link.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

#[cfg(test)]
extern crate proptest as _;
#[cfg(test)]
extern crate trybuild as _;
