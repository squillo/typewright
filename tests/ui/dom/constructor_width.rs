//! `OfflineAudioContext` has no two-argument constructor.
//!
//! Revision History
//! - 2026-11-29T22:01:46Z @AI(typewright-v1 TW-7 overloads slice 2, on the owner's ruling "Supplied JS arguments (Recommended)"): NEW.

// Test: name the missing width directly on the class marker.
// Justification: lib.dom.d.ts declares one and three arguments only, and `new OfflineAudioContext(2, 44100)` would
// throw a TypeError where it runs, so no function may print it.
fn main() {
  let _ = typewright::rust::dom::webaudio::offline_audio_context::OfflineAudioContext::new_2;
}
