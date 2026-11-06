//! `host_member`: the names of the host members that example pages and the typed layer call.
//!
//! Each spelling lives HERE, once, as a `const`. A builder or an example that needs the member
//! writes the const and never the string, so the typed layer's `addEventListener` call and the
//! kit's `listen` read the same value and cannot drift apart. Event names are not here: each event
//! type owns its name (`typed::event_key::EventKey::NAME`, e.g. `Click`).
//!
//! Revision History
//! - 2026-11-06T01:05:04Z @AI(PRD-875-EXT D0): NEW. The string literals `"addEventListener"`, `"getElementById"`, `"fetch"`, `"setTimeout"` and `"clearTimeout"` were spelled at call sites in the examples and the typed layer; they are consts now.

/// `target.addEventListener(event, listener, capture)`: registers a listener on an event target.
pub const ADD_EVENT_LISTENER: &str = "addEventListener";

/// `document.getElementById(id)`: the element with that id, or `null`.
pub const GET_ELEMENT_BY_ID: &str = "getElementById";

/// The global `fetch(url)`: starts a network request and returns a promise of the response.
pub const FETCH: &str = "fetch";

/// The global `setTimeout(callback, milliseconds)`: schedules a callback and returns its timer.
pub const SET_TIMEOUT: &str = "setTimeout";

/// The global `clearTimeout(timer)`: cancels a scheduled callback.
pub const CLEAR_TIMEOUT: &str = "clearTimeout";

#[cfg(test)]
mod tests {
  type Outcome = std::result::Result<(), std::boxed::Box<dyn std::error::Error>>;

  #[test]
  fn each_member_is_spelled_as_the_platform_spells_it() {
    // Test: the five names equal the DOM and timer spellings, character for character.
    // Justification: a wrong letter prints a page that calls a member that does not exist; no
    // other test names which constant is wrong.
    std::assert_eq!(super::ADD_EVENT_LISTENER, "addEventListener");
    std::assert_eq!(super::GET_ELEMENT_BY_ID, "getElementById");
    std::assert_eq!(super::FETCH, "fetch");
    std::assert_eq!(super::SET_TIMEOUT, "setTimeout");
    std::assert_eq!(super::CLEAR_TIMEOUT, "clearTimeout");
  }

  #[test]
  fn each_member_is_a_name_the_model_accepts() -> Outcome {
    // Test: the model takes all five as member names and the three globals as identifiers.
    // Justification: the consts are the only place the spellings live, so each must build.
    for name in [
      super::ADD_EVENT_LISTENER,
      super::GET_ELEMENT_BY_ID,
      super::FETCH,
      super::SET_TIMEOUT,
      super::CLEAR_TIMEOUT,
    ] {
      crate::domain::ts_module::member_name::MemberName::new(name)?;
    }
    for name in [super::FETCH, super::SET_TIMEOUT, super::CLEAR_TIMEOUT] {
      crate::domain::js_literal::js_ident::JsIdent::new(name)?;
    }
    std::result::Result::Ok(())
  }
}
