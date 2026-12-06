//! `area_module`: the Rust module name of an area (`ui-events` is `ui_events`).
//!
//! Revision History
//! - 2026-11-21T08:21:34Z @AI(typewright-v1 TW-7 (c)-1, on the owner's rulings "Whole file, by area" and "Markers first"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The module name of the area `area`: its `-` are `_`.
pub fn area_module(area: &str) -> std::string::String {
  area.replace('-', "_")
}

#[cfg(test)]
mod tests {
  #[test]
  fn a_hyphen_is_an_underscore() {
    // Test: `ui-events` is `ui_events`, `credentials-payments` is `credentials_payments`, and `core` is itself.
    // Justification: the feature keeps the hyphen, and a module name cannot.
    std::assert_eq!(super::area_module("ui-events"), "ui_events");
    std::assert_eq!(
      super::area_module("credentials-payments"),
      "credentials_payments"
    );
    std::assert_eq!(super::area_module("core"), "core");
  }
}
