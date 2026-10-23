//! The DOM host: a minimal DOM bound into Boa with its safe APIs (SQUILLO_BOOK ch15 §527).
//!
//! Elements are ordinary Boa objects with real prototype chains (so `instanceof` is genuine); their
//! state is in non-enumerable own properties (`hidden`); every method is a plain native function acting
//! on `this`. No unsafe code, no lock, no state outside the engine heap. Selectors are the exact
//! grammar of `crate::selector`; anything else is refused.
//!
//! Revision History
//! - 2026-10-23T15:38:18Z @AI(PRD-875-EXT P1): NEW.

pub mod add_event_listener;
pub mod append_child;
pub mod arg_string;
pub mod boa_node;
pub mod call_listeners;
pub mod children_of;
pub mod closest;
pub mod contains;
pub mod create_element;
pub mod define_method;
pub mod descendants;
pub mod dispatch_event;
pub mod exit_fullscreen;
pub mod exit_picture_in_picture;
pub mod exit_slot;
pub mod focus;
pub mod get_attribute;
pub mod hidden;
pub mod illegal_constructor;
pub mod install_document;
pub mod install_dom;
pub mod install_interface;
pub mod install_methods;
pub mod interfaces;
pub mod is_attached;
pub mod listener;
pub mod listeners_of;
pub mod make_element;
pub mod make_event;
pub mod parse_selector;
pub mod pause;
pub mod phase;
pub mod play;
pub mod protos;
pub mod query_selector;
pub mod request_fullscreen;
pub mod request_picture_in_picture;
pub mod set_attribute;
pub mod this_object;
