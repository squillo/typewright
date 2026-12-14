//! The untyped escape is retired: no value turns into an argument of any type, so nothing reaches foreign code
//! except through a contract the consumer declares.
//!
//! Revision History
//! - 2026-12-12T18:24:57Z @AI(typewright-v1 0.2.0 Phase B, on the owner's ruling "Contracts only (Recommended)"): NEW. Pin that `Ex::untyped` is gone.

fn pass<'s>(value: &typewright::rust::ex::Ex<'s, typewright::rust::ts_string::TsString>) {
  let _ = value.untyped();
}

fn main() {}
