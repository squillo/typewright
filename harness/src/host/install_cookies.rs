//! `install_cookies`: seed the document's cookie jar and define `document.cookie`.
//!
//! The jar is a hidden `__cookies` array on the document (read and written by `read_cookies` and
//! `write_cookies`); `cookie` is an accessor property on the document whose getter and setter are
//! `cookie_get` and `cookie_set`. A seed with a repeated name follows the setter's rule: the last value
//! wins and the cookie keeps the position of its first write.
//!
//! Revision History
//! - 2026-10-24T03:15:00Z @AI(typewright-v1 P1): NEW.
//! - 2026-11-20T14:01:21Z @AI(typewright-v1 TW-10 E4, the per-environment world): the document is a parameter, the world's own (it was looked up in the DOM's registry), so the host names no DOM module.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Installs the cookie jar seeded from `env` on `document`, the world's document.
pub fn install_cookies(
  env: &typewright::domain::vectors::host::host_env::HostEnv,
  document: &boa_engine::JsObject,
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<()> {
  let mut pairs: std::vec::Vec<(std::string::String, std::string::String)> = std::vec::Vec::new();
  for cookie in &env.cookies.cookies {
    match pairs.iter_mut().find(|(stored, _)| stored == cookie.name()) {
      std::option::Option::Some(slot) => slot.1 = std::string::String::from(cookie.value()),
      std::option::Option::None => pairs.push((
        std::string::String::from(cookie.name()),
        std::string::String::from(cookie.value()),
      )),
    }
  }
  crate::host::write_cookies::write_cookies(document, &pairs, context)?;
  let getter = boa_engine::object::FunctionObjectBuilder::new(
    context.realm(),
    boa_engine::NativeFunction::from_fn_ptr(crate::host::cookie_get::cookie_get),
  )
  .name(boa_engine::JsString::from("get cookie"))
  .length(0)
  .constructor(false)
  .build();
  let setter = boa_engine::object::FunctionObjectBuilder::new(
    context.realm(),
    boa_engine::NativeFunction::from_fn_ptr(crate::host::cookie_set::cookie_set),
  )
  .name(boa_engine::JsString::from("set cookie"))
  .length(1)
  .constructor(false)
  .build();
  document.define_property_or_throw(
    boa_engine::JsString::from("cookie"),
    boa_engine::property::PropertyDescriptor::builder()
      .get(getter)
      .set(setter)
      .enumerable(true)
      .configurable(true),
    context,
  )?;
  std::result::Result::Ok(())
}
