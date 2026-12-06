//! Test: a service worker's script cannot read `document`.
//! Justification: an extension's service worker has no DOM, so `document` there is a `ReferenceError` at run
//! time; `Script::service_worker_iife` fixes the place `InServiceWorker`, which does not have `Dom`, and
//! `Block::document` asks for it (TW-10 E3).

fn main() {
  let _ = typewright::rust::script::Script::service_worker_iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let _ = b.document();
      std::result::Result::Ok(())
    },
  );
}

// Revision History
// - 2026-11-20T06:29:23Z @AI(typewright-v1 TW-10 E3, the typed environment typestate): NEW.
// - 2026-11-20T19:26:22Z @AI(typewright-v1 TW-9, on the owner's ruling "SingleQuote / DoubleQuote"): `PrintStyle::HouseClassic` is `PrintStyle::SingleQuote` and `PrintStyle::HouseDouble` is `PrintStyle::DoubleQuote` (names only; no printed byte and no expected value changes).
