//! `DomEvent`: a DOM event a kickoff dispatches at a node, as typed data.
//!
//! Closed over the events the generated seams listen for; a new event is a LAST-POSITION variant
//! (the design book ch15 §172), added when a seam needs it (the host's coverage is scoped by a census of
//! what the seams touch, §527). A vector never builds an event by script: it names one of these, and the
//! executor makes the event object, so every executor dispatches the same event.
//!
//! Revision History
//! - 2026-12-04T00:59:32Z @AI(typewright-v1 G10, on the owner's ruling "BOTH IN PARALLEL"): Dispatch a keyboard key and its repeat flag.
//! - 2026-10-23T15:41:02Z @AI(typewright-v1 P1): NEW. `Click`, `Ended`, `Play`.
//! - 2026-10-23T16:00:53Z @AI(typewright-v1 P1): variants named `MouseClick`, `MediaEnded`, `MediaPlay`, NOT `Click`, `Ended`, `Play`: those names are the typed layer's marker structs, and a shared name makes rustc print the markers with long paths, which reorders and changes the sealed-implementor sample in the `forge_a_type` compile-fail diagnostic (measured). Distinct names keep that pinned diagnostic stable.
//! - 2026-11-06T02:51:05Z @AI(typewright-v1 D0): data contracts. `type_name` returns each event's `EventKey::NAME` (`Click`, `Ended`, `Play`) instead of re-spelling the three names; the test that pins the spellings is unchanged.
//! - 2026-11-19T14:55:20Z @AI(typewright-v1, the typed layer's move, on the owner's rulings "Move and re-pin" and "Move now, first"): `src/domain/typed` is `src/rust`, and every `domain::typed` path is `rust` (path only; no behaviour change).
//! - 2026-12-05T21:49:13Z @AI(typewright-v1 20-widen, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): `FormChange`, appended last: a form control's bubbling, non-cancelable `change`, for the toggle's vector.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// An event to dispatch.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DomEvent {
  /// A `click` `MouseEvent`: it bubbles and can be cancelled.
  MouseClick {
    /// `MouseEvent.button`: 0 is the primary button.
    button: u8,
    /// `MouseEvent.metaKey`.
    meta_key: bool,
    /// `MouseEvent.ctrlKey`.
    ctrl_key: bool,
    /// `MouseEvent.shiftKey`.
    shift_key: bool,
    /// `MouseEvent.altKey`.
    alt_key: bool,
  },
  /// The media `ended` `Event`: it does NOT bubble, so only a capturing ancestor listener sees it.
  MediaEnded,
  /// The media `play` `Event`: it does NOT bubble.
  MediaPlay,
  /// A bubbling, cancelable keydown. Space has the key value " ".
  KeyDown {
    /// The key value delivered to the listener.
    key: &'static str,
    /// Whether the held key is repeating.
    repeat: bool,
  },
  /// A form control's `change` `Event`: it bubbles and cannot be cancelled. Named `FormChange`, not `Change`, for the
  /// reason the three above are not named after their markers. Appended last.
  FormChange,
}

impl DomEvent {
  /// The event's `type`, as a listener registers for it.
  pub const fn type_name(self) -> &'static str {
    match self {
      DomEvent::MouseClick { .. } => {
        <crate::rust::click::Click as crate::rust::event_key::EventKey>::NAME
      }
      DomEvent::MediaEnded => <crate::rust::ended::Ended as crate::rust::event_key::EventKey>::NAME,
      DomEvent::KeyDown { .. } => "keydown",
      DomEvent::MediaPlay => <crate::rust::play::Play as crate::rust::event_key::EventKey>::NAME,
      DomEvent::FormChange => "change",
    }
  }

  /// Whether the event bubbles.
  pub const fn bubbles(self) -> bool {
    match self {
      DomEvent::MouseClick { .. } | DomEvent::KeyDown { .. } => true,
      DomEvent::FormChange => true,
      DomEvent::MediaEnded | DomEvent::MediaPlay => false,
    }
  }

  /// A primary-button `click` with no modifier key: the plain click a user makes.
  pub const fn plain_click() -> DomEvent {
    DomEvent::MouseClick {
      button: 0,
      meta_key: false,
      ctrl_key: false,
      shift_key: false,
      alt_key: false,
    }
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn each_event_names_its_type_and_whether_it_bubbles() {
    // Test: a click bubbles and is "click"; ended and play do not bubble.
    // Justification: bubbling is what decides whether a non-capturing ancestor listener sees the event;
    // every executor must agree, so the answer lives in the data, not in each executor.
    std::assert_eq!(super::DomEvent::plain_click().type_name(), "click");
    std::assert!(super::DomEvent::plain_click().bubbles());
    std::assert_eq!(super::DomEvent::MediaEnded.type_name(), "ended");
    std::assert!(!super::DomEvent::MediaEnded.bubbles());
    std::assert_eq!(super::DomEvent::MediaPlay.type_name(), "play");
    std::assert!(!super::DomEvent::MediaPlay.bubbles());
  }

  #[test]
  fn the_plain_click_is_the_primary_button_with_no_modifier() {
    // Test: `plain_click` is button 0 and every modifier false.
    // Justification: the shipped click listener returns early on any other button or modifier, so the
    // "plain" click is the one that reaches the playing branch.
    std::assert_eq!(
      super::DomEvent::plain_click(),
      super::DomEvent::MouseClick {
        button: 0,
        meta_key: false,
        ctrl_key: false,
        shift_key: false,
        alt_key: false
      }
    );
  }
}
