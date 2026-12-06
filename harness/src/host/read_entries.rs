//! `read_entries`: a storage area's `(key, value)` pairs, in insertion order, out of its holder.
//!
//! Revision History
//! - 2026-10-24T03:00:00Z @AI(typewright-v1 P1): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The entries of `holder`, in the order they were first set.
pub fn read_entries(
  holder: &boa_engine::JsObject,
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<std::vec::Vec<(std::string::String, std::string::String)>> {
  let entries = boa_engine::object::builtins::JsArray::from_object(
    holder
      .get(boa_engine::JsString::from("entries"), context)?
      .as_object()
      .ok_or_else(|| crate::host::type_error::type_error("a storage area has no entries"))?,
  )?;
  let length = entries.length(context)?;
  let mut pairs = std::vec::Vec::new();
  for index in 0..length {
    let row = boa_engine::object::builtins::JsArray::from_object(
      entries
        .get(index, context)?
        .as_object()
        .ok_or_else(|| crate::host::type_error::type_error("a storage entry is not a pair"))?,
    )?;
    let key = row
      .get(0, context)?
      .to_string(context)?
      .to_std_string_escaped();
    let value = row
      .get(1, context)?
      .to_string(context)?
      .to_std_string_escaped();
    pairs.push((key, value));
  }
  std::result::Result::Ok(pairs)
}
