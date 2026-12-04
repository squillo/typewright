//! The library test target links the integration suite's proptest and trybuild dependencies.
//!
//! Revision History
//! - 2026-10-15T05:00:00Z @AI(PRD-875 W0-A review fix): NEW. Two test-only links.
//! - 2026-10-22T14:50:00Z @AI(PRD-875-EXT TW-3): a third test-only link, `trybuild`, for the typed
//!   layer's compile-fail suite (`tests/typed_compile_fail.rs`).
//! - 2026-11-27T23:50:33Z @AI(PRD-875-EXT SPD-4, on Scott's ruling "Root tests into one binary"): the test files its comments name moved to `tests/suite/`, each a module of the crate's one test binary; comments only.
//! - 2026-12-03T23:16:00Z @AI(PRD-875-EXT 10, on Scott's ruling "Move to the consumer (Recommended)"): Drop the consumer-owned guard link.

#[cfg(test)]
extern crate proptest as _;
#[cfg(test)]
extern crate trybuild as _;
