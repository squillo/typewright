//! `document.cookie = '...'` (the setter): apply one assignment to the jar.
//!
//! A set replaces a cookie of the same name IN PLACE (it keeps its position, as a browser keeps its
//! creation time) or appends a new one; a delete removes it; an ignored assignment does nothing. See
//! `cookie_assignment` for what is read and what is refused.
//!
//! Revision History
//! - 2026-10-24T03:15:00Z @AI(typewright-v1 P1): NEW.
//! - 2026-11-20T14:06:29Z @AI(typewright-v1 TW-10 E4, the neutral binding toolkit): the binding toolkit is cited at its new home, `crate::bind` (it was in `crate::dom`); no behaviour changed.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The native setter.
pub fn cookie_set(
  this: &boa_engine::JsValue,
  arguments: &[boa_engine::JsValue],
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<boa_engine::JsValue> {
  let document = crate::bind::this_object::this_object(this, "document.cookie")?;
  let text = crate::bind::arg_string::arg_string(arguments, 0, context)?;
  let assignment = crate::host::cookie_assignment::cookie_assignment(&text)
    .map_err(crate::host::type_error::type_error)?;
  let mut pairs = crate::host::read_cookies::read_cookies(&document, context)?;
  match assignment {
    crate::host::cookie_assignment::CookieAssignment::Set(name, value) => {
      match pairs.iter_mut().find(|(stored, _)| *stored == name) {
        std::option::Option::Some(slot) => slot.1 = value,
        std::option::Option::None => pairs.push((name, value)),
      }
    }
    crate::host::cookie_assignment::CookieAssignment::Delete(name) => {
      pairs.retain(|(stored, _)| *stored != name);
    }
    crate::host::cookie_assignment::CookieAssignment::Ignore => {}
  }
  crate::host::write_cookies::write_cookies(&document, &pairs, context)?;
  std::result::Result::Ok(boa_engine::JsValue::undefined())
}
