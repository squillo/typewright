//! `required_string`: argument `index` as a string, failing the way a browser's WebIDL binding does when it
//! is missing.
//!
//! `getItem()` with no argument throws a `TypeError` in a browser ("1 argument required, but only 0
//! present"); it does not read the key `"undefined"`. That is the difference from the DOM's `arg_string`,
//! which coerces a missing argument, and it matters here because a script that forgot its key would
//! otherwise read and write a real entry called `undefined`.
//!
//! Revision History
//! - 2026-10-24T03:00:00Z @AI(typewright-v1 P1): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Argument `index` as a string, or a `TypeError` naming `interface.method` when fewer than `needed`
/// arguments were passed.
pub fn required_string(
  arguments: &[boa_engine::JsValue],
  index: usize,
  needed: usize,
  interface: &str,
  method: &str,
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<std::string::String> {
  if arguments.len() < needed {
    return std::result::Result::Err(crate::host::type_error::type_error(&std::format!(
      "Failed to execute '{method}' on '{interface}': {needed} argument{} required, but only {} present.",
      if needed == 1 { "" } else { "s" },
      arguments.len()
    )));
  }
  arguments[index]
    .to_string(context)
    .map(|text| text.to_std_string_escaped())
}
