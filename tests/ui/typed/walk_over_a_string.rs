//! Test: a walk over a string does not compile.
//! Justification: `Block::walk` visits a list whose iterator yields the marker's `Item` (the owner's ruling "Typed list
//! recursion (Recommended)"); a string is iterable in JavaScript, by code point, but is no `Iterable` here.
//!
//! Revision History
//! - 2026-12-01T18:36:33Z @AI(typewright-v1 tour gap G9, on the owner's ruling "Typed list recursion (Recommended)"): NEW.

fn main() {
  let _ = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let word = b.string("word");
      b.walk(&word, "letter", |w, _letter| std::result::Result::Ok(w.again()))
    },
  );
}
