//! `widen` reaches an ancestor only: an `HTMLInputElement` is not an `HTMLDivElement`.
//!
//! Revision History
//! - 2026-12-05T21:49:13Z @AI(PRD-875-EXT 20-widen, on Scott's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): NEW.

fn widen<'s>(
  input: &typewright::rust::ex::Ex<'s, typewright::rust::dom::html::html_input_element::HtmlInputElement>,
) {
  let _ = input.widen::<typewright::rust::dom::html::html_div_element::HtmlDivElement>();
}

fn main() {}
