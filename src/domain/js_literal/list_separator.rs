//! The one separator the slice printers write between list items: a comma and one space.
//!
//! Every slice printer (`string_list`, `object_body`, `pair_rows`) separates items with this
//! constant, so the inline list layout has one home. It is the spelling every censused hand printer
//! these functions replace already writes (the browser extension's glue tables and the site
//! realizer's array printers, typewright-v1 plan §4 row 1), which is what lets a caller move onto them
//! with zero byte movement. Expanded multi-line layouts are the `TsModule` printer's (M1A), never
//! a second separator here.
//!
//! Revision History
//! - 2026-10-15T01:50:00Z @AI(typewright-v1 W0-A): NEW. `LIST_SEPARATOR`.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Written between two items of an inline list: `, `.
pub const LIST_SEPARATOR: &str = ", ";

#[cfg(test)]
mod tests {
  #[test]
  fn the_separator_is_a_comma_and_one_space() {
    // Test: the constant's bytes.
    // Justification: zero byte movement for every printer that adopts the slice printers depends on it.
    std::assert_eq!(super::LIST_SEPARATOR.as_bytes(), b", ");
  }
}
