//! Test: a handle cannot be carried out of the script that made it.
//! Justification: the script's brand is higher-ranked over the build closure, so a handle from one
//! script can never be used in another (which would read a name that script never declared).

fn main() {
  let mut leaked = std::option::Option::None;
  let _ = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      leaked = std::option::Option::Some(b.string("x"));
      std::result::Result::Ok(())
    },
  );
  let _ = leaked;
}

// Revision History
// - 2026-11-19T14:55:20Z @AI(typewright-v1, the typed layer's move, on the owner's rulings "Move and re-pin" and "Move now, first"): `src/domain/typed` is `src/rust`, and every `domain::typed` path is `rust` (path only; no behaviour change).
// - 2026-11-20T19:26:22Z @AI(typewright-v1 TW-9, on the owner's ruling "SingleQuote / DoubleQuote"): `PrintStyle::HouseClassic` is `PrintStyle::SingleQuote` and `PrintStyle::HouseDouble` is `PrintStyle::DoubleQuote` (names only; no printed byte and no expected value changes).
