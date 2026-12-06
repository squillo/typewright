//! `read_console`: the log `install_console` filled, as the core's `ConsoleLine`s in call order.
//!
//! Revision History
//! - 2026-10-23T15:02:17Z @AI(typewright-v1 P1): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The lines written so far, in call order.
pub fn read_console(
  log: &boa_engine::object::builtins::JsArray,
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<std::vec::Vec<typewright::domain::vectors::console_line::ConsoleLine>> {
  let length = log.length(context)?;
  let mut lines = std::vec::Vec::new();
  for position in 0..length {
    let line = log.get(position, context)?;
    let pair = line.to_object(context)?;
    let index = pair.get(0, context)?.to_i32(context)?;
    let text = pair
      .get(1, context)?
      .to_string(context)?
      .to_std_string_escaped();
    let level = usize::try_from(index)
      .ok()
      .and_then(|slot| crate::install_console::LEVELS.get(slot).copied())
      .ok_or_else(|| {
        boa_engine::JsNativeError::typ().with_message("a console log line carries an unknown level")
      })?;
    lines.push(typewright::domain::vectors::console_line::ConsoleLine { level, text });
  }
  std::result::Result::Ok(lines)
}
