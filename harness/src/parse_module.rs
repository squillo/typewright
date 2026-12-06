//! `parse_module`: parse one script as an ES module, naming the stage if it does not parse.
//!
//! Parsing is separate from evaluating so a stub module can be parsed and registered with the
//! `StubLoader` before the module under test runs, and so a stub that does not parse is reported as the
//! stub's failure, not the importer's.
//!
//! Revision History
//! - 2026-10-23T19:30:00Z @AI(typewright-v1 P1): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Parses `js` under the module grammar (strict, `import` and `export` legal, top-level `await`).
pub fn parse_module(
  context: &mut boa_engine::Context,
  stage: &str,
  js: &str,
) -> std::result::Result<boa_engine::Module, crate::harness_error::HarnessError> {
  boa_engine::Module::parse(
    boa_engine::Source::from_bytes(js),
    std::option::Option::None,
    context,
  )
  .map_err(|error| crate::harness_error::HarnessError::ScriptFailed {
    stage: std::string::String::from(stage),
    message: crate::describe_error::describe_error(&error, context),
  })
}
