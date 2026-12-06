//! Test: asking whether a string includes a number does not compile.
//! Justification: JavaScript would turn the number into its text first (`'a1'.includes(1)` is `true`); `includes` on a
//! string takes a string only, so the conversion is never silent (tour gap G8).

fn main() {
  let _ = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let text = b.string("a1");
      let one = b.number(1.0);
      let _ = text.includes(&one);
      std::result::Result::Ok(())
    },
  );
}

// Revision History
// - 2026-12-01T18:15:06Z @AI(typewright-v1 tour gap G8, on the owner's ruling "Build all three (Recommended)"): NEW.
