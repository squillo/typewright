//! `write_cookies`: replace the document's cookies with `pairs`.
//!
//! Revision History
//! - 2026-10-24T03:15:00Z @AI(typewright-v1 P1): NEW.
//! - 2026-11-20T14:06:29Z @AI(typewright-v1 TW-10 E4, the neutral binding toolkit): the binding toolkit is cited at its new home, `crate::bind` (it was in `crate::dom`); no behaviour changed.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Makes `pairs`, in that order, the cookies held on `document`.
pub fn write_cookies(
  document: &boa_engine::JsObject,
  pairs: &[(std::string::String, std::string::String)],
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<()> {
  let cookies = boa_engine::object::builtins::JsArray::new(context)?;
  for (name, value) in pairs {
    let row = boa_engine::object::builtins::JsArray::from_iter(
      [
        boa_engine::JsValue::from(boa_engine::JsString::from(name.as_str())),
        boa_engine::JsValue::from(boa_engine::JsString::from(value.as_str())),
      ],
      context,
    );
    cookies.push(row, context)?;
  }
  crate::bind::hidden::set(
    document,
    "__cookies",
    boa_engine::JsValue::from(cookies),
    context,
  )
}
