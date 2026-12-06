//! Test: a dictionary's `new` takes every required member; one left out does not compile.
//! Justification: `AudioDecoderConfig` requires `codec`, `numberOfChannels` and `sampleRate`, so an object without
//! `sampleRate` is not an `AudioDecoderConfig`, and `configure` would be handed one TypeScript refuses.

fn main() {
  let _ = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let config = typewright::rust::dom::webcodecs::audio_decoder_config::AudioDecoderConfig::new(
        &b.string("opus"),
        &b.number(2.0),
      )
      .build()?;
      b.constant("config", &config)?;
      std::result::Result::Ok(())
    },
  );
}

// Revision History
// - 2026-11-23T07:03:47Z @AI(typewright-v1 TW-7 (c) dictionaries, piece 2, on the owner's ruling "Plan's builder"): NEW.
