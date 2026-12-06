//! A supplied width takes one value per position.
//!
//! Revision History
//! - 2026-11-29T20:13:25Z @AI(typewright-v1 TW-7 overloads, on the owner's ruling "Supplied JS arguments (Recommended)"): NEW.

// Test: omit the first coordinate and give the second.
// Justification: a hole would pass undefined to a required numeric parameter.
fn hole<'s>(element: &typewright::rust::ex::Ex<'s, typewright::rust::element::Element>,
            y: &typewright::rust::ex::Ex<'s, typewright::rust::ts_number::TsNumber>) {
  let _ = typewright::rust::dom::core::element::ElementMembers::scroll_to_2(element, None, y);
}

fn main() {}
