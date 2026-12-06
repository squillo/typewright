//! A URL object cannot be passed to Location.assign.
//!
//! Revision History
//! - 2026-11-29T18:17:35Z @AI(typewright-v1 TW-7 string or URL, on the owner's ruling "Structural name (Recommended)"): NEW.

// Test: look up the excluded operation on the generated Location member trait.
// Justification: the exclusions apply even when the input has already been parsed as a URL.
fn wrong<'s>(
  location: &typewright::rust::ex::Ex<'s, typewright::rust::dom::window::location::Location>,
  url: &typewright::rust::ex::Ex<'s, typewright::rust::dom::net::url::Url>,
) {
  let _ = <_ as typewright::rust::dom::window::location::LocationMembers>::assign(location, url);
}

fn main() {}
