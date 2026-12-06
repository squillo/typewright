//! A URL pattern input refuses a number.
//!
//! Revision History
//! - 2026-11-29T21:48:12Z @AI(typewright-v1 TW-7 string or URLPatternInit, on the owner's ruling "Structural name (Recommended)"): NEW.

// Test: supply a number for the optional input a URL pattern matches.
// Justification: only strings and URLPatternInit dictionaries may fill the pattern input.
fn wrong<'s>(
  pattern: &typewright::rust::ex::Ex<'s, typewright::rust::dom::net::url_pattern::UrlPattern>,
  number: &typewright::rust::ex::Ex<'s, typewright::rust::ts_number::TsNumber>,
) {
  let _ = typewright::rust::dom::net::url_pattern::UrlPatternMembers::test(pattern, number, None);
}

fn main() {}
