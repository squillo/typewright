//! `TagName`: a validated, lowercase HTML element name.
//!
//! A capitalised name is a Svelte COMPONENT, which this slice does not build, so the grammar is lowercase
//! only. The elements whose content is not ordinary text, or that enter foreign content, are refused: the
//! markup encoder's escapes do not mean the same thing inside them.
//!
//! Revision History
//! - 2026-11-17T16:00:00Z @AI(typewright-v1 TW-11 L12): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Elements refused in this slice: script and style, foreign content, and the raw-text elements.
const REFUSED: [&str; 11] = [
  "script",
  "style",
  "svg",
  "math",
  "iframe",
  "noembed",
  "noframes",
  "noscript",
  "plaintext",
  "xmp",
  "template",
];

/// The void elements: they take no children and no closing tag.
const VOID: [&str; 13] = [
  "area", "base", "br", "col", "embed", "hr", "img", "input", "link", "meta", "source", "track",
  "wbr",
];

/// A validated element name.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct TagName {
  /// The name, lowercase.
  text: std::string::String,
}

impl TagName {
  /// `name` as a tag name, or why it is refused.
  ///
  /// ```
  /// let tag = typewright::domain::svelte::tag_name::TagName::new("p")?;
  /// std::assert_eq!(tag.as_str(), "p");
  /// std::assert!(typewright::domain::svelte::tag_name::TagName::new("script").is_err());
  /// # std::result::Result::<(), typewright::domain::svelte::svelte_error::SvelteError>::Ok(())
  /// ```
  pub fn new(
    name: &str,
  ) -> std::result::Result<TagName, crate::domain::svelte::svelte_error::SvelteError> {
    let shaped = name.starts_with(|first: char| first.is_ascii_lowercase())
      && name
        .chars()
        .all(|ch| ch.is_ascii_lowercase() || ch.is_ascii_digit() || ch == '-');
    if !shaped {
      return std::result::Result::Err(
        crate::domain::svelte::svelte_error::SvelteError::InvalidTagName {
          name: std::string::String::from(name),
        },
      );
    }
    if REFUSED.contains(&name) {
      return std::result::Result::Err(
        crate::domain::svelte::svelte_error::SvelteError::RefusedTag {
          name: std::string::String::from(name),
        },
      );
    }
    std::result::Result::Ok(TagName {
      text: std::string::String::from(name),
    })
  }

  /// The name.
  pub fn as_str(&self) -> &str {
    &self.text
  }

  /// Whether the element is void (no children, no closing tag).
  pub fn is_void(&self) -> bool {
    VOID.contains(&self.text.as_str())
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn a_lowercase_name_is_accepted_and_anything_else_is_refused() {
    // Test: `p`, `h1` and `my-widget` build; the empty name, a capitalised one, one starting with a digit
    // and one holding a space, `>`, `/` or `:` are `InvalidTagName`.
    // Justification: a tag name is printed between `<` and the first space; any other character there
    // would end the tag or open an attribute.
    for name in ["p", "h1", "my-widget"] {
      std::assert!(super::TagName::new(name).is_ok(), "{name}");
    }
    for name in [
      "",
      "P",
      "Widget",
      "1a",
      "a b",
      "a>",
      "a/",
      "svelte:head",
      "-a",
    ] {
      std::assert_eq!(
        super::TagName::new(name),
        std::result::Result::Err(
          crate::domain::svelte::svelte_error::SvelteError::InvalidTagName {
            name: std::string::String::from(name),
          }
        ),
        "{name:?}"
      );
    }
  }

  #[test]
  fn script_style_foreign_and_raw_text_elements_are_refused_and_void_ones_are_known() {
    // Test: each refused tag is `RefusedTag`; `br` and `img` are void and `p` is not.
    // Justification: inside those elements escaped text is not read as text, or a script runs; a void
    // element printed with a closing tag is a parse error.
    for name in super::REFUSED {
      std::assert_eq!(
        super::TagName::new(name),
        std::result::Result::Err(
          crate::domain::svelte::svelte_error::SvelteError::RefusedTag {
            name: std::string::String::from(name),
          }
        )
      );
    }
    for (name, void) in [("br", true), ("img", true), ("p", false)] {
      std::assert_eq!(
        super::TagName::new(name).map(|tag| tag.is_void()),
        std::result::Result::Ok(void)
      );
    }
  }
}
