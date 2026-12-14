//! `HookContract` is sealed: an `impl` written by hand, which `hook_contract!` would have checked, does not compile.
//!
//! Revision History
//! - 2026-12-14T06:34:08Z @AI(typewright-v1 0.2.0 Phase C P, on the owner's rulings "Sealed macros (Recommended)" and "Yes, all of Phase C (Recommended)"): NEW.

struct Hook;

impl typewright::rust::hook_contract::HookContract for Hook {
  const GLOBAL: &'static str = "__TEST_HOOK__";
}

fn main() {}
