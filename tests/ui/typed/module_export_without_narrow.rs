//! An imported namespace is `unknown` until it is narrowed by its contract: an `Unknown` has no export reads.
//!
//! Revision History
//! - 2026-12-05T09:37:26Z @AI(typewright-v1 16-module-contract, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): NEW.

fn call<'s>(loaded: &typewright::rust::ex::Ex<'s, typewright::rust::unknown::Unknown>) {
  let _ = loaded.export::<typewright::examples::popup_module::Version>();
}

fn main() {}
