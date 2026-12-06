//! A worker's script cannot construct a DOM class.
//!
//! Revision History
//! - 2026-11-29T22:01:46Z @AI(typewright-v1 TW-7 overloads slice 2, on the owner's ruling "Checked args to Block::construct (Recommended)"): NEW.

// Test: construct an `OfflineAudioContext` in a worker's script.
// Justification: `new` reads the class, a DOM value, and no worker DOM capability is added, so
// `Block::construct` asks `Has<Dom>` as every class read does.
fn main() {
  let _ = typewright::rust::script::Script::worker_iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let _ = b.construct(typewright::rust::dom::webaudio::offline_audio_context::OfflineAudioContext::new_3(
        &b.number(2.0),
        &b.number(44100.0),
        &b.number(48000.0),
      ))?;
      Ok(())
    },
  );
}
