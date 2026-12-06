//! `set_global`: the statement that makes a value readable by a session's reads.
//!
//! Revision History
//! - 2026-11-15T07:30:00Z @AI(typewright-v1 TW-12): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// `publish('<name>', value);`: publishes `value` as the global `name`, which a read of `name` then
/// returns. `name` is checked here, at build time, by the rule the host applies when it runs, so a name
/// the host would refuse fails the test that builds it and not the run.
pub fn set_global(
  name: &str,
  value: typewright::domain::ts_module::expr::Expr,
) -> std::result::Result<typewright::domain::ts_module::stmt::Stmt, typewright::examples::l0::Failure>
{
  let _ = typewright::domain::js_literal::js_ident::JsIdent::new(name)?;
  std::result::Result::Ok(typewright::examples::l0::run(
    crate::kit::publish_call::publish_call(std::vec![
      typewright::domain::ts_module::expr::Expr::string(name),
      value
    ])?,
  ))
}

#[cfg(test)]
mod tests {
  #[test]
  fn a_name_the_host_would_refuse_is_refused_when_the_statement_is_built() {
    // Test: a name with a space and a reserved word fail here; a plain name builds.
    // Justification: the same rule at build time and at run time, so a bad name is a test-authoring error
    // with the name in it, not a TypeError inside a run.
    for (name, builds) in [("a b", false), ("class", false), ("result", true)] {
      let built = super::set_global(name, typewright::domain::ts_module::expr::Expr::null());
      std::assert_eq!(built.is_ok(), builds, "{name:?}");
    }
  }
}
