//! `hook_contract!` refuses a global that reaches the prototype, at `cargo check`.
//!
//! Revision History
//! - 2026-12-14T06:34:08Z @AI(typewright-v1 0.2.0 Phase C P, on the owner's rulings "Sealed macros (Recommended)" and "Yes, all of Phase C (Recommended)"): NEW. The `export_hooks` half of `src/rust/hook_writes.rs::a_name_that_reaches_a_prototype_or_is_no_identifier_is_refused`, which asserted `BuildError::HookName` at run time for a contract whose global is `__proto__`.

struct Proto;

typewright::hook_contract! {
  impl HookContract for Proto {
    const GLOBAL = "__proto__";
  }
}

fn main() {}
