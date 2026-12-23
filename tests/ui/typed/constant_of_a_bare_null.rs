//! Test: a `const` of a bare `null` does not compile.
//! Justification: TypeScript types `const gone = null;` as `null` alone, and even `const gone: string | null = null;`
//! narrows every later read to `null`, so a guard that narrowed it would leave the rest of its block typed `never`.
//! `Block::null` is a `TsNull`, which is not `Declarable`, the bound `constant` asks for; this replaces the run-time
//! `BuildError::NullConstant`.
//!
//! Revision History
//! - 2026-12-22T04:05:37Z @AI(typewright-v1 0.2.0 Phase C G, on the owner's ruling "Where T | null wanted (Recommended)"): NEW. Replaces `block.rs`'s `a_constant_refuses_a_bare_null_and_declares_nothing` and `build_error.rs`'s `a_bare_null_constant_names_its_candidate`.

fn main() {
  let _ = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let null = b.null();
      b.constant("gone", &null)?;
      std::result::Result::Ok(())
    },
  );
}
