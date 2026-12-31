//! A corpus generator for the orchestrator's `oracle_corpus` tests: its test fails, as a broken generator's would.
//!
//! A tracked crate the tests run cargo in where it lives (the owner's ruling "Tracked fixture in place"); its one
//! test stands for the typewright crate's tests, which write the corpora under the build's `tmp` directory.
//!
//! Revision History
//! - 2026-12-31T04:39:17Z @AI(typewright-v1 0.2.0 no scratch trees, on the owner's ruling "Tracked fixture in place (Recommended)"): NEW, the
//!   generator the test used to write into a scratch crate.

#[test]
fn writes() {
  std::panic!("the generator is broken");
}
