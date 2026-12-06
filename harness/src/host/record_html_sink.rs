//! `record_html_sink`: record that the script wrote `html` through the HTML sink `api`, at `position` if it has one.
//!
//! The markup is kept VERBATIM and never parsed (plan D9; the design book ch15 §527: HTML sink writes are
//! recorded, not parsed): what parsed markup does to a page is not something Boa can certify, so the log
//! holds the string the script passed and the vector compares it to the typed value the program was built
//! from. The row is `["html_sink", api, position, html]`, with an empty `position` for an API that has none.
//!
//! Revision History
//! - 2026-10-24T21:00:00Z @AI(typewright-v1 P1): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Appends a sink-write row to the effects log.
pub fn record_html_sink(
  api: typewright::domain::vectors::host::html_sink_api::HtmlSinkApi,
  position: std::option::Option<
    typewright::domain::vectors::host::adjacent_position::AdjacentPosition,
  >,
  html: &str,
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<()> {
  let effects = boa_engine::object::builtins::JsArray::from_object(crate::host::registry::entry(
    "effects", context,
  )?)?;
  let text = |value: &str| boa_engine::JsValue::from(boa_engine::JsString::from(value));
  let row = boa_engine::object::builtins::JsArray::from_iter(
    [
      text("html_sink"),
      text(api.js_name()),
      text(position.map_or("", |place| place.js_name())),
      text(html),
    ],
    context,
  );
  effects.push(row, context)?;
  std::result::Result::Ok(())
}
