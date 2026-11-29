//! The URL parser refuses a number.
//!
//! Revision History
//! - 2026-11-29T18:17:35Z @AI(PRD-875-EXT TW-7 string or URL, on Scott's ruling "Structural name (Recommended)"): NEW.

// Test: supply a number for the required address.
// Justification: adding an object arm must preserve the type check on string inputs.
fn wrong<'s>(
  class: &typewright::rust::ex::Ex<'s, typewright::rust::class_of::ClassOf<typewright::rust::dom::net::url::Url>>,
  number: &typewright::rust::ex::Ex<'s, typewright::rust::ts_number::TsNumber>,
) {
  let _ = class.can_parse(number, None);
}

fn main() {}
