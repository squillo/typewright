//! Test: `chain` on an expression that may be `null` but is no declared name is refused (`error[E0599]`): only a
//! `Var` has it.
//! Justification: the link is built on a handle that prints as the subject's name, so the subject must be one; an
//! expression is declared first (`constant`), and then chained.
//!
//! Revision History
//! - 2026-12-31T15:46:08Z @AI(typewright-v1 0.2.0 Phase D step (b), the typed optional chain, on the owner's ruling "Add it as x.chain(b, |v| ..) (Recommended)"): NEW.

fn main() {
  let _ = typewright::rust::script::Script::iife(
    typewright::rust::script_kind::ScriptKind::Classic,
    typewright::rust::print_style::PrintStyle::SingleQuote,
    |b| {
      let maybe = b.string(" x ").or_null();
      let trimmed = maybe.chain(b, |v| std::result::Result::Ok(v.trim()))?;
      b.constant("trimmed", &trimmed).map(|_| ())
    },
  );
}
