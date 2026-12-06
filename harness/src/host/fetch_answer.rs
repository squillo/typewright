//! `fetch_answer`: the scripted answer for a request, by the core's one matching rule.
//!
//! The rows were stored in the registry at install time as `[method, url, status, body]`. They are rebuilt into
//! the core's `FetchScript` (through `FetchRow::new`, which re-checks each) and asked `answer`, so the rule
//! (the FIRST row whose normalized method and resolved URL both equal the request's, byte for byte) lives in the
//! core and is not rewritten here. Returns the status and body of the row that answers, or `None`.
//!
//! Revision History
//! - 2026-10-24T23:20:00Z @AI(typewright-v1 P1): NEW.
//! - 2026-10-24T23:58:00Z @AI(typewright-v1 P1): unit tests.
//! - 2026-11-15T15:20:00Z @AI(typewright-v1 D3): returns the matched `FetchRow` (the `(status, body)` tuple is gone) and reads the row's headers from the registry's `fetch_row_headers` list, by the row's index. The tests' helper maps the row back to `(status, body)`, so no expected value changed.
//! - 2026-11-20T14:06:29Z @AI(typewright-v1 TW-10 E4, the neutral binding toolkit): the test world is cited at its new home, `crate::test_world` (it was in `crate::dom`); no behaviour changed.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The row that answers `method` on `url`, if any does: one type crosses, with its status, body and headers.
pub fn fetch_answer(
  method: typewright::domain::vectors::host::fetch_method::FetchMethod,
  url: &str,
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<std::option::Option<typewright::domain::vectors::host::fetch_row::FetchRow>>
{
  let list = boa_engine::object::builtins::JsArray::from_object(crate::host::registry::entry(
    "fetch_rows",
    context,
  )?)?;
  let length = list.length(context)?;
  // The rows' headers, by the same index; a row with no entry there (a list written without one) has none.
  let held = boa_engine::object::builtins::JsArray::from_object(crate::host::registry::entry(
    "fetch_row_headers",
    context,
  )?)?;
  let mut rows = std::vec::Vec::new();
  for index in 0..length {
    let row = boa_engine::object::builtins::JsArray::from_object(
      list
        .get(index, context)?
        .as_object()
        .ok_or_else(|| crate::host::type_error::type_error("a fetch row is not an array"))?,
    )?;
    let text =
      |at: u64, context: &mut boa_engine::Context| -> boa_engine::JsResult<std::string::String> {
        Ok(
          row
            .get(at, context)?
            .to_string(context)?
            .to_std_string_escaped(),
        )
      };
    let method_text = text(0, context)?;
    let row_url = text(1, context)?;
    let status = row.get(2, context)?.to_u32(context)?;
    let body = text(3, context)?;
    let headers = crate::host::header_pairs::from_value(&held.get(index, context)?, context)?;
    let row_method =
      typewright::domain::vectors::host::fetch_method::FetchMethod::from_request(&method_text)
        .ok_or_else(|| crate::host::type_error::type_error("a fetch row has an unknown method"))?;
    rows.push(
      typewright::domain::vectors::host::fetch_row::FetchRow::new(
        row_method,
        &row_url,
        u16::try_from(status).map_err(|_| {
          crate::host::type_error::type_error("a fetch row has a status out of range")
        })?,
        &body,
      )
      .map_err(|error| crate::host::type_error::type_error(&error.to_string()))?
      .with_headers(headers),
    );
  }
  let script = typewright::domain::vectors::host::fetch_script::FetchScript { rows };
  std::result::Result::Ok(script.answer(method, url).cloned())
}

#[cfg(test)]
mod tests {
  type Method = typewright::domain::vectors::host::fetch_method::FetchMethod;

  fn answer(
    world: &mut crate::test_world::World,
    method: Method,
    url: &str,
  ) -> boa_engine::JsResult<std::option::Option<(u16, std::string::String)>> {
    // The assertions below compare the status and the body, as they did before the row carried headers.
    std::result::Result::Ok(
      super::fetch_answer(method, url, &mut world.context)?
        .map(|row| (row.status(), std::string::String::from(row.body()))),
    )
  }

  fn served(status: u16, body: &str) -> std::option::Option<(u16, std::string::String)> {
    std::option::Option::Some((status, std::string::String::from(body)))
  }

  /// A row holding `cells`, as the registry stores one.
  fn cells(
    world: &mut crate::test_world::World,
    cells: std::vec::Vec<boa_engine::JsValue>,
  ) -> boa_engine::JsValue {
    boa_engine::JsValue::from(boa_engine::object::builtins::JsArray::from_iter(
      cells,
      &mut world.context,
    ))
  }

  /// Replaces the registry's rows with `rows`, as a corrupted registry would hold them.
  fn tamper(
    world: &mut crate::test_world::World,
    rows: std::vec::Vec<boa_engine::JsValue>,
  ) -> boa_engine::JsResult<()> {
    let list = boa_engine::object::builtins::JsArray::from_iter(rows, &mut world.context);
    crate::host::registry::object(&mut world.context)?.create_data_property_or_throw(
      boa_engine::JsString::from("fetch_rows"),
      boa_engine::JsValue::from(list),
      &mut world.context,
    )?;
    std::result::Result::Ok(())
  }

  fn string(text: &str) -> boa_engine::JsValue {
    boa_engine::JsValue::from(boa_engine::JsString::from(text))
  }

  #[test]
  fn the_first_row_that_matches_answers_and_the_status_and_body_come_with_it()
  -> boa_engine::JsResult<()> {
    // Test: with two GET rows for one URL the first answers (200, "one"); a 500 row and a null-body 204 row
    // answer with their own status and body (`""` for the 204).
    // Justification: the rule is the core's "first row that matches"; the pair returned is what `fetch`
    // turns into a `Response`, so the status and the body must be the matched row's own.
    let mut world = crate::test_world::world_serving(std::vec![
      crate::test_world::row(Method::Get, "https://example.test/a", 200, "one"),
      crate::test_world::row(Method::Get, "https://example.test/a", 500, "dup"),
      crate::test_world::row(Method::Get, "https://example.test/e", 500, "boom ☃"),
      crate::test_world::row(Method::Get, "https://example.test/n", 204, ""),
    ]);
    std::assert_eq!(
      answer(&mut world, Method::Get, "https://example.test/a")?,
      served(200, "one")
    );
    std::assert_eq!(
      answer(&mut world, Method::Get, "https://example.test/e")?,
      served(500, "boom ☃")
    );
    std::assert_eq!(
      answer(&mut world, Method::Get, "https://example.test/n")?,
      served(204, "")
    );
    std::result::Result::Ok(())
  }

  #[test]
  fn the_method_and_the_whole_url_must_match_byte_for_byte() -> boa_engine::JsResult<()> {
    // Test: a POST row answers a POST and not a GET, HEAD or DELETE; a different query, a trailing slash, a
    // different case in the path and a different host each answer nothing; no rows answers nothing.
    // Justification: there is no pattern, prefix or wildcard (the core's `FetchRow` contract), so a request
    // that differs in any byte is unscripted, and an empty script serves nothing.
    let mut world = crate::test_world::world_serving(std::vec![crate::test_world::row(
      Method::Post,
      "https://example.test/a",
      201,
      "two"
    ),]);
    std::assert_eq!(
      answer(&mut world, Method::Post, "https://example.test/a")?,
      served(201, "two")
    );
    for method in [Method::Get, Method::Head, Method::Delete] {
      std::assert_eq!(
        answer(&mut world, method, "https://example.test/a")?,
        std::option::Option::None
      );
    }
    for url in [
      "https://example.test/a?x=1",
      "https://example.test/a/",
      "https://example.test/A",
      "https://other.test/a",
    ] {
      std::assert_eq!(
        answer(&mut world, Method::Post, url)?,
        std::option::Option::None,
        "{url}"
      );
    }
    let mut empty = crate::test_world::world();
    std::assert_eq!(
      answer(&mut empty, Method::Get, "https://example.test/a")?,
      std::option::Option::None
    );
    std::result::Result::Ok(())
  }

  #[test]
  fn a_registry_row_the_core_refuses_is_a_type_error_not_a_served_answer()
  -> boa_engine::JsResult<()> {
    // Test: a row that is not an array, a one-cell row (its method reads as `1`), an unknown method, a status
    // outside `u16`, a status the core refuses (99), and a URL with no scheme each make the lookup throw a
    // `TypeError` that says which rule broke.
    // Justification: the rows are rebuilt through `FetchRow::new` on every lookup, so a corrupted registry
    // is refused by the core's own rules and never answers a request with a row nobody could have scripted.
    let url = "https://example.test/a";
    for (build, wanted) in [
      (
        std::vec![boa_engine::JsValue::from(1)],
        "a fetch row is not an array",
      ),
      (std::vec![string("1")], "a fetch row has an unknown method"),
      (
        std::vec![
          string("BREW"),
          string(url),
          boa_engine::JsValue::from(200),
          string("")
        ],
        "a fetch row has an unknown method",
      ),
      (
        std::vec![
          string("GET"),
          string(url),
          boa_engine::JsValue::from(70000),
          string("")
        ],
        "a fetch row has a status out of range",
      ),
      (
        std::vec![
          string("GET"),
          string(url),
          boa_engine::JsValue::from(99),
          string("")
        ],
        "outside 200..=599",
      ),
      (
        std::vec![
          string("GET"),
          string("/a"),
          boa_engine::JsValue::from(200),
          string("")
        ],
        "is relative",
      ),
    ] {
      let mut world = crate::test_world::world();
      // The first case is a row that is not an array at all; every other is an array of those cells.
      let row = if wanted == "a fetch row is not an array" {
        build[0].clone()
      } else {
        cells(&mut world, build)
      };
      tamper(&mut world, std::vec![row])?;
      let (kind, message) = crate::test_world::refusal(
        answer(&mut world, Method::Get, url).map(|_| boa_engine::JsValue::undefined()),
        &mut world.context,
      );
      std::assert_eq!(kind, "TypeError");
      std::assert!(message.contains(wanted), "{wanted:?} not in {message}");
    }
    std::result::Result::Ok(())
  }
}
