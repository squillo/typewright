//! Test: a step of an inner walk cannot end the body of the walk around it.
//! Justification: a step is a tail of its own walk only (the owner's ruling "Typed list recursion (Recommended)"): the
//! inner walk's `stop()`, kept and returned by the outer body, would print the outer loop's `break;` from a decision
//! the inner loop made.
//!
//! Revision History
//! - 2026-12-01T18:36:33Z @AI(typewright-v1 tour gap G9, on the owner's rulings "Typed list recursion (Recommended)" and "Arm ends the step (Recommended)"): NEW.
//! - 2026-12-03T20:33:56Z @AI(typewright-v1 G8, on the owner's ruling "Refuse an all-null array (Recommended)"): Check the numeric guard and array construction contract.
fn main() {
  let _ = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let a = b.string("a");
      let row = b.array(&a, &[])?;
      let rows = b.array(&row, &[])?;
      b.walk(&rows, "row", |outer, row| {
        let mut kept = std::option::Option::None;
        outer.walk(row, "cell", |inner, _cell| {
          kept = std::option::Option::Some(inner.stop());
          std::result::Result::Ok(inner.again())
        })?;
        match kept {
          std::option::Option::Some(step) => std::result::Result::Ok(step),
          std::option::Option::None => std::result::Result::Ok(outer.again()),
        }
      })
    },
  );
}
