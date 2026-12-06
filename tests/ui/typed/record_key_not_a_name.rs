//! Test: reading a record at a key that is not a declared name does not compile.
//! Justification: the own-property guard reads the key twice (`call(r, k) ? r[k] : undefined`), so the owner's ruling
//! "Own-property guard" requires the record and the key to be declared names; a literal or a call would be
//! evaluated twice.

fn main() {
  let _ = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let one = b.number(1.0);
      let scores = b.record("scores", &[("a", &one)])?;
      let key = b.string("a");
      let _ = b.record_get(&scores, &key)?;
      std::result::Result::Ok(())
    },
  );
}

// Revision History
// - 2026-11-19T14:55:20Z @AI(typewright-v1, the typed layer's move, on the owner's rulings "Move and re-pin" and "Move now, first"): `src/domain/typed` is `src/rust`, and every `domain::typed` path is `rust` (path only; no behaviour change).
// - 2026-11-20T19:26:22Z @AI(typewright-v1 TW-9, on the owner's ruling "SingleQuote / DoubleQuote"): `PrintStyle::HouseClassic` is `PrintStyle::SingleQuote` and `PrintStyle::HouseDouble` is `PrintStyle::DoubleQuote` (names only; no printed byte and no expected value changes).
