//! Test: A missing list item cannot be used as a node.
//! Justification: An out-of-bounds item returns null.
//!
//! Revision History
//! - 2026-11-29T19:24:18Z @AI(typewright-v1 TW-7 collections, on the owner's ruling "One tree, checked"): NEW.

type Node = typewright::rust::dom::core::node::Node;
type List = typewright::rust::dom::core::node_list_of::NodeListOf<Node>;
type Ex<'s,T> = typewright::rust::ex::Ex<'s,T>;

fn check<'s>(list: Ex<'s,List>, index: Ex<'s,typewright::rust::ts_number::TsNumber>) {
  let _: Ex<'s,Node> = list.item(&index).unwrap();
}

fn main() {}
