//! `AttributeName`: a validated, lowercase HTML attribute name for a text or computed value.
//!
//! Four kinds of name are REFUSED here because each has its own typed door or none: a name starting with
//! `on` (an event handler is `Attribute::On`), the single-URL names (`Attribute::Url`, the eleven of
//! `UrlAttribute`), `srcdoc` (raw HTML), and the names whose value is a LIST of URLs (`ping`, `srcset`,
//! `archive`), refused until a URL-list type exists. A `:` is outside the grammar, so no Svelte directive can be
//! spelled.
//!
//! Revision History
//! - 2026-11-17T16:00:00Z @AI(typewright-v1 TW-11 L12): NEW.
//! - 2026-11-18T16:47:00Z @AI(typewright-v1 TW-11, Svelte URL attributes, on the owner's ruling "Type single, refuse
//!   lists"): `ping`, `srcset` and `archive` reserved beside `srcdoc`; the URL names now number eleven.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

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
      || ["srcdoc", "ping", "srcset", "archive"].contains(&name)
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

  #[test]
  fn every_url_name_and_every_url_list_name_is_reserved() {
    // Test: each of `UrlAttribute`'s eleven names, and `ping`, `srcset` and `archive`, is
    // `ReservedAttributeName`; `data-src`, `citation` and `pings`, which only begin like one, build.
    // Justification: a single-URL name written as text would skip `UrlValue`'s scheme check, and a URL-list name
    // has no check at all yet; the near names show the refusal is by whole name, not by prefix.
    let list_names = ["ping", "srcset", "archive"];
    let url_names = crate::domain::svelte::url_attribute::UrlAttribute::all()
      .map(crate::domain::svelte::url_attribute::UrlAttribute::as_str);
    for name in url_names.iter().chain(list_names.iter()) {
      std::assert_eq!(
        super::AttributeName::new(name),
        std::result::Result::Err(
          crate::domain::svelte::svelte_error::SvelteError::ReservedAttributeName {
            name: std::string::String::from(*name),
          }
        ),
        "{name}"
      );
    }
    for name in ["data-src", "citation", "pings"] {
      std::assert!(super::AttributeName::new(name).is_ok(), "{name}");
    }
  }
}
