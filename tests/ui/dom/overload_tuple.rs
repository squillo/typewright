//! A parameter destination does not accept the node overload's third argument.
//!
//! Revision History
//! - 2026-11-29T20:13:25Z @AI(typewright-v1 TW-7 overloads, on the owner's ruling "Supplied JS arguments (Recommended)"): NEW.

// Test: combine the parameter destination with the node-only input index.
// Justification: independently unioning argument positions would accept this fabricated tuple.
fn mixed<'s>(node: &typewright::rust::ex::Ex<'s, typewright::rust::dom::webaudio::audio_node::AudioNode>,
             param: &typewright::rust::ex::Ex<'s, typewright::rust::dom::webaudio::audio_param::AudioParam>,
             index: &typewright::rust::ex::Ex<'s, typewright::rust::ts_number::TsNumber>) {
  let _ = typewright::rust::dom::webaudio::audio_node::AudioNodeMembers::connect_3(node, param, index, index);
}

fn main() {}
