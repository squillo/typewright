//! Connecting a node returns that destination's declared type.
//!
//! Revision History
//! - 2026-11-29T20:18:03Z @AI(typewright-v1 TW-7 overloads, on the owner's ruling "Supplied JS arguments (Recommended)"): NEW.

// Test: try to consume a node connection as a void expression.
// Justification: the two same-width destinations have different return contracts.
fn result<'s>(node: &typewright::rust::ex::Ex<'s, typewright::rust::dom::webaudio::audio_node::AudioNode>)
  -> Result<(), typewright::error::build_error::BuildError> {
  let connected = typewright::rust::dom::webaudio::audio_node::AudioNodeMembers::connect_1_node(node, node)?;
  let _: typewright::rust::ex::Ex<'s, typewright::rust::ts_void::TsVoid> = connected;
  Ok(())
}

fn main() {}
