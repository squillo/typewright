//! `Listener`: one registered event listener, as stored on a node.
//!
//! Stored in the node's hidden `__listeners` array as `[type, function, capture]`, and read back as this
//! struct each time the node is dispatched through.
//!
//! Revision History
//! - 2026-10-23T15:41:48Z @AI(PRD-875-EXT P1): NEW.

/// A registered listener.
#[derive(Debug, Clone)]
pub struct Listener {
  /// The event type it listens for.
  pub event_type: std::string::String,
  /// The function to call.
  pub function: boa_engine::JsObject,
  /// Whether it was registered for the capture phase.
  pub capture: bool,
}
