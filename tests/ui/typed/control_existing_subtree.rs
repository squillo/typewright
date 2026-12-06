//! An arbitrary DOM handle cannot become a finished control.
//!
//! Revision History
//! - 2026-12-04T00:59:32Z @AI(typewright-v1 G10, on the owner's ruling "BOTH IN PARALLEL"): An arbitrary DOM handle cannot become a finished control.

type Control<'s> = typewright::rust::control::Control<'s>;
fn invalid(node: typewright::rust::ex::Ex<'_, typewright::rust::html_element::HtmlElement>) { let _ = Control::button(node); }
fn main() {}
