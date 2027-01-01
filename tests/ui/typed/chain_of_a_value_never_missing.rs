//! Test: `chain` on a plain string is refused (`error[E0599]`): only a declared value that may be missing has it.
//! Justification: a `?.` on a value that is never `null` or `undefined` would test what cannot happen and type a
//! present value `T | undefined`; the plain value is read with a plain `.`.
//!
//! Revision History
//! - 2026-12-31T15:46:08Z @AI(typewright-v1 0.2.0 Phase D step (b), the typed optional chain, on the owner's ruling "Add it as x.chain(b, |v| ..) (Recommended)"): NEW.

fn main() {
  let _ = typewright::rust::script::Script::iife(
    typewright::rust::script_kind::ScriptKind::Classic,
    typewright::rust::print_style::PrintStyle::SingleQuote,
    |b| {
      let text = b.constant("text", &b.string(" x "))?;
      let trimmed = text.chain(b, |v| std::result::Result::Ok(v.trim()))?;
      b.constant("trimmed", &trimmed).map(|_| ())
    },
  );
}
