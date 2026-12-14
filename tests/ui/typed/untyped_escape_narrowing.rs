//! The untyped escape is retired: an `unknown` is no longer narrowed to TypeScript's `Function` (which accepts any
//! arguments); it is narrowed by a contract the consumer declares (`Ex<Unknown>::narrow`).
//!
//! Revision History
//! - 2026-12-12T18:24:57Z @AI(typewright-v1 0.2.0 Phase B, on the owner's ruling "Contracts only (Recommended)"): NEW. Pin that `Block::if_unknown_function` is gone.

fn main() {
  let _ = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let global = b.global_this();
      let key = b.string("hook");
      let looked = b.reflect_get(&global, &key)?;
      let hook = b.constant("hook", &looked)?;
      b.if_unknown_function(&hook, |_, _| std::result::Result::Ok(()))
    },
  );
}
