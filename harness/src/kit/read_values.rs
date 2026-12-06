//! `read_values`: run a session and return the JSON value of every read, in order.
//!
//! Revision History
//! - 2026-11-15T07:30:00Z @AI(typewright-v1 TW-12): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The JSON value of each of `session`'s reads, in request order. A run the harness refuses fails with
/// that refusal; a read that is `undefined` fails with the read's own path, so a test never indexes past a
/// missing value. A test that EXPECTS `undefined` asks `is_undefined`.
pub fn read_values(
  session: &typewright::domain::vectors::script_session::ScriptSession,
) -> std::result::Result<std::vec::Vec<serde_json::Value>, typewright::examples::l0::Failure> {
  crate::run_session::run_session(session)?
    .values
    .into_iter()
    .map(|row| match row.value {
      typewright::domain::vectors::read_value::ReadValue::Json(value) => {
        std::result::Result::Ok(value)
      }
      typewright::domain::vectors::read_value::ReadValue::Undefined => std::result::Result::Err(
        typewright::examples::l0::Failure::from(std::format!("`{}` read as undefined", row.path)),
      ),
    })
    .collect()
}

#[cfg(test)]
mod tests {
  #[test]
  fn published_values_come_back_in_read_order_and_a_missing_one_is_named() {
    // Test: two published numbers read back in the order asked; a read nothing set fails, naming it.
    // Justification: tests index the result by position, so the order is the contract; and "undefined"
    // without the name would not say which read was wrong.
    let body = || -> std::result::Result<std::vec::Vec<typewright::domain::ts_module::stmt::Stmt>, typewright::examples::l0::Failure> {
      std::result::Result::Ok(std::vec![
        crate::kit::set_global::set_global("one", typewright::domain::ts_module::expr::Expr::number(1.0))?,
        crate::kit::set_global::set_global("two", typewright::domain::ts_module::expr::Expr::number(2.0))?,
      ])
    };
    let run = |reads: &[&str]| {
      body()
        .and_then(|body| {
          crate::kit::session_builder::SessionBuilder::classic(body)
            .reads(reads)
            .build()
        })
        .and_then(|session| super::read_values(&session))
    };
    match run(&["two", "one"]) {
      std::result::Result::Ok(values) => {
        std::assert_eq!(values, [serde_json::json!(2), serde_json::json!(1)]);
      }
      std::result::Result::Err(refusal) => std::panic!("{refusal}"),
    }
    match run(&["one", "absent"]) {
      std::result::Result::Err(refusal) => {
        std::assert!(refusal.to_string().contains("`absent`"), "{refusal}");
      }
      std::result::Result::Ok(values) => std::panic!("read {values:?}"),
    }
  }
}
