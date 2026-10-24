//! `write_entries`: replace a storage area's entries with `pairs`.
//!
//! Revision History
//! - 2026-10-24T03:00:00Z @AI(PRD-875-EXT P1): NEW.

/// Makes `pairs`, in that order, the entries of `holder`.
pub fn write_entries(
  holder: &boa_engine::JsObject,
  pairs: &[(std::string::String, std::string::String)],
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<()> {
  let entries = boa_engine::object::builtins::JsArray::new(context)?;
  for (key, value) in pairs {
    let row = boa_engine::object::builtins::JsArray::from_iter(
      [
        boa_engine::JsValue::from(boa_engine::JsString::from(key.as_str())),
        boa_engine::JsValue::from(boa_engine::JsString::from(value.as_str())),
      ],
      context,
    );
    entries.push(row, context)?;
  }
  holder.set(
    boa_engine::JsString::from("entries"),
    boa_engine::JsValue::from(entries),
    true,
    context,
  )?;
  std::result::Result::Ok(())
}
