//! `html_attribute`: the names of the HTML attributes that example pages and the typed layer set.
//!
//! These are HTML attribute NAMES, not host members: `aria-hidden` is hyphenated, which
//! `MemberName` refuses, which is why they live apart from `host_member`. Each spelling lives HERE,
//! once, as a `const`. A builder or an example that needs an attribute writes the const and never
//! the string, so every page that sets the same attribute reads the same value and cannot drift
//! apart.
//!
//! Revision History
//! - 2026-11-08T20:45:32Z @AI(typewright-v1 W6 landing lane BC): NEW.
//! - 2026-11-09T01:28:59Z @AI(typewright-v1 W6 verify L3, applied by the orchestrator): the test const's `&'static str` is `&str` (clippy `redundant_static_lifetimes` under `-D warnings`, the same form `css_property` uses).
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// `aria-hidden`: hides an element from the accessibility tree.
pub const ARIA_HIDDEN: &str = "aria-hidden";

/// `inert`: makes an element and its subtree non-interactive and unfocusable.
pub const INERT: &str = "inert";

/// `popover`: marks an element as a popover.
pub const POPOVER: &str = "popover";

#[cfg(test)]
mod tests {
  const SPELLINGS: [&str; 3] = [super::ARIA_HIDDEN, super::INERT, super::POPOVER];

  fn is_kebab_case(name: &str) -> bool {
    !name.is_empty()
      && !name.starts_with('-')
      && !name.ends_with('-')
      && !name.contains("--")
      && name.chars().all(|c| c.is_ascii_lowercase() || c == '-')
  }

  #[test]
  fn each_attribute_is_spelled_as_html_spells_it() {
    // Test: the three names equal the HTML attribute spellings, character for character.
    // Justification: a wrong letter prints an attribute the browser ignores without an error; no
    // other test names which constant is wrong.
    std::assert_eq!(super::ARIA_HIDDEN, "aria-hidden");
    std::assert_eq!(super::INERT, "inert");
    std::assert_eq!(super::POPOVER, "popover");
  }

  #[test]
  fn each_attribute_is_lowercase_kebab_case() {
    // Test: every spelling is letters and single hyphens, with no leading or trailing hyphen.
    // Justification: HTML attribute names here are lowercase kebab-case; a camelCase spelling is
    // the DOM property form and is not the attribute name.
    for name in SPELLINGS {
      std::assert!(is_kebab_case(name), "`{name}` is not lowercase kebab-case");
    }
  }

  #[test]
  fn no_two_attributes_share_a_spelling() {
    // Test: the three spellings are pairwise distinct.
    // Justification: two consts for one spelling is the drift this module exists to prevent.
    for (i, a) in SPELLINGS.iter().enumerate() {
      for b in SPELLINGS.iter().skip(i + 1) {
        std::assert_ne!(a, b, "two consts share one spelling");
      }
    }
  }
}
