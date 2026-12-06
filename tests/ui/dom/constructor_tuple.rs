//! The three-argument `OfflineAudioContext` constructor takes three numbers.
//!
//! Revision History
//! - 2026-11-29T22:01:46Z @AI(typewright-v1 TW-7 overloads slice 2, on the owner's ruling "Supplied JS arguments (Recommended)"): NEW.

// Test: pass a string where the width's second argument, the length, is a number.
// Justification: each argument of a width is checked against its own parameter, so a tuple no declaration takes
// cannot be built.
fn mixed<'s>(
  channels: &typewright::rust::ex::Ex<'s, typewright::rust::ts_number::TsNumber>,
  label: &typewright::rust::ex::Ex<'s, typewright::rust::ts_string::TsString>,
) {
  let _ = typewright::rust::dom::webaudio::offline_audio_context::OfflineAudioContext::new_3(channels, label, channels);
}

fn main() {}
