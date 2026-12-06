//! Test: a step of an outer walk cannot end an arm of `when` in a walk inside it.
//! Justification: an arm ends in a tail of its own walk (the owner's ruling "Arm ends the step (Recommended)"): the arm
//! prints `break;` or `continue;`, which act on the innermost loop, so the outer walk's `stop()` there would leave
//! the inner loop, not the outer one.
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
        let leave = outer.stop();
        outer.walk(row, "cell", |inner, cell| {
          inner.when(&cell.strict_eq(&a), |_arm| std::result::Result::Ok(leave))?;
          std::result::Result::Ok(inner.again())
        })?;
        std::result::Result::Ok(outer.again())
      })
    },
  );
}
