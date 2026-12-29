//! `css_property`: the names of the CSS properties that example pages and the typed layer set.
//!
//! These are CSS property NAMES, not host members: `MemberName` refuses the hyphenated ones
//! (`box-shadow`, `pointer-events`), which is why they live apart from `host_member`. Each
//! spelling lives HERE, once, as a `const`. A builder or an example that needs a property writes
//! the const and never the string, so every page that animates or styles the same property reads
//! the same value and cannot drift apart.
//!
//! Revision History
//! - 2026-11-08T20:45:32Z @AI(typewright-v1 W6 landing lane BC): NEW.
//! - 2026-11-08T22:55:00Z @AI(typewright-v1 W6 addendum to 207189): `BORDER_COLOR` (`border-color`) appended LAST, 14 consts in all; the pins and counts follow. One const per spelling: `border-color` did not exist (`BORDER` is the shorthand, `OUTLINE_COLOR` is another property).
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-28T19:22:15Z @AI(typewright-v1 0.2.0 overlay animate, at the STC lead's ask for the overlay's motions): `OPACITY` (`opacity`) and `SCALE` (`scale`) appended LAST, 16 consts in all; the spelling and distinctness tests list them.

/// `all`: the shorthand that stands for every property (as in `transition: all`).
pub const ALL: &str = "all";

/// `background`: the background shorthand.
pub const BACKGROUND: &str = "background";

/// `border`: the border shorthand, which the generator composes from a typed border block with
/// width, style and color.
pub const BORDER: &str = "border";

/// `box-shadow`: the shadow cast by an element's box.
pub const BOX_SHADOW: &str = "box-shadow";

/// `color`: the foreground (text) colour.
pub const COLOR: &str = "color";

/// `display`: the box's display type.
pub const DISPLAY: &str = "display";

/// `font-family`: the typeface list.
pub const FONT_FAMILY: &str = "font-family";

/// `height`: the height of the box.
pub const HEIGHT: &str = "height";

/// `outline-color`: the colour of an element's outline.
pub const OUTLINE_COLOR: &str = "outline-color";

/// `pointer-events`: whether the element is a target of pointer events.
pub const POINTER_EVENTS: &str = "pointer-events";

/// `transition`: the transition shorthand.
pub const TRANSITION: &str = "transition";

/// `translate`: the individual translate transform property.
pub const TRANSLATE: &str = "translate";

/// `width`: the width of the box.
pub const WIDTH: &str = "width";

/// `border-color`: the colour of all four borders (the longhand of the `border` shorthand).
pub const BORDER_COLOR: &str = "border-color";

/// `opacity`: how opaque the element is, from 0 (transparent) to 1.
pub const OPACITY: &str = "opacity";

/// `scale`: the individual scale transform property.
pub const SCALE: &str = "scale";

#[cfg(test)]
mod tests {
  const SPELLINGS: [&str; 16] = [
    super::ALL,
    super::BACKGROUND,
    super::BORDER,
    super::BOX_SHADOW,
    super::COLOR,
    super::DISPLAY,
    super::FONT_FAMILY,
    super::HEIGHT,
    super::OUTLINE_COLOR,
    super::POINTER_EVENTS,
    super::TRANSITION,
    super::TRANSLATE,
    super::WIDTH,
    super::BORDER_COLOR,
    super::OPACITY,
    super::SCALE,
  ];

  fn is_kebab_case(name: &str) -> bool {
    !name.is_empty()
      && !name.starts_with('-')
      && !name.ends_with('-')
      && !name.contains("--")
      && name.chars().all(|c| c.is_ascii_lowercase() || c == '-')
  }

  #[test]
  fn each_property_is_spelled_as_css_spells_it() {
    // Test: the sixteen names equal the CSS property spellings, character for character.
    // Justification: a wrong letter prints a style the browser ignores without an error; no
    // other test names which constant is wrong.
    std::assert_eq!(super::ALL, "all");
    std::assert_eq!(super::BACKGROUND, "background");
    std::assert_eq!(super::BORDER, "border");
    std::assert_eq!(super::BOX_SHADOW, "box-shadow");
    std::assert_eq!(super::COLOR, "color");
    std::assert_eq!(super::DISPLAY, "display");
    std::assert_eq!(super::FONT_FAMILY, "font-family");
    std::assert_eq!(super::HEIGHT, "height");
    std::assert_eq!(super::OUTLINE_COLOR, "outline-color");
    std::assert_eq!(super::POINTER_EVENTS, "pointer-events");
    std::assert_eq!(super::TRANSITION, "transition");
    std::assert_eq!(super::TRANSLATE, "translate");
    std::assert_eq!(super::WIDTH, "width");
    std::assert_eq!(super::BORDER_COLOR, "border-color");
    std::assert_eq!(super::OPACITY, "opacity");
    std::assert_eq!(super::SCALE, "scale");
  }

  #[test]
  fn each_property_is_lowercase_kebab_case() {
    // Test: every spelling is letters and single hyphens, with no leading or trailing hyphen.
    // Justification: CSS property names are lowercase kebab-case; a camelCase or snake_case
    // spelling is the DOM style-object form and is not a property name.
    for name in SPELLINGS {
      std::assert!(is_kebab_case(name), "`{name}` is not lowercase kebab-case");
    }
  }

  #[test]
  fn no_two_properties_share_a_spelling() {
    // Test: the sixteen spellings are pairwise distinct.
    // Justification: two consts for one spelling is the drift this module exists to prevent.
    for (i, a) in SPELLINGS.iter().enumerate() {
      for b in SPELLINGS.iter().skip(i + 1) {
        std::assert_ne!(a, b, "two consts share one spelling");
      }
    }
  }
}
