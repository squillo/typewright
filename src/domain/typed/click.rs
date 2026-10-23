//! `Click`: the `click` event, delivering a `MouseEvent`.
//!
//! Revision History
//! - 2026-10-22T14:50:00Z @AI(PRD-875-EXT TW-3): NEW.

/// The `click` event.
#[derive(Debug, Clone, Copy)]
pub struct Click;

impl crate::domain::typed::seal::Seal for Click {}

impl crate::domain::typed::event_key::EventKey for Click {
  type Event = crate::domain::typed::mouse_event::MouseEvent;

  const NAME: &'static str = "click";
}

#[cfg(test)]
mod tests {
  #[test]
  fn click_is_named_click() {
    // Test: the event name is `click`.
    // Justification: it is the string `addEventListener` receives.
    std::assert_eq!(
      <super::Click as crate::domain::typed::event_key::EventKey>::NAME,
      "click"
    );
  }
}
