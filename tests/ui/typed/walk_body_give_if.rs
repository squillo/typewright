//! Test: a walk body inside a value arrow cannot give the arrow's value.
//! Justification: `give_if` prints `return value;`, which in a walk body would return from inside the loop; the walk
//! body's block is of `InWalk`, no `ValueTy`, so it offers no `give_if` (the owner's ruling "Value guards
//! (Recommended)").
//!
//! Revision History
//! - 2026-12-30T17:49:40Z @AI(typewright-v1 0.2.0 Phase D step (b), value guards, on the owner's ruling "Value guards (Recommended)"): NEW.
fn main() {
  let _ = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let first = b.arrow1::<typewright::rust::ts_string::TsString, typewright::rust::ts_string::TsString, _>(
        "fallback",
        |b, fallback| {
          let names = b.array(&b.string("a"), &[])?;
          b.walk(&names, "name", |w, name| {
            w.give_if(&w.boolean(true), name)?;
            std::result::Result::Ok(w.again())
          })?;
          std::result::Result::Ok((**fallback).clone())
        },
      )?;
      b.constant("first", &first).map(|_| ())
    },
  );
}
