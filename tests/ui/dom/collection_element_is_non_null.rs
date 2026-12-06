//! Test: A list requires a non-null node element.
//! Justification: Every list annotation must satisfy its lib.dom bound.
//!
//! Revision History
//! - 2026-11-29T19:24:18Z @AI(typewright-v1 TW-7 collections, on the owner's ruling "One tree, checked"): NEW.

type Element = typewright::rust::nullable::Nullable<typewright::rust::element::Element>;
type List = typewright::rust::dom::core::node_list_of::NodeListOf<Element>;

fn main() {
  let _ = <List as typewright::rust::ty::Ty>::ts_type();
}
