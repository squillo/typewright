//! `describe_error`: a Boa error as one line of text for a refusal.
//!
//! Revision History
//! - 2026-10-23T15:00:30Z @AI(PRD-875-EXT P1): NEW.

/// The error's kind and message when Boa raised it itself, else the thrown value's string form.
pub fn describe_error(
  error: &boa_engine::JsError,
  context: &mut boa_engine::Context,
) -> std::string::String {
  match error.try_native(context) {
    std::result::Result::Ok(native) => native.to_string(),
    std::result::Result::Err(_) => match error.to_opaque(context).to_string(context) {
      std::result::Result::Ok(text) => text.to_std_string_escaped(),
      std::result::Result::Err(_) => {
        std::string::String::from("<a thrown value with no string form>")
      }
    },
  }
}
