//! `PUBLISH_GLOBAL`: the one spelling of the global a script calls to publish a value to the host.
//!
//! A test host realizes `publish(name, value)`: it sets the global `name` to `value`, the same
//! `[[Set]]` a script assignment performs, so a session can read the value back after the run.
//! The spelling of that global is DATA, not a literal repeated at each site: the Boa harness
//! installs it (`install_publish`), the harness test helper `publish_call` prints calls to it, and
//! the oracle's emitted-tree scan WILL look for it (step E, an owned deferral: NOT built yet), and all three are to read this one constant, so none of
//! them can drift from the others (typewright-v1 A2 contract section 1.1, plan section 5). Every
//! executor that realizes the host (the real-browser executors included) must define a global of
//! this name.
//!
//! Revision History
//! - 2026-11-08T22:36:53Z @AI(typewright-v1 A2, lane C): NEW.
//! - 2026-11-09T01:52:45Z @AI(typewright-v1 A2 verify M2, applied by the orchestrator): the oracle's emitted-tree scan is step E, an OWNED DEFERRAL and not built (the oracle has zero references to this constant); the doc said it already read it.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The name of the global function a script calls as `publish(name, value)`, spelled once for the
/// harness installer, the test helper and (step E, an owned deferral, not built yet) the oracle's emitted-tree scan.
pub const PUBLISH_GLOBAL: &str = "publish";

#[cfg(test)]
mod tests {
  #[test]
  fn the_publish_global_is_pinned_and_is_a_valid_identifier() {
    // Test: the constant equals `publish` and is exactly what the one identifier check accepts.
    // Justification: the harness installs a global of this name and the helper prints a call to
    // it as an identifier; a misspelling would install the wrong global, and a spelling `JsIdent`
    // refuses would make the printed call impossible to build.
    std::assert_eq!(super::PUBLISH_GLOBAL, "publish");
    std::assert_eq!(
      crate::domain::js_literal::js_ident::JsIdent::new(super::PUBLISH_GLOBAL)
        .map(|ident| ident.to_string()),
      std::result::Result::Ok(std::string::String::from("publish"))
    );
  }
}
