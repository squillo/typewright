//! A range replacement has no two-argument overload.
//!
//! Revision History
//! - 2026-11-29T20:13:25Z @AI(typewright-v1 TW-7 overloads, on the owner's ruling "Supplied JS arguments (Recommended)"): NEW.

// Test: name the missing width directly on the input trait.
// Justification: an optional slot would silently accept an invalid JavaScript call.
fn main() {
  type Input = typewright::rust::dom::html::html_input_element::HtmlInputElement;
  type Receiver = typewright::rust::ex::Ex<'static, Input>;
  let _ = <Receiver as typewright::rust::dom::html::html_input_element::HtmlInputElementMembers>::set_range_text_2;
}
