//! `record_fetch_request`: record that the script made a `fetch` of `method` and `url`, with `body` if it sent one.
//!
//! Written for EVERY request that has a known method, before it is matched, so the log shows what was sent
//! whether a scripted row answered it or it was refused. The row is `["fetch_request", method, url, has_body,
//! body]`, where `has_body` is `"1"` or `"0"` so an empty body (`"1"`, `""`) stays different from no body.
//!
//! Revision History
//! - 2026-10-24T23:20:00Z @AI(typewright-v1 P1): NEW.
//! - 2026-10-24T23:58:00Z @AI(typewright-v1 P1): unit tests.
//! - 2026-11-20T14:06:29Z @AI(typewright-v1 TW-10 E4, the neutral binding toolkit): the test world is cited at its new home, `crate::test_world` (it was in `crate::dom`); no behaviour changed.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Appends a fetch-request row to the effects log.
pub fn record_fetch_request(
  method: typewright::domain::vectors::host::fetch_method::FetchMethod,
  url: &str,
  body: std::option::Option<&str>,
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<()> {
  let effects = boa_engine::object::builtins::JsArray::from_object(crate::host::registry::entry(
    "effects", context,
  )?)?;
  let text = |value: &str| boa_engine::JsValue::from(boa_engine::JsString::from(value));
  let row = boa_engine::object::builtins::JsArray::from_iter(
    [
      text("fetch_request"),
      text(method.as_str()),
      text(url),
      text(if body.is_some() { "1" } else { "0" }),
      text(body.unwrap_or("")),
    ],
    context,
  );
  effects.push(row, context)?;
  std::result::Result::Ok(())
}

#[cfg(test)]
mod tests {
  type Method = typewright::domain::vectors::host::fetch_method::FetchMethod;

  #[test]
  fn a_row_is_the_kind_the_method_the_url_a_body_flag_and_the_body() -> boa_engine::JsResult<()> {
    // Test: a POST with the body `b`, a GET with none, and a POST with the EMPTY body record
    // `[fetch_request, METHOD, url, 1|0, body]`, in order.
    // Justification: this is the layout `read_effects` decodes; the flag is what keeps "no body" apart from
    // "an empty body", which are different requests on the wire.
    let mut world = crate::test_world::world();
    super::record_fetch_request(
      Method::Post,
      "https://example.test/a",
      Some("b"),
      &mut world.context,
    )?;
    super::record_fetch_request(
      Method::Get,
      "https://example.test/b",
      None,
      &mut world.context,
    )?;
    super::record_fetch_request(
      Method::Post,
      "https://example.test/c",
      Some(""),
      &mut world.context,
    )?;
    std::assert_eq!(
      crate::test_world::registry_rows("effects", &mut world.context),
      std::vec![
        std::vec!["fetch_request", "POST", "https://example.test/a", "1", "b"],
        std::vec!["fetch_request", "GET", "https://example.test/b", "0", ""],
        std::vec!["fetch_request", "POST", "https://example.test/c", "1", ""],
      ]
    );
    std::result::Result::Ok(())
  }
}
