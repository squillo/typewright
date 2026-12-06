//! The arguments of one class's constructor do not construct another class.
//!
//! Revision History
//! - 2026-11-29T22:01:46Z @AI(typewright-v1 TW-7 overloads slice 2, on the owner's ruling "Checked args to Block::construct (Recommended)"): NEW.

// Test: hand `OfflineAudioContext`'s one-argument arguments to `construct::<MediaStream>`.
// Justification: `CtorArgs` is invariant in the value it makes, so arguments checked against one class's
// parameters never print `new` of another, whose constructor would read them as something else.
fn main() {
  let _ = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let options = typewright::rust::dom::webaudio::offline_audio_context_options::OfflineAudioContextOptions::new(
        &b.number(44100.0),
        &b.number(48000.0),
      )
      .build()?;
      let _ = b.construct::<typewright::rust::dom::media::media_stream::MediaStream>(
        typewright::rust::dom::webaudio::offline_audio_context::OfflineAudioContext::new_1(&options),
      )?;
      Ok(())
    },
  );
}
