//! Test: A list of divs cannot widen to a list of nodes.
//! Justification: Every collection keeps its element proof.
//!
//! Revision History
//! - 2026-11-29T19:24:18Z @AI(typewright-v1 TW-7 collections, on the owner's ruling "One tree, checked"): NEW.

type List<T> = typewright::rust::dom::core::node_list_of::NodeListOf<T>;
type Div = typewright::rust::dom::html::html_div_element::HtmlDivElement;
type Node = typewright::rust::dom::core::node::Node;

fn wider<T: typewright::rust::extends::Extends<List<Node>>>() {}

fn main() {
  wider::<List<Div>>();
}
