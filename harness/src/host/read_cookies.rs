//! `read_cookies`: the document's cookies as `(name, value)` pairs, in the order they were first set.
//!
//! Revision History
//! - 2026-10-24T03:15:00Z @AI(PRD-875-EXT P1): NEW.

/// The cookies held on `document`.
pub fn read_cookies(
  document: &boa_engine::JsObject,
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<std::vec::Vec<(std::string::String, std::string::String)>> {
  let cookies = boa_engine::object::builtins::JsArray::from_object(
    crate::dom::hidden::get(document, "__cookies", context)?
      .as_object()
      .ok_or_else(|| crate::host::type_error::type_error("the document has no cookie jar"))?,
  )?;
  let length = cookies.length(context)?;
  let mut pairs = std::vec::Vec::new();
  for index in 0..length {
    let row = boa_engine::object::builtins::JsArray::from_object(
      cookies
        .get(index, context)?
        .as_object()
        .ok_or_else(|| crate::host::type_error::type_error("a cookie is not a pair"))?,
    )?;
    let name = row
      .get(0, context)?
      .to_string(context)?
      .to_std_string_escaped();
    let value = row
      .get(1, context)?
      .to_string(context)?
      .to_std_string_escaped();
    pairs.push((name, value));
  }
  std::result::Result::Ok(pairs)
}
