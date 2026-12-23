//! Test: `String(x)` of a `number | null` does not compile.
//! Justification: `String(null)` is `'null'`, text a page would carry as if it were data; `Block::string_of` takes a
//! number or a boolean only (`PlainText`), so a nullable is narrowed before it is converted (tour gap G8).

fn main() {
  let _ = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let missing = b.number(1.0).or_null();
      let _ = b.string_of(&missing)?;
      std::result::Result::Ok(())
    },
  );
}

// Revision History
// - 2026-12-01T18:15:06Z @AI(typewright-v1 tour gap G8, on the owner's ruling "Build all three (Recommended)"): NEW.
// - 2026-12-22T04:07:29Z @AI(typewright-v1 0.2.0 Phase C G, on the owner's ruling "Where T | null wanted (Recommended)"): the `number | null` is `b.number(1.0).or_null()`: `Block::null` is a bare `null` (`TsNull`) now, which is no `number | null`; the refusal is the same.
