//! `Listener`: one registered event listener, as stored on a node.
//!
//! Stored in the node's hidden `__listeners` array as `[type, function, capture]`, and read back as this
//! struct each time the node is dispatched through.
//!
//! Revision History
//! - 2026-10-23T15:41:48Z @AI(typewright-v1 P1): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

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
