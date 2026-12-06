//! `aria_attribute`: the content attribute an `ARIA_REFLECTED` property reflects, by ARIA's reflection rule.
//!
//! An `aria*` property reflects `aria-` followed by the rest of its name in lower case: `ariaPressed` is
//! `aria-pressed` and `ariaColIndexText` is `aria-colindextext`. `role` reflects `role`. The rule is named once, here,
//! so no property has a hand-written attribute name; every one of the 43 `aria*` names of lib.dom.d.ts 6.0.3 follows
//! it (none has an attribute that splits its words with a hyphen). The result is lower case, as the attribute table
//! keeps every name.
//!
//! Revision History
//! - 2026-12-01T01:48:46Z @AI(typewright-v1 G4 ARIA state, on the owner's ruling "Generated ARIA properties (Recommended)"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The attribute `property` reflects.
pub fn aria_attribute(property: &str) -> std::string::String {
  match property.strip_prefix("aria") {
    std::option::Option::Some(rest) => std::format!("aria-{}", rest.to_ascii_lowercase()),
    std::option::Option::None => std::string::String::from(property),
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn an_aria_property_reflects_aria_hyphen_its_rest_in_lower_case_and_role_reflects_role() {
    // Test: `ariaPressed` is `aria-pressed`, `ariaColIndexText` is `aria-colindextext`, `ariaExpanded` is
    // `aria-expanded` and `role` is `role`.
    // Justification: ARIA's reflection rule names each attribute from its property; a missing hyphen, a name left in
    // its camel case or `aria-role` would reflect an attribute no page or assistive technology reads.
    std::assert_eq!(super::aria_attribute("ariaPressed"), "aria-pressed");
    std::assert_eq!(
      super::aria_attribute("ariaColIndexText"),
      "aria-colindextext"
    );
    std::assert_eq!(super::aria_attribute("ariaExpanded"), "aria-expanded");
    std::assert_eq!(super::aria_attribute("role"), "role");
  }
}
