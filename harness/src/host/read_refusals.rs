//! `read_refusals`: the refusals the host recorded, as the core's closed `Refusal` set, in the order they happened.
//!
//! Every row must be a kind this host records, with the fields that kind has, and (for a fetch) a method the core
//! knows; a row that is not is a harness defect and fails the session rather than being dropped, for the same
//! reason `read_effects` does: a dropped refusal would make a vector that expects it fail for a reason nobody
//! could see.
//!
//! Revision History
//! - 2026-10-24T23:20:00Z @AI(typewright-v1 P1): NEW.
//! - 2026-10-24T23:58:00Z @AI(typewright-v1 P1): unit tests.
//! - 2026-11-20T14:06:29Z @AI(typewright-v1 TW-10 E4, the neutral binding toolkit): the test world is cited at its new home, `crate::test_world` (it was in `crate::dom`); no behaviour changed.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The recorded refusals, in order.
pub fn read_refusals(
  context: &mut boa_engine::Context,
) -> std::result::Result<
  std::vec::Vec<typewright::domain::vectors::refusal::Refusal>,
  crate::harness_error::HarnessError,
> {
  let fail = |message: std::string::String| crate::harness_error::HarnessError::Context { message };
  let described = |error: boa_engine::JsError, context: &mut boa_engine::Context| {
    crate::harness_error::HarnessError::Context {
      message: crate::describe_error::describe_error(&error, context),
    }
  };
  let list = crate::host::registry::entry("refusals", context)
    .and_then(boa_engine::object::builtins::JsArray::from_object)
    .map_err(|error| described(error, context))?;
  let length = list
    .length(context)
    .map_err(|error| described(error, context))?;
  let mut refusals = std::vec::Vec::new();
  for index in 0..length {
    let row = list
      .get(index, context)
      .and_then(|value| {
        value
          .as_object()
          .ok_or_else(|| crate::host::type_error::type_error("a refusal row is not an array"))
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
    let method_of = |text: &str| {
      typewright::domain::vectors::host::fetch_method::FetchMethod::from_request(text).ok_or_else(
        || {
          fail(std::format!(
            "a refusal names an unknown fetch method `{text}`"
          ))
        },
      )
    };
    let refusal = match cells.first().map(std::string::String::as_str) {
      std::option::Option::Some("unscripted_fetch") if cells.len() == 3 => {
        typewright::domain::vectors::refusal::Refusal::UnscriptedFetch {
          method: method_of(&cells[1])?,
          url: cells[2].clone(),
        }
      }
      std::option::Option::Some("unknown_fetch_method") if cells.len() == 3 => {
        typewright::domain::vectors::refusal::Refusal::UnknownFetchMethod {
          method: cells[1].clone(),
          url: cells[2].clone(),
        }
      }
      std::option::Option::Some("unimplemented_host_api") if cells.len() == 2 => {
        typewright::domain::vectors::refusal::Refusal::UnimplementedHostApi {
          api: cells[1].clone(),
        }
      }
      other => {
        return std::result::Result::Err(fail(std::format!(
          "a refusal of unknown kind or width: kind {other:?}, {} cell(s)",
          cells.len()
        )));
      }
    };
    refusals.push(refusal);
  }
  std::result::Result::Ok(refusals)
}

#[cfg(test)]
mod tests {
  type Refusal = typewright::domain::vectors::refusal::Refusal;
  type Method = typewright::domain::vectors::host::fetch_method::FetchMethod;

  fn defect(
    result: std::result::Result<std::vec::Vec<Refusal>, crate::harness_error::HarnessError>,
  ) -> std::string::String {
    match result {
      std::result::Result::Err(crate::harness_error::HarnessError::Context { message }) => message,
      other => std::panic!("expected a harness defect, got {other:?}"),
    }
  }

  fn read(
    world: &mut crate::test_world::World,
  ) -> std::result::Result<std::vec::Vec<Refusal>, crate::harness_error::HarnessError> {
    super::read_refusals(&mut world.context)
  }

  #[test]
  fn a_host_that_refused_nothing_has_no_refusals()
  -> std::result::Result<(), crate::harness_error::HarnessError> {
    // Test: a fresh host reads back an empty list.
    // Justification: the empty list is the answer for every session that never refused; it must not be an
    // error and must not invent a row.
    let mut world = crate::test_world::world();
    std::assert_eq!(read(&mut world)?, std::vec::Vec::<Refusal>::new());
    std::result::Result::Ok(())
  }

  #[test]
  fn each_kind_reads_back_with_its_fields_in_the_order_it_was_recorded()
  -> std::result::Result<(), crate::harness_error::HarnessError> {
    // Test: an unscripted GET, an unknown method spelled `patch` (kept as written, not normalized), an
    // unimplemented host API and an unscripted POST read back as those four refusals, in that order.
    // Justification: the refusal list is part of a session's outcome; the core's variants carry exactly these
    // fields, and the order is the order the script asked for them.
    let mut world = crate::test_world::world();
    for cells in [
      ["unscripted_fetch", "GET", "https://example.test/a"].as_slice(),
      ["unknown_fetch_method", "patch", "https://example.test/b"].as_slice(),
      [
        "unimplemented_host_api",
        "fetch with a body that is not a string",
      ]
      .as_slice(),
      ["unscripted_fetch", "POST", "https://example.test/c"].as_slice(),
    ] {
      crate::test_world::push_registry_row("refusals", cells, &mut world.context);
    }
    std::assert_eq!(
      read(&mut world)?,
      std::vec![
        Refusal::UnscriptedFetch {
          method: Method::Get,
          url: "https://example.test/a".to_string()
        },
        Refusal::UnknownFetchMethod {
          method: "patch".to_string(),
          url: "https://example.test/b".to_string()
        },
        Refusal::UnimplementedHostApi {
          api: "fetch with a body that is not a string".to_string()
        },
        Refusal::UnscriptedFetch {
          method: Method::Post,
          url: "https://example.test/c".to_string()
        },
      ]
    );
    std::result::Result::Ok(())
  }

  #[test]
  fn a_row_of_an_unknown_kind_or_the_wrong_width_is_a_defect_not_a_dropped_refusal()
  -> std::result::Result<(), crate::harness_error::HarnessError> {
    // Test: an unknown kind, an empty row, and each known kind with one cell too few or too many fail the read
    // with "unknown kind or width".
    // Justification: a refusal dropped silently would make a vector that expects it fail for a reason nobody
    // could see; a row this reader does not understand is a defect of the host, reported as one.
    for cells in [
      std::vec!["brewed_coffee", "x"],
      std::vec![],
      std::vec!["unscripted_fetch", "GET"],
      std::vec!["unscripted_fetch", "GET", "u", "extra"],
      std::vec!["unknown_fetch_method", "patch"],
      std::vec!["unimplemented_host_api"],
      std::vec!["unimplemented_host_api", "a", "b"],
    ] {
      let mut world = crate::test_world::world();
      crate::test_world::push_registry_row("refusals", &cells, &mut world.context);
      let message = defect(read(&mut world));
      std::assert!(
        message.contains("unknown kind or width"),
        "{cells:?}: {message}"
      );
    }
    std::result::Result::Ok(())
  }

  #[test]
  fn an_unscripted_fetch_with_a_method_the_core_does_not_name_is_a_defect()
  -> std::result::Result<(), crate::harness_error::HarnessError> {
    // Test: `unscripted_fetch` with the method `BREW` fails the read, naming the method.
    // Justification: an UNSCRIPTED refusal is only ever recorded for a method that was already recognized, so
    // a row naming another is a corrupted registry, not a request the script made.
    let mut world = crate::test_world::world();
    crate::test_world::push_registry_row(
      "refusals",
      &["unscripted_fetch", "BREW", "https://example.test/a"],
      &mut world.context,
    );
    let message = defect(read(&mut world));
    std::assert!(message.contains("unknown fetch method `BREW`"), "{message}");
    std::result::Result::Ok(())
  }
}
