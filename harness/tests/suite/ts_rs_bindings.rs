//! ts-rs's shared declarations, RUN: `typewright::examples::shared_load`, whose types ts-rs declares and whose
//! decoder the serde trace builds, through the one Boa harness.
//!
//! The program imports `SharedPage` and `SharedItem` from ts-rs's bindings; the import is a type import, so its
//! JavaScript is the decoders and the listener alone. A good payload lists each name and shows the count; a payload
//! of the wrong shape takes the failure path (`Refused`) and lists nothing.
//!
//! Revision History
//! - 2026-12-09T03:32:09Z @AI(typewright-v1 ts-rs integration, on the owner's ruling "Build option A (Recommended)"): NEW.
//! - 2026-12-24T18:00:35Z @AI(typewright-v1 0.2.0 Phase D door, on the owner's ruling "Opaque output (Recommended)"): a `Script` constructor returns a `Program`, so this file reads one (a test that still needs the body model reads it through the transitional `module()`).

/// The error a vector fails with.
type Failure = crate::common::Failure;

/// A result or the failure.
type Made<T> = std::result::Result<T, Failure>;

/// The URL the program asks.
const SHARED_URL: &str = "https://example.test/v1/shared";

/// One vector on `module`: the one scripted answer (`status`, `body`), one click on `more`, and the `(list, note)`
/// texts the run must leave, with the one request it sends.
fn shared_vector(
  name: &str,
  module: &typewright::domain::ts_module::module::TsModule,
  status: u16,
  body: &str,
  shown: (&str, &str),
) -> Made<typewright::domain::vectors::round_trip_vector::RoundTripVector> {
  let reads: &[&[&str]] = &[&["list", "textContent"], &["note", "textContent"]];
  let mut session = crate::common::round_trip::session_of(
    crate::common::example_pages::load_more_page()?,
    module,
    crate::common::example_pages::clicks_then_probe(&["more"])?,
    reads,
  )?;
  session.host.fetch.rows = std::vec![typewright::domain::vectors::host::fetch_row::FetchRow::new(
    typewright::domain::vectors::host::fetch_method::FetchMethod::Get,
    SHARED_URL,
    status,
    body,
  )?];
  let expected = std::vec![
    crate::common::round_trip::found(&["list", "textContent"], serde_json::json!(shown.0))?,
    crate::common::round_trip::found(&["note", "textContent"], serde_json::json!(shown.1))?,
  ];
  let mut vector = crate::common::round_trip::expecting(name, session, expected);
  vector.expected.effects.effects = std::vec![
    typewright::domain::vectors::host::host_effect::HostEffect::fetch_request(
      typewright::domain::vectors::host::fetch_method::FetchMethod::Get,
      SHARED_URL,
      std::option::Option::None,
    )
  ];
  std::result::Result::Ok(vector)
}

/// Test: `shared_load`, printed as an ES module whose JavaScript keeps no import, run on the results page.
/// Vectors: (1) a good payload lists `ab` and shows `2`; (2) a payload whose `totalCount` is a string, (3) one whose
/// item has no `name`, and (4) one that is an array each show `Refused` and list nothing.
/// Justification: the owner's ruling: ts-rs owns the declarations and typewright adds the run-time proof; a payload
/// of the wrong shape must take the failure path even though the declaration came from ts-rs.
#[test]
fn a_shared_payload_decodes_and_a_wrong_shape_is_refused() -> Made<()> {
  let module = typewright::examples::shared_load::shared_load()?;
  let artifact = typewright::domain::compile_native::compile_native(module.module());
  std::assert!(
    artifact
      .ts()
      .starts_with("import type { SharedItem } from './bindings/SharedItem';\n")
  );
  std::assert!(!artifact.js().contains("import"), "{}", artifact.js());
  std::assert!(
    artifact.js().ends_with("})();\nexport {};\n"),
    "{}",
    artifact.js()
  );
  crate::common::round_trip::accept(std::vec![
    shared_vector(
      "shared_load: a good payload lists its names and shows its count",
      module.module(),
      200,
      r#"{"items":[{"name":"a"},{"name":"b"}],"totalCount":2}"#,
      ("ab", "2"),
    )?,
    shared_vector(
      "shared_load: a count that is a string is refused",
      module.module(),
      200,
      r#"{"items":[{"name":"a"}],"totalCount":"2"}"#,
      ("", "Refused"),
    )?,
    shared_vector(
      "shared_load: an item with no name is refused",
      module.module(),
      200,
      r#"{"items":[{"title":"a"}],"totalCount":1}"#,
      ("", "Refused"),
    )?,
    shared_vector(
      "shared_load: an array is refused",
      module.module(),
      200,
      r#"[{"name":"a"}]"#,
      ("", "Refused"),
    )?,
  ])
}
