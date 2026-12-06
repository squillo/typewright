//! Test: a plain worker's script cannot read `document`, even inside a nested block.
//! Justification: a worker has no DOM; every block of a script carries its constructor's place, so an `if`
//! inside a `Script::worker_iife` is still `InWorker` and `Block::document` is refused there too (TW-10 E3).

fn main() {
  let _ = typewright::rust::script::Script::worker_iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let ready = b.boolean(true);
      b.if_(&ready, |inner| {
        let _ = inner.document();
        std::result::Result::Ok(())
      })
    },
  );
}

// Revision History
// - 2026-11-20T06:29:23Z @AI(typewright-v1 TW-10 E3, the typed environment typestate): NEW.
// - 2026-11-20T19:26:22Z @AI(typewright-v1 TW-9, on the owner's ruling "SingleQuote / DoubleQuote"): `PrintStyle::HouseClassic` is `PrintStyle::SingleQuote` and `PrintStyle::HouseDouble` is `PrintStyle::DoubleQuote` (names only; no printed byte and no expected value changes).
