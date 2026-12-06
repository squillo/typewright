//! `describe_error`: a Boa error as one line of text for a refusal.
//!
//! Revision History
//! - 2026-10-23T15:00:30Z @AI(typewright-v1 P1): NEW.
//! - 2026-10-23T20:20:00Z @AI(typewright-v1 P1): Boa 0.22: `to_opaque` is `into_opaque` (consuming, fallible).
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The error's kind and message when Boa raised it itself, else the thrown value's string form.
pub fn describe_error(
  error: &boa_engine::JsError,
  context: &mut boa_engine::Context,
) -> std::string::String {
  match error.try_native(context) {
    std::result::Result::Ok(native) => native.to_string(),
    std::result::Result::Err(_) => {
      let thrown = error.clone().into_opaque(context);
      match thrown.and_then(|value| value.to_string(context)) {
        std::result::Result::Ok(text) => text.to_std_string_escaped(),
        std::result::Result::Err(_) => {
          std::string::String::from("<a thrown value with no string form>")
        }
      }
    }
  }
}
