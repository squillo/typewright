//! Test: a walk body cannot narrow its item with a guard.
//! Justification: a guard narrows by an early `return;`, which in a walk body would leave the function around the
//! loop, not the item; the walk body's block offers none of the `guard_*` methods.
//!
//! Revision History
//! - 2026-12-01T18:36:33Z @AI(typewright-v1 tour gap G9, on the owner's ruling "Typed list recursion (Recommended)"): NEW.
//! - 2026-12-03T20:33:56Z @AI(typewright-v1 G8, on the owner's ruling "Refuse an all-null array (Recommended)"): Check the numeric guard and array construction contract.
//! - 2026-12-22T04:07:29Z @AI(typewright-v1 0.2.0 Phase C G, on the owner's ruling "Where T | null wanted (Recommended)"): the walked array's one element is `b.string("a").or_null()`, a `string | null`: `Block::null` is a bare `null` (`TsNull`), which cannot lead an array; the refusal is the same.
fn main() {
  let _ = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let maybe = b.string("a").or_null();
      let names = b.array(&maybe, &[])?;
      b.walk(&names, "name", |w, name| {
        let _present = w.guard_not_null(name)?;
        std::result::Result::Ok(w.again())
      })
    },
  );
}
