//! Test: a walk body cannot `bail()`.
//! Justification: a walk body is not a function body: `return;` there would leave the function around the loop, not
//! the item, so its block offers no `return`; `again()` and `stop()` are how a visit ends.
//!
//! Revision History
//! - 2026-12-01T18:36:33Z @AI(typewright-v1 tour gap G9, on the owner's ruling "Typed list recursion (Recommended)"): NEW.
//! - 2026-12-03T20:33:56Z @AI(typewright-v1 G8, on the owner's ruling "Refuse an all-null array (Recommended)"): Check the numeric guard and array construction contract.
fn main() {
  let _ = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let a = b.string("a");
      let letters = b.array(&a, &[])?;
      b.walk(&letters, "letter", |w, _letter| {
        w.bail()?;
        std::result::Result::Ok(w.again())
      })
    },
  );
}
