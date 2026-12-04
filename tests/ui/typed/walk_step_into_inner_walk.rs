//! Test: a step of an outer walk cannot end the body of a walk inside it.
//! Justification: a step is a tail of its own walk only (Scott's ruling "Typed list recursion (Recommended)"): each
//! walk's body is higher-ranked over its brand, so the outer walk's `stop()`, returned by the inner body, would print
//! the inner loop's `break;` where the author meant to leave the outer loop.
//!
//! Revision History
//! - 2026-12-01T18:36:33Z @AI(PRD-875-EXT tour gap G9, on Scott's rulings "Typed list recursion (Recommended)" and "Arm ends the step (Recommended)"): NEW.
//! - 2026-12-03T20:33:56Z @AI(PRD-875-EXT G8, on Scott's ruling "Refuse an all-null array (Recommended)"): Check the numeric guard and array construction contract.
fn main() {
  let _ = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let a = b.string("a");
      let row = b.array(&a, &[])?;
      let rows = b.array(&row, &[])?;
      b.walk(&rows, "row", |outer, row| {
        let leave = outer.stop();
        outer.walk(row, "cell", |_inner, _cell| std::result::Result::Ok(leave))?;
        std::result::Result::Ok(outer.again())
      })
    },
  );
}
