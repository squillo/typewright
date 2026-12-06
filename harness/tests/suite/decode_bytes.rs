//! The checked decoder of a byte list.
//!
//! Revision History
//! - 2026-12-03T21:13:35Z @AI(typewright-v1 G7, on the owner's ruling "Decoder from data model (Recommended)"): Compare list decoders with serde_json.
//! - 2026-12-03T21:41:02Z @AI(typewright-v1 G7, on the owner's ruling "Decoder from data model (Recommended)"): Exercise externally tagged payloads through the printer and Boa.
//! - 2026-12-03T23:22:48Z @AI(typewright-v1 G7 DEC, on the owner's instruction to build the recommended options ("get to work on the obvious")): Compare checked records and TypeError failures with serde_json.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

#[test]
fn json_byte_lists_agree_with_serde_with_the_numeric_spelling_exceptions()
-> Result<(), crate::common::Failure> {
  type E = typewright::domain::ts_module::expr::Expr;
  type S = typewright::domain::ts_module::stmt::Stmt;
  type T = typewright::domain::data_model::data_type::DataType;
  for (raw, spelling_exception) in [
    ("[]", false),
    ("[0,1,255]", false),
    ("[-1]", false),
    ("[256]", false),
    ("[0.5]", false),
    ("[null]", false),
    ("[true]", false),
    ("[\"7\"]", false),
    ("{}", false),
    ("null", false),
    ("[1.0]", true),
    ("[-0]", true),
  ] {
    let mut decoders = typewright::domain::data_model::decoders::Decoders::new(vec![]);
    let list = T::list(T::Scalar(
      typewright::domain::data_model::scalar::Scalar::U8,
    ));
    let decoder = decoders.need(&list)?;
    let mut body = decoders.statements();
    let parsed = crate::common::call(crate::common::name("JSON")?, "parse", vec![E::string(raw)])?;
    let checked = E::call(E::ident(decoder), vec![parsed, E::string("bytes")]);
    body.push(S::Try {
      block: vec![crate::common::set_global("decoded", checked)?],
      rest: typewright::domain::ts_module::try_rest::TryRest::Catch(
        typewright::domain::ts_module::try_rest::CatchClause {
          param: None,
          body: vec![crate::common::set_global("decoded", E::null())?],
        },
      ),
    });
    let rust = serde_json::from_str::<Vec<u8>>(raw);
    let expected = if spelling_exception {
      assert!(rust.is_err(), "{raw}");
      serde_json::json!([if raw == "[1.0]" { 1 } else { 0 }])
    } else {
      serde_json::to_value(rust.ok())?
    };
    assert_eq!(
      crate::common::read(body, &["decoded"])?,
      vec![expected],
      "{raw}"
    );
  }
  Ok(())
}

#[test]
fn a_map_decodes_each_result_and_refuses_malformed_external_tags()
-> Result<(), crate::common::Failure> {
  type T = typewright::domain::data_model::data_type::DataType;
  type E = typewright::domain::ts_module::expr::Expr;
  type S = typewright::domain::ts_module::stmt::Stmt;
  let data = T::map(T::result(
    T::Scalar(typewright::domain::data_model::scalar::Scalar::U8),
    T::Scalar(typewright::domain::data_model::scalar::Scalar::Str),
  ));
  for raw in [
    r#"{"a":{"Ok":2},"b":{"Err":"bad"}}"#,
    r#"{"a":{"Ok":256}}"#,
    r#"{"a":{"Ok":1,"Err":"extra"}}"#,
    r#"{"a":{"bad":1}}"#,
    r#"{"a":[]}"#,
    r#"{"a":null}"#,
    r#"{}"#,
  ] {
    let mut ds = typewright::domain::data_model::decoders::Decoders::new(vec![]);
    let name = ds.need(&data)?;
    let mut body = ds.statements();
    let parsed = crate::common::call(crate::common::name("JSON")?, "parse", vec![E::string(raw)])?;
    let checked = E::call(E::ident(name), vec![parsed, E::string("data")]);
    body.push(S::Try {
      block: vec![crate::common::set_global("decoded", checked)?],
      rest: typewright::domain::ts_module::try_rest::TryRest::Catch(
        typewright::domain::ts_module::try_rest::CatchClause {
          param: None,
          body: vec![crate::common::set_global("decoded", E::null())?],
        },
      ),
    });
    let rust = serde_json::from_str::<std::collections::BTreeMap<String, Result<u8, String>>>(raw);
    assert_eq!(
      crate::common::read(body, &["decoded"])?,
      vec![serde_json::to_value(rust.ok())?],
      "{raw}"
    );
  }
  Ok(())
}

// Shared source of the externally tagged enum.
#[path = "../../../tests/fixtures/decoder_enum.rs"]
mod decoder_enum;

#[test]
fn a_struct_payload_has_its_own_fields_checked_before_publication()
-> Result<(), crate::common::Failure> {
  type E = typewright::domain::ts_module::expr::Expr;
  type S = typewright::domain::ts_module::stmt::Stmt;
  for raw in [
    r#"{"Ok":{"start":0,"end":12}}"#,
    r#"{"Err":"bad"}"#,
    r#"{"Ok":{"start":0,"end":256}}"#,
    r#"{"Ok":null}"#,
    r#"{"Ok":{"start":0}}"#,
    r#"{"Err":"bad","Ok":{}}"#,
  ] {
    let (mut body, root) = decoder_enum::interval_result()?;
    let parsed = crate::common::call(crate::common::name("JSON")?, "parse", vec![E::string(raw)])?;
    let checked = E::call(E::ident(root), vec![parsed]);
    body.push(S::Try {
      block: vec![crate::common::set_global("decoded", checked)?],
      rest: typewright::domain::ts_module::try_rest::TryRest::Catch(
        typewright::domain::ts_module::try_rest::CatchClause {
          param: None,
          body: vec![crate::common::set_global("decoded", E::null())?],
        },
      ),
    });
    let rust = serde_json::from_str::<Result<std::ops::Range<u8>, String>>(raw);
    assert_eq!(
      crate::common::read(body, &["decoded"])?,
      vec![serde_json::to_value(rust.ok())?],
      "{raw}"
    );
  }
  Ok(())
}

typewright::data_record! {
  #[derive(serde::Serialize, serde::Deserialize)]
  pub struct WireEnvelope {
    pub entries: std::collections::HashMap<String, Result<u64, String>>,
    #[serde(rename = "toString")]
    pub label: Option<String>,
    #[serde(rename = "__proto__")]
    pub prototype_label: Option<String>,
  }
}

#[test]
fn records_normalize_own_keys_and_reject_bad_payloads_with_type_error()
-> Result<(), crate::common::Failure> {
  type D = typewright::rust::serde_trace::data::Data<WireEnvelope>;
  let mut decoders = typewright::domain::data_model::decoders::Decoders::new(D::declarations()?);
  let root = decoders.need(&typewright::domain::data_model::data_type::DataType::Named(
    D::type_name()?,
  ))?;
  let statements = decoders.statements();
  for (raw, safe_integer_exception) in [
    (
      r#"{"entries":{"__proto__":{"Ok":7},"constructor":{"Err":"bad"}},"extra":1}"#,
      false,
    ),
    (r#"{"entries":{},"toString":null}"#, false),
    (r#"{"entries":{},"toString":"own"}"#, false),
    (r#"{"entries":{},"__proto__":"own"}"#, false),
    (r#"{"entries":{},"toString":false}"#, false),
    (r#"{"entries":{"a":{"Ok":9007199254740991}}}"#, false),
    (r#"{"entries":{"a":{"Ok":9007199254740992}}}"#, true),
    (r#"{"entries":{"a":{"Ok":-1}}}"#, false),
    (r#"{"entries":{"a":{"Ok":1,"ignored":2}}}"#, false),
    (r#"{"entries":{"a":{"error":"no"}}}"#, false),
    (r#"{"entries":[]}"#, false),
    ("{}", false),
    ("null", false),
  ] {
    let rust = serde_json::from_str::<WireEnvelope>(raw);
    let expected = match rust {
      Ok(_) if safe_integer_exception => serde_json::json!(true),
      Ok(value) => serde_json::to_value(value)?,
      Err(_) => {
        assert!(!safe_integer_exception);
        serde_json::json!(true)
      }
    };
    assert_eq!(
      decode_outcome(&statements, &root, raw)?,
      vec![expected],
      "{raw}"
    );
  }
  Ok(())
}

#[test]
fn an_alias_of_a_closed_set_checks_the_declared_literals() -> Result<(), crate::common::Failure> {
  #[derive(serde::Deserialize, serde::Serialize)]
  enum Level {
    Idle,
    #[serde(rename = "in progress")]
    Running,
  }
  type T = typewright::domain::data_model::data_type::DataType;
  let name =
    typewright::domain::ts_module::type_name::TypeName::new(crate::common::ident("WireLevel")?)?;
  let decl = typewright::domain::data_model::data_decl::DataDecl::new(
    name.clone(),
    typewright::domain::data_model::data_shape::DataShape::Alias(T::OneOf(vec![
      "Idle".into(),
      "in progress".into(),
    ])),
  );
  let mut decoders = typewright::domain::data_model::decoders::Decoders::new(vec![decl]);
  let root = decoders.need(&T::Named(name))?;
  let statements = decoders.statements();
  for raw in [
    r#""Idle""#,
    r#""in progress""#,
    r#""Running""#,
    r#""constructor""#,
    "17",
    "null",
    "[]",
  ] {
    let expected = match serde_json::from_str::<Level>(raw) {
      Ok(level) => serde_json::to_value(level)?,
      Err(_) => serde_json::json!(true),
    };
    assert_eq!(
      decode_outcome(&statements, &root, raw)?,
      vec![expected],
      "{raw}"
    );
  }
  Ok(())
}

fn decode_outcome(
  statements: &[typewright::domain::ts_module::stmt::Stmt],
  root: &typewright::domain::js_literal::js_ident::JsIdent,
  raw: &str,
) -> Result<Vec<serde_json::Value>, crate::common::Failure> {
  type E = typewright::domain::ts_module::expr::Expr;
  type S = typewright::domain::ts_module::stmt::Stmt;
  let mut body = statements.to_vec();
  let value = crate::common::call(crate::common::name("JSON")?, "parse", vec![E::string(raw)])?;
  body.push(S::Try {
    block: vec![crate::common::set_global(
      "outcome",
      E::call(E::ident(root.clone()), vec![value]),
    )?],
    rest: typewright::domain::ts_module::try_rest::TryRest::Catch(
      typewright::domain::ts_module::try_rest::CatchClause {
        param: Some(crate::common::ident("reason")?.into()),
        body: vec![crate::common::set_global(
          "outcome",
          E::binary(
            typewright::domain::ts_module::binary_op::BinaryOp::InstanceOf,
            crate::common::name("reason")?,
            crate::common::name("TypeError")?,
          ),
        )?],
      },
    ),
  });
  crate::common::read(body, &["outcome"])
}
