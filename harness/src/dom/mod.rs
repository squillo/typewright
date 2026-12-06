//! The DOM host: a minimal DOM bound into Boa with its safe APIs (the design book ch15 §527).
//!
//! Elements are ordinary Boa objects with real prototype chains (so `instanceof` is genuine); their
//! state is in non-enumerable own properties (`crate::bind::hidden`); every method is a plain native function acting
//! on `this`. Each Boa context owns its DOM state and weak live-range registry. Selectors use the exact
//! grammar of `crate::selector`; anything else is refused.
//!
//! Revision History
//! - 2026-12-04T00:59:32Z @AI(typewright-v1 G10, on the owner's ruling "BOTH IN PARALLEL"): Bind default cancellation on keyboard events.
//! - 2026-10-23T15:38:18Z @AI(typewright-v1 P1): NEW.
//! - 2026-10-24T15:40:00Z @AI(typewright-v1 P1): `install_window` declared.
//! - 2026-10-24T17:10:00Z @AI(typewright-v1 P1): the attribute surface declared: `classList` (`DOMTokenList`),
//!   `className` and `id` (reflected attributes), `removeAttribute`, `hasAttribute`, `getElementById`.
//! - 2026-10-24T20:30:00Z @AI(typewright-v1 P1): `element_matches` declared (`Element.matches`).
//! - 2026-10-24T22:00:00Z @AI(typewright-v1 P1): the TREE declared: text nodes and fragments (`make_text`, `make_fragment`, `create_text_node`, `create_document_fragment`), the one validated insert (`insert_node`, `link_node`, `unlink_node`, `write_children`, `sibling_of`, `node_kind`), `insertBefore`, `removeChild`, `cloneNode`, and the `Node` / `Text` accessors (`parentNode`, `firstChild`, `lastChild`, `nextSibling`, `previousSibling`, `nodeType`, `nodeName`, `textContent`, `data`).
//! - 2026-10-24T21:30:00Z @AI(typewright-v1 P1): `NodeList` declared: `make_node_list`, `node_list_item`, `install_node_list`, `query_selector_all`.
//! - 2026-10-24T21:15:00Z @AI(typewright-v1 P1): the HTML sinks declared: `inner_html_set` and `inner_html_get`,
//!   `outer_html_refuse`, `insert_adjacent_html`.
//! - 2026-11-20T14:06:29Z @AI(typewright-v1 TW-10 E4, the neutral binding toolkit): `arg_string`, `define_accessor`, `define_method`, `hidden`, `illegal_constructor`, `install_interface` and `this_object` moved to `crate::bind`, and `test_world` to the crate root; the rest cites them there.
//! - 2026-12-01T01:49:48Z @AI(typewright-v1 G4 ARIA state, on the owner's ruling "Generated ARIA properties (Recommended)"): the ARIA reflection declared, appended LAST: `aria_reflected` (the `string | null` properties of `ARIAMixin`), `aria_attribute` (the attribute each reflects), `aria_getter` and `aria_setter`.
//! - 2026-12-01T18:44:11Z @AI(typewright-v1 tour gap G9, on the owner's ruling "Typed list recursion (Recommended)"): `getElementsByName` and its live `NodeList` declared, appended LAST: `live_list_items` (what the list holds now), `live_list_get`, `live_list_has` and `live_list_refuse` (its proxy's traps), `make_live_node_list` and `get_elements_by_name`.
//! - 2026-12-01T20:39:22Z @AI(typewright-v1 tour gap G3, on the owner's ruling "Type Range now"): the host's `Range` declared, appended LAST: `make_range`, `range_receiver`, `create_range`, `select_node_contents` and `range_insert_node`.
//! - 2026-12-03T23:20:03Z @AI(typewright-v1 02, on the owner's ruling "Check before insert (Recommended)"): Wire live start tracking into the DOM host.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

pub mod add_event_listener;
pub mod append_child;
pub mod attributes_of;
pub mod boa_node;
pub mod call_listeners;
pub mod check_token;
pub mod checked_tokens;
pub mod children_of;
pub mod class_list_add;
pub mod class_list_contains;
pub mod class_list_element;
pub mod class_list_remove;
pub mod class_list_toggle;
pub mod clone_node;
pub mod clone_tree;
pub mod closest;
pub mod contains;
pub mod create_document_fragment;
pub mod create_element;
pub mod create_text_node;
pub mod descendants;
pub mod dispatch_event;
pub mod edge_child_getter;
pub mod element_matches;
pub mod exit_fullscreen;
pub mod exit_picture_in_picture;
pub mod exit_slot;
pub mod focus;
pub mod get_attribute;
pub mod get_class_list;
pub mod get_data;
pub mod get_element_by_id;
pub mod get_node_name;
pub mod get_node_type;
pub mod get_parent_node;
pub mod get_text_content;
pub mod has_attribute;
pub mod inner_html_get;
pub mod inner_html_set;
pub mod insert_adjacent_html;
pub mod insert_before;
pub mod insert_node;
pub mod install_accessors;
pub mod install_document;
pub mod install_dom;
pub mod install_methods;
pub mod install_node_accessors;
pub mod install_node_list;
pub mod install_window;
pub mod interfaces;
pub mod is_attached;
pub mod link_node;
pub mod listener;
pub mod listeners_of;
pub mod make_class_list;
pub mod make_element;
pub mod make_event;
pub mod make_fragment;
pub mod make_node_list;
pub mod make_text;
pub mod node_argument;
pub mod node_kind;
pub mod node_list_item;
pub mod node_receiver;
pub mod outer_html_refuse;
pub mod parse_selector;
pub mod parse_tokens;
pub mod pause;
pub mod phase;
pub mod play;
pub mod protos;
pub mod query_selector;
pub mod query_selector_all;
pub mod read_attribute;
pub mod read_class_tokens;
pub mod reflected;
pub mod reflected_getter;
pub mod reflected_setter;
pub mod remove_attribute;
pub mod remove_child;
pub mod request_fullscreen;
pub mod request_picture_in_picture;
pub mod serialize_tokens;
pub mod set_attribute;
pub mod set_data;
pub mod set_text_content;
pub mod sibling_getter;
pub mod sibling_of;
pub mod text_of;
pub mod unlink_node;
pub mod write_attribute;
pub mod write_children;
pub mod write_class_tokens;

// The `string | null` properties of lib.dom's `ARIAMixin`, which an element reflects as attributes.
pub mod aria_reflected;
// The attribute an ARIA property reflects, by ARIA's reflection rule.
pub mod aria_attribute;
// The getter of an ARIA property: the attribute's value, or `null`.
pub mod aria_getter;
// The setter of an ARIA property: a string sets the attribute, `null` removes it.
pub mod aria_setter;
// What a live `NodeList` of `getElementsByName` holds at the moment it is read.
pub mod live_list_items;
// The `get` trap of a live `NodeList`: an index and `length` from the document, the rest from its prototype.
pub mod live_list_get;
// The `has` trap of a live `NodeList`.
pub mod live_list_has;
// The trap of every operation on a live `NodeList` the host does not model: a `TypeError`.
pub mod live_list_refuse;
// A live `NodeList` of the document's elements with one name.
pub mod make_live_node_list;
// `document.getElementsByName(name)`: a live `NodeList`.
pub mod get_elements_by_name;
// typewright-v1 tour gap G3 (2026-12-01), the host's `Range`, appended LAST: a new range, starting at offset 0 of a node.
pub mod make_range;
// The receiver check of the `Range` methods.
pub mod range_receiver;
// `document.createRange()`.
pub mod create_range;
// `range.selectNodeContents(node)`.
pub mod select_node_contents;
// `range.insertNode(node)`.
pub mod range_insert_node;

// The weak range records in one context.
pub(crate) mod live_ranges;
// Retarget live starts on subtree removal.
pub(crate) mod retarget_ranges;
// The current start node of a range.
pub(crate) mod get_start_container;

// Cancel the default action of a keyboard event.
pub mod prevent_default;
