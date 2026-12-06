//! `assert_reads`: "after this runs, these globals hold these values", in one call.
//!
//! Revision History
//! - 2026-11-15T07:30:00Z @AI(typewright-v1 TW-12): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Adds a read for each path in `expected` to `builder`, runs the session and compares each value read
/// with the one expected. The first difference fails with the path, what was expected and what was found.
/// Reads the builder already holds stay ahead of these and are not compared.
pub fn assert_reads(
  builder: crate::kit::session_builder::SessionBuilder,
  expected: &[(&str, serde_json::Value)],
) -> std::result::Result<(), typewright::examples::l0::Failure> {
  let session = expected
    .iter()
    .fold(builder, |builder, (path, _)| builder.read(path))
    .build()?;
  let found = crate::kit::read_values::read_values(&session)?;
  let skipped = found.len().saturating_sub(expected.len());
  for ((path, wanted), got) in expected.iter().zip(found.iter().skip(skipped)) {
    if wanted != got {
      return std::result::Result::Err(typewright::examples::l0::Failure::from(std::format!(
        "`{path}` read {got}, expected {wanted}"
      )));
    }
  }
  std::result::Result::Ok(())
}

#[cfg(test)]
mod tests {
  fn published() -> std::result::Result<
    crate::kit::session_builder::SessionBuilder,
    typewright::examples::l0::Failure,
  > {
    std::result::Result::Ok(crate::kit::session_builder::SessionBuilder::classic(
      std::vec![
        crate::kit::set_global::set_global(
          "count",
          typewright::domain::ts_module::expr::Expr::number(3.0)
        )?,
        crate::kit::set_global::set_global(
          "label",
          typewright::domain::ts_module::expr::Expr::string("ok")
        )?,
      ],
    ))
  }

  #[test]
  fn matching_values_pass_and_a_wrong_one_is_named_with_both_values() {
    // Test: the two published values pass; a wrong expectation for the second fails, naming `label`, the
    // value read and the value expected.
    // Justification: an assertion that passes on a mismatch is worse than none, and one that fails without
    // saying which global is a debugging session.
    let pass = published().and_then(|builder| {
      super::assert_reads(
        builder,
        &[
          ("count", serde_json::json!(3)),
          ("label", serde_json::json!("ok")),
        ],
      )
    });
    std::assert!(pass.is_ok(), "{pass:?}");
    let fail = published().and_then(|builder| {
      super::assert_reads(
        builder,
        &[
          ("count", serde_json::json!(3)),
          ("label", serde_json::json!("no")),
        ],
      )
    });
    match fail {
      std::result::Result::Err(message) => {
        let text = message.to_string();
        std::assert!(
          text.contains("`label`") && text.contains("\"ok\"") && text.contains("\"no\""),
          "{text}"
        );
      }
      std::result::Result::Ok(()) => std::panic!("a wrong expectation passed"),
    }
  }
}
