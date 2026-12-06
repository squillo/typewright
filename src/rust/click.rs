//! `Click`: the `click` event, delivering a `MouseEvent`.
//!
//! Revision History
//! - 2026-10-22T14:50:00Z @AI(typewright-v1 TW-3): NEW.
//! - 2026-11-19T14:55:20Z @AI(typewright-v1, the typed layer's move, on the owner's rulings "Move and re-pin" and "Move now, first"): `src/domain/typed` is `src/rust`, and every `domain::typed` path is `rust` (path only; no behaviour change).
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The `click` event.
#[derive(Debug, Clone, Copy)]
pub struct Click;

impl crate::rust::seal::Seal for Click {}

impl crate::rust::event_key::EventKey for Click {
  type Event = crate::rust::mouse_event::MouseEvent;

  const NAME: &'static str = "click";
}

#[cfg(test)]
mod tests {
  #[test]
  fn click_is_named_click() {
    // Test: the event name is `click`.
    // Justification: it is the string `addEventListener` receives.
    std::assert_eq!(
      <super::Click as crate::rust::event_key::EventKey>::NAME,
      "click"
    );
  }
}
