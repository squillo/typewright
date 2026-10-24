//! `write_cookies`: replace the document's cookies with `pairs`.
//!
//! Revision History
//! - 2026-10-24T03:15:00Z @AI(PRD-875-EXT P1): NEW.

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
  crate::dom::hidden::set(
    document,
    "__cookies",
    boa_engine::JsValue::from(cookies),
    context,
  )
}
