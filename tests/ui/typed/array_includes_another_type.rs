//! Test: asking whether an array of numbers includes a string does not compile.
//! Justification: `includes` compares without converting, so `[1, 2].includes('1')` is `false` whatever the text says;
//! its item is of the array's own element type, exactly, so an item of another type has no call (tour gap G8).

fn main() {
  let _ = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let pages = b.array(&b.number(1.0), &[&b.number(2.0)]);
      let text = b.string("1");
      let _ = pages.includes(&text);
      std::result::Result::Ok(())
    },
  );
}

// Revision History
// - 2026-12-01T18:15:06Z @AI(PRD-875-EXT tour gap G8, on Scott's ruling "Build all three (Recommended)"): NEW.
