//! The untyped escape is retired: a value read from the page is called only after it is narrowed by a declared
//! contract, never as a bare function.
//!
//! Revision History
//! - 2026-12-12T18:24:57Z @AI(typewright-v1 0.2.0 Phase B, on the owner's ruling "Contracts only (Recommended)"): NEW. Pin that `call_untyped` is gone.

fn call<'s>(hook: &typewright::rust::ex::Ex<'s, typewright::rust::unknown::Unknown>) {
  let _ = hook.call_untyped(&[]);
}

fn main() {}
