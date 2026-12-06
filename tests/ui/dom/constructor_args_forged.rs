//! Only a class marker's constructor functions make constructor arguments.
//!
//! Revision History
//! - 2026-11-29T22:01:46Z @AI(typewright-v1 TW-7 overloads slice 2, on the owner's ruling "Checked args to Block::construct (Recommended)"): NEW.

// Test: make `CtorArgs` for `OfflineAudioContext` from a hand-written operand list.
// Justification: there is no argument `Vec` and no "any constructor": arguments that skipped a width's parameter
// checks would print a `new` no declaration takes.
fn main() {
  let _ = typewright::rust::ctor_args::CtorArgs::<
    'static,
    typewright::rust::dom::webaudio::offline_audio_context::OfflineAudioContext,
  >::new(std::vec::Vec::new(), &[]);
}
