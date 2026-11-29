//! Test: A list requires a non-null node element.
//! Justification: Every list annotation must satisfy its lib.dom bound.
//!
//! Revision History
//! - 2026-11-29T19:24:18Z @AI(PRD-875-EXT TW-7 collections, on Scott's ruling "One tree, checked"): NEW.

type Element = typewright::rust::nullable::Nullable<typewright::rust::element::Element>;
type List = typewright::rust::dom::core::node_list_of::NodeListOf<Element>;

fn main() {
  let _ = <List as typewright::rust::ty::Ty>::ts_type();
}
