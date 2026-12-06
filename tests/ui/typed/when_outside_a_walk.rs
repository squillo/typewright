//! Test: `when` is not offered outside a walk body.
//! Justification: `when`'s arm ends in a tail, `break;` or `continue;` (the owner's ruling "Arm ends the step
//! (Recommended)"), which means something only inside a loop; a plain block offers `if_`.
//!
//! Revision History
//! - 2026-12-01T18:36:33Z @AI(typewright-v1 tour gap G9, on the owner's ruling "Arm ends the step (Recommended)"): NEW.

fn main() {
  let _ = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let yes = b.boolean(true);
      b.when(&yes, |_arm| std::result::Result::Ok(()))
    },
  );
}
