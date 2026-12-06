//! Test: `Number(x)` of a number does not compile.
//! Justification: `Block::number_of` reads the number a string spells, and takes a `string` only; lib's
//! `Number(value?: any)` takes anything, and the typed layer offers none of that (tour gap G8).

fn main() {
  let _ = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let count = b.number(1.0);
      let _ = b.number_of(&count);
      std::result::Result::Ok(())
    },
  );
}

// Revision History
// - 2026-12-01T18:15:06Z @AI(typewright-v1 tour gap G8, on the owner's ruling "Build all three (Recommended)"): NEW.
