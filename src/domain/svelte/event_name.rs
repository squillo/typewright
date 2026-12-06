//! `EventName`: a validated DOM event name for an `on<event>` handler attribute.
//!
//! Revision History
//! - 2026-11-17T16:00:00Z @AI(typewright-v1 TW-11 L12): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// A validated event name: lowercase ASCII letters only.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct EventName {
  /// The name, lowercase.
  text: std::string::String,
}

impl EventName {
  /// `name` as an event name, or `InvalidEventName`.
  ///
  /// ```
  /// let click = typewright::domain::svelte::event_name::EventName::new("click")?;
  /// std::assert_eq!(click.as_str(), "click");
  /// # std::result::Result::<(), typewright::domain::svelte::svelte_error::SvelteError>::Ok(())
  /// ```
  pub fn new(
    name: &str,
  ) -> std::result::Result<EventName, crate::domain::svelte::svelte_error::SvelteError> {
    match !name.is_empty() && name.chars().all(|ch| ch.is_ascii_lowercase()) {
      true => std::result::Result::Ok(EventName {
        text: std::string::String::from(name),
      }),
      false => std::result::Result::Err(
        crate::domain::svelte::svelte_error::SvelteError::InvalidEventName {
          name: std::string::String::from(name),
        },
      ),
    }
  }

  /// The name.
  pub fn as_str(&self) -> &str {
    &self.text
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn letters_only_are_an_event_name() {
    // Test: `click` and `keydown` build; the empty name, a capital, a digit, `-`, `:`, a space and `=`
    // are refused.
    // Justification: the name is printed directly after `on`; anything but letters could end the
    // attribute name or spell a directive.
    for name in ["click", "keydown"] {
      std::assert!(super::EventName::new(name).is_ok(), "{name}");
    }
    for name in ["", "Click", "key1", "key-down", "a:b", "a b", "a="] {
      std::assert_eq!(
        super::EventName::new(name),
        std::result::Result::Err(
          crate::domain::svelte::svelte_error::SvelteError::InvalidEventName {
            name: std::string::String::from(name),
          }
        ),
        "{name:?}"
      );
    }
  }
}
