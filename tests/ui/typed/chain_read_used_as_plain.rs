//! Test: the value of a `chain`, a `string | undefined`, passed where a `string` is wanted is refused
//! (`error[E0308]`).
//! Justification: a chain gives `undefined` when its value is missing, so its value is never a plain `string`; it is
//! tested or given a fallback (`unwrap_or`) before it is used as one.
//!
//! Revision History
//! - 2026-12-31T15:46:08Z @AI(typewright-v1 0.2.0 Phase D step (b), the typed optional chain, on the owner's ruling "Add it as x.chain(b, |v| ..) (Recommended)"): NEW.

fn main() {
  let _ = typewright::rust::script::Script::iife(
    typewright::rust::script_kind::ScriptKind::Classic,
    typewright::rust::print_style::PrintStyle::SingleQuote,
    |b| {
      let list = b.constant("list", &b.array(&b.string("a"), &[&b.string("b")])?)?;
      let first = b.constant("first", &list.index(&b.number(0.0)))?;
      let trimmed = first.chain(b, |v| std::result::Result::Ok(v.trim()))?;
      let shown = b.string("> ").concat(&trimmed);
      b.constant("shown", &shown).map(|_| ())
    },
  );
}
