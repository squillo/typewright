//! `read_effects`: the effects log as the run left it, in the core's `EffectLog`.
//!
//! Every row must be a kind this harness records and an API the core names; a row that is neither is a
//! harness defect and fails the session rather than being dropped, because a dropped effect would make a
//! vector that expects it fail for a reason nobody could see.
//!
//! Revision History
//! - 2026-10-24T03:00:00Z @AI(typewright-v1 P1): NEW.
//! - 2026-10-24T23:20:00Z @AI(typewright-v1 P1): `fetch_request` rows (kind, method, URL, body flag, body: 5
//!   cells); the body flag keeps an empty body apart from no body.
//! - 2026-10-24T21:00:00Z @AI(typewright-v1 P1): rows have a width now (a navigation is 3 cells, an HTML sink
//!   write is 4: kind, API, position, markup); a known kind with the wrong width is the same defect as an
//!   unknown kind.
//! - 2026-10-24T23:58:00Z @AI(typewright-v1 P1): unit tests.
//! - 2026-10-25T11:20:00Z @AI(typewright-v1 P1): a test of the navigation and sink row WIDTHS, short and long (the sink-host gate found `H24` and `H25` survived: only the fetch row's width was tested).
//! - 2026-11-20T14:06:29Z @AI(typewright-v1 TW-10 E4, the neutral binding toolkit): the test world is cited at its new home, `crate::test_world` (it was in `crate::dom`); no behaviour changed.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The recorded effects, in the order they happened.
pub fn read_effects(
  context: &mut boa_engine::Context,
) -> std::result::Result<
  typewright::domain::vectors::host::effect_log::EffectLog,
  crate::harness_error::HarnessError,
> {
  let fail = |message: std::string::String| crate::harness_error::HarnessError::Context { message };
  let described = |error: boa_engine::JsError, context: &mut boa_engine::Context| {
    crate::harness_error::HarnessError::Context {
      message: crate::describe_error::describe_error(&error, context),
    }
  };
  let effects = crate::host::registry::entry("effects", context)
    .and_then(boa_engine::object::builtins::JsArray::from_object)
    .map_err(|error| described(error, context))?;
  let length = effects
    .length(context)
    .map_err(|error| described(error, context))?;
  let mut log = typewright::domain::vectors::host::effect_log::EffectLog::empty();
  for index in 0..length {
    let row = effects
      .get(index, context)
      .and_then(|value| {
        value
          .as_object()
          .ok_or_else(|| crate::host::type_error::type_error("an effect row is not an array"))
      })
      .and_then(boa_engine::object::builtins::JsArray::from_object)
      .map_err(|error| described(error, context))?;
    let width = row
      .length(context)
      .map_err(|error| described(error, context))?;
    let mut cells = std::vec::Vec::new();
    for at in 0..width {
      let cell = row
        .get(at, context)
        .and_then(|value| value.to_string(context))
        .map(|text| text.to_std_string_escaped())
        .map_err(|error| described(error, context))?;
      cells.push(cell);
    }
    match cells.first().map(std::string::String::as_str) {
      std::option::Option::Some("navigation") if cells.len() == 3 => {
        let api =
          typewright::domain::vectors::host::navigation_api::NavigationApi::from_js_name(&cells[1])
            .ok_or_else(|| {
              fail(std::format!(
                "an effect names an unknown navigation API `{}`",
                cells[1]
              ))
            })?;
        log.effects.push(
          typewright::domain::vectors::host::host_effect::HostEffect::navigation(api, &cells[2]),
        );
      }
      std::option::Option::Some("html_sink") if cells.len() == 4 => {
        let api =
          typewright::domain::vectors::host::html_sink_api::HtmlSinkApi::from_js_name(&cells[1])
            .ok_or_else(|| {
              fail(std::format!(
                "an effect names an unknown HTML sink API `{}`",
                cells[1]
              ))
            })?;
        let position = if cells[2].is_empty() {
          std::option::Option::None
        } else {
          std::option::Option::Some(
            typewright::domain::vectors::host::adjacent_position::AdjacentPosition::from_js_name(
              &cells[2],
            )
            .ok_or_else(|| {
              fail(std::format!(
                "an effect names an unknown insertion position `{}`",
                cells[2]
              ))
            })?,
          )
        };
        log.effects.push(
          typewright::domain::vectors::host::host_effect::HostEffect::html_sink_write_with_position(
            api, position, &cells[3],
          ),
        );
      }
      std::option::Option::Some("fetch_request") if cells.len() == 5 => {
        let method =
          typewright::domain::vectors::host::fetch_method::FetchMethod::from_request(&cells[1])
            .ok_or_else(|| {
              fail(std::format!(
                "an effect names an unknown fetch method `{}`",
                cells[1]
              ))
            })?;
        let body = match cells[3].as_str() {
          "1" => std::option::Option::Some(cells[4].as_str()),
          "0" => std::option::Option::None,
          other => {
            return std::result::Result::Err(fail(std::format!(
              "a fetch request has a body flag that is neither 1 nor 0: `{other}`"
            )));
          }
        };
        log.effects.push(
          typewright::domain::vectors::host::host_effect::HostEffect::fetch_request(
            method, &cells[2], body,
          ),
        );
      }
      other => {
        return std::result::Result::Err(fail(std::format!(
          "an effect of unknown kind or width: kind {other:?}, {} cell(s)",
          cells.len()
        )));
      }
    }
  }
  std::result::Result::Ok(log)
}

#[cfg(test)]
mod tests {
  type Method = typewright::domain::vectors::host::fetch_method::FetchMethod;
  type Effect = typewright::domain::vectors::host::host_effect::HostEffect;

  fn defect(
    result: std::result::Result<
      typewright::domain::vectors::host::effect_log::EffectLog,
      crate::harness_error::HarnessError,
    >,
  ) -> std::string::String {
    match result {
      std::result::Result::Err(crate::harness_error::HarnessError::Context { message }) => message,
      other => std::panic!("expected a harness defect, got {other:?}"),
    }
  }

  #[test]
  fn fetch_requests_read_back_with_the_body_kept_apart_from_no_body() -> boa_engine::JsResult<()> {
    // Test: a recorded POST with a body, a GET with none and a POST with the empty body read back as the
    // three `FetchRequest` effects the core builds, in order.
    // Justification: the log's `body: Option<String>` distinguishes `None` from `Some("")`; a reader that
    // treated an empty cell as "no body" would make a vector's `Some("")` expectation unreachable.
    let mut world = crate::test_world::world();
    for (method, url, body) in [
      (Method::Post, "https://example.test/a", Some("{\"a\":1}")),
      (Method::Get, "https://example.test/b", None),
      (Method::Post, "https://example.test/c", Some("")),
    ] {
      crate::host::record_fetch_request::record_fetch_request(
        method,
        url,
        body,
        &mut world.context,
      )?;
    }
    let log = match super::read_effects(&mut world.context) {
      std::result::Result::Ok(log) => log,
      std::result::Result::Err(error) => std::panic!("{error:?}"),
    };
    std::assert_eq!(
      log.effects,
      std::vec![
        Effect::fetch_request(Method::Post, "https://example.test/a", Some("{\"a\":1}")),
        Effect::fetch_request(Method::Get, "https://example.test/b", None),
        Effect::fetch_request(Method::Post, "https://example.test/c", Some("")),
      ]
    );
    std::result::Result::Ok(())
  }

  #[test]
  fn a_fetch_row_the_core_cannot_name_is_a_defect() {
    // Test: an unknown method, a body flag that is neither `1` nor `0`, a row one cell short, and an unknown
    // kind each fail the read, with the reason named.
    // Justification: an effect dropped silently would make a vector that expects it fail for a reason nobody
    // could see; every row this reader cannot decode is a host defect, reported as one.
    for (cells, wanted) in [
      (
        std::vec!["fetch_request", "BREW", "u", "0", ""],
        "unknown fetch method `BREW`",
      ),
      (
        std::vec!["fetch_request", "GET", "u", "yes", ""],
        "neither 1 nor 0: `yes`",
      ),
      (
        std::vec!["fetch_request", "GET", "u", "0"],
        "unknown kind or width",
      ),
      (std::vec!["teleport", "x"], "unknown kind or width"),
    ] {
      let mut world = crate::test_world::world();
      crate::test_world::push_registry_row("effects", &cells, &mut world.context);
      let message = defect(super::read_effects(&mut world.context));
      std::assert!(message.contains(wanted), "{cells:?}: {message}");
    }
  }

  #[test]
  fn a_navigation_or_sink_row_of_the_wrong_width_is_a_defect_and_the_right_width_reads() {
    // Test: a navigation row is exactly 3 cells and a sink-write row exactly 4: one cell short or one too many
    // is a defect ("unknown kind or width") for each, and the well-formed rows read back as the effects they
    // record.
    // Justification: a width is how this reader tells a known kind from a corrupted row. Without a test of
    // BOTH sides, a reader that accepted any width for a known kind read a short row out of bounds (a panic)
    // and read a long one silently, dropping its extra cell: the mutation gate found both (`H24`, `H25`).
    for cells in [
      std::vec!["navigation", "location.assign"],
      std::vec![
        "navigation",
        "location.assign",
        "https://example.test/n",
        "extra"
      ],
      std::vec!["html_sink", "innerHTML", ""],
      std::vec!["html_sink", "innerHTML", "", "<b>x</b>", "extra"],
    ] {
      let mut world = crate::test_world::world();
      crate::test_world::push_registry_row("effects", &cells, &mut world.context);
      let message = defect(super::read_effects(&mut world.context));
      std::assert!(
        message.contains("unknown kind or width"),
        "{cells:?}: {message}"
      );
    }
    let mut world = crate::test_world::world();
    crate::test_world::push_registry_row(
      "effects",
      &["navigation", "location.assign", "https://example.test/n"],
      &mut world.context,
    );
    crate::test_world::push_registry_row(
      "effects",
      &["html_sink", "innerHTML", "", "<b>x</b>"],
      &mut world.context,
    );
    let log = match super::read_effects(&mut world.context) {
      std::result::Result::Ok(log) => log,
      std::result::Result::Err(error) => std::panic!("{error:?}"),
    };
    std::assert_eq!(
      log.effects,
      std::vec![
        Effect::navigation(
          typewright::domain::vectors::host::navigation_api::NavigationApi::Assign,
          "https://example.test/n"
        ),
        Effect::html_sink_write(
          typewright::domain::vectors::host::html_sink_api::HtmlSinkApi::InnerHtml,
          "<b>x</b>"
        ),
      ]
    );
  }
}
