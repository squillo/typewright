//! `live_list_refuse`: the trap of every operation on a live `NodeList` this host does not model.
//!
//! A live list is read by index, `length`, `item`, `forEach`, `entries`, `keys`, `values` and iteration, and those
//! go through `live_list_get` and `live_list_has`. Its own keys and property descriptors, a write, a definition and
//! a deletion would each need an answer that changes with the document; rather than give one that does not, the
//! host refuses them with a `TypeError`, so a script that leans on one fails here instead of passing on a state no
//! browser has. It guards `ownKeys`, `getOwnPropertyDescriptor`, `defineProperty` and `deleteProperty`; a write
//! needs no trap of its own, since an assignment asks the list for its own descriptor of the key first, and is
//! refused there.
//!
//! Revision History
//! - 2026-12-01T18:25:29Z @AI(typewright-v1 tour gap G9, on the owner's ruling "Typed list recursion (Recommended)"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The native trap: always a `TypeError` saying what a live list offers.
pub fn live_list_refuse(
  _handler: &boa_engine::JsValue,
  _arguments: &[boa_engine::JsValue],
  _context: &mut boa_engine::Context,
) -> boa_engine::JsResult<boa_engine::JsValue> {
  std::result::Result::Err(crate::host::type_error::type_error(
    "a live NodeList's own properties are not bound by this host (read it by index, length, item, forEach or iteration)",
  ))
}
