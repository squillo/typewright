//! Links for the two dev-dependencies the lib's own unit-test target never names.
//!
//! `proptest` drives `tests/suite/encoder_properties.rs` and `squillo-neutrality-guard` drives W0-E's
//! `tests/interpreter_domain_guard.rs`; both are integration tests, but cargo also hands every
//! dev-dependency to the lib's unit-test target, where the workspace lint `unused_crate_dependencies`
//! (`warn`) would fire for each. A test-only link (an `extern crate … as _;`, never a `use`) keeps
//! that target warning-free; it is the house idiom of
//! `crates/squillo_welcome_download_contract/src/lib.rs:148-152`, kept in this leaf so the crate
//! root stays module declarations only. Empty in every non-test build.
//!
//! Revision History
//! - 2026-10-15T05:00:00Z @AI(PRD-875 W0-A review fix): NEW. Two test-only links.
//! - 2026-10-22T14:50:00Z @AI(PRD-875-EXT TW-3): a third test-only link, `trybuild`, for the typed
//!   layer's compile-fail suite (`tests/typed_compile_fail.rs`).
//! - 2026-11-27T23:50:33Z @AI(PRD-875-EXT SPD-4, on Scott's ruling "Root tests into one binary"): the test files its comments name moved to `tests/suite/`, each a module of the crate's one test binary; comments only.

#[cfg(test)]
extern crate proptest as _;
#[cfg(test)]
extern crate squillo_neutrality_guard as _;
#[cfg(test)]
extern crate trybuild as _;
