//! `AttributeName`: a validated, lowercase HTML attribute name for a text or computed value.
//!
//! Three kinds of name are REFUSED here because each has its own typed door or none: a name starting with
//! `on` (an event handler is `Attribute::On`), the URL-bearing names (`Attribute::Url`), and `srcdoc`
//! (raw HTML). A `:` is outside the grammar, so no Svelte directive can be spelled.
//!
//! Revision History
//! - 2026-11-17T16:00:00Z @AI(PRD-875-EXT TW-11 L12): NEW.

/// A validated attribute name.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct AttributeName {
  /// The name, lowercase.
  text: std::string::String,
}

impl AttributeName {
  /// `name` as an attribute name, or why it is refused.
  ///
  /// ```
  /// let name = typewright::domain::svelte::attribute_name::AttributeName::new("aria-label")?;
  /// std::assert_eq!(name.as_str(), "aria-label");
  /// std::assert!(typewright::domain::svelte::attribute_name::AttributeName::new("onclick").is_err());
  /// # std::result::Result::<(), typewright::domain::svelte::svelte_error::SvelteError>::Ok(())
  /// ```
  pub fn new(
    name: &str,
  ) -> std::result::Result<AttributeName, crate::domain::svelte::svelte_error::SvelteError> {
    let shaped = name.starts_with(|first: char| first.is_ascii_lowercase())
      && name
        .chars()
        .all(|ch| ch.is_ascii_lowercase() || ch.is_ascii_digit() || ch == '-');
    if !shaped {
      return std::result::Result::Err(
        crate::domain::svelte::svelte_error::SvelteError::InvalidAttributeName {
          name: std::string::String::from(name),
        },
      );
    }
    let reserved = name.starts_with("on")
      || name == "srcdoc"
      || crate::domain::svelte::url_attribute::UrlAttribute::all()
        .iter()
        .any(|url| url.as_str() == name);
    if reserved {
      return std::result::Result::Err(
        crate::domain::svelte::svelte_error::SvelteError::ReservedAttributeName {
          name: std::string::String::from(name),
        },
      );
    }
    std::result::Result::Ok(AttributeName {
      text: std::string::String::from(name),
    })
  }

  /// The name.
  pub fn as_str(&self) -> &str {
    &self.text
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn a_plain_name_is_accepted_and_a_name_outside_the_grammar_is_refused() {
    // Test: `class`, `aria-label` and `data-x1` build; the empty name, a capital, a space, `=`, a quote,
    // `>` and a directive's `:` are `InvalidAttributeName`.
    // Justification: the name is printed bare before `=`; any of those characters would end it or start
    // another attribute.
    for name in ["class", "aria-label", "data-x1"] {
      std::assert!(super::AttributeName::new(name).is_ok(), "{name}");
    }
    for name in ["", "Class", "a b", "a=b", "a\"", "a>", "bind:value", "1a"] {
      std::assert!(
        std::matches!(
          super::AttributeName::new(name),
          std::result::Result::Err(
            crate::domain::svelte::svelte_error::SvelteError::InvalidAttributeName { .. }
          )
        ),
        "{name:?}"
      );
    }
  }

  #[test]
  fn handler_url_and_raw_html_names_are_reserved() {
    // Test: `onclick`, `onload`, `href`, `src`, `action`, `formaction` and `srcdoc` are
    // `ReservedAttributeName`.
    // Justification: each would let text become a script, a link target or markup without its typed check.
    for name in [
      "onclick",
      "onload",
      "href",
      "src",
      "action",
      "formaction",
      "srcdoc",
    ] {
      std::assert_eq!(
        super::AttributeName::new(name),
        std::result::Result::Err(
          crate::domain::svelte::svelte_error::SvelteError::ReservedAttributeName {
            name: std::string::String::from(name),
          }
        )
      );
    }
  }
}
