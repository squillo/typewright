//! `read_effects`: the effects log as the run left it, in the core's `EffectLog`.
//!
//! Every row must be a kind this harness records and an API the core names; a row that is neither is a
//! harness defect and fails the session rather than being dropped, because a dropped effect would make a
//! vector that expects it fail for a reason nobody could see.
//!
//! Revision History
//! - 2026-10-24T03:00:00Z @AI(PRD-875-EXT P1): NEW.

/// The recorded effects, in the order they happened.
pub fn read_effects(
  context: &mut boa_engine::Context,
) -> std::result::Result<
  typewright::domain::vectors::host::effect_log::EffectLog,
  crate::harness_error::HarnessError,
> {
  let fail = |message: std::string::String| crate::harness_error::HarnessError::Context { message };
  let described = |error: boa_engine::JsError, context: &mut boa_engine::Context| {
    crate::harness_error::HarnessError::Context {
      message: crate::describe_error::describe_error(&error, context),
    }
  };
  let effects = crate::host::registry::entry("effects", context)
    .and_then(boa_engine::object::builtins::JsArray::from_object)
    .map_err(|error| described(error, context))?;
  let length = effects
    .length(context)
    .map_err(|error| described(error, context))?;
  let mut log = typewright::domain::vectors::host::effect_log::EffectLog::empty();
  for index in 0..length {
    let row = effects
      .get(index, context)
      .and_then(|value| {
        value
          .as_object()
          .ok_or_else(|| crate::host::type_error::type_error("an effect row is not an array"))
      })
      .and_then(boa_engine::object::builtins::JsArray::from_object)
      .map_err(|error| described(error, context))?;
    let mut cells = std::vec::Vec::new();
    for at in 0..3 {
      let cell = row
        .get(at, context)
        .and_then(|value| value.to_string(context))
        .map(|text| text.to_std_string_escaped())
        .map_err(|error| described(error, context))?;
      cells.push(cell);
    }
    match cells[0].as_str() {
      "navigation" => {
        let api =
          typewright::domain::vectors::host::navigation_api::NavigationApi::from_js_name(&cells[1])
            .ok_or_else(|| {
              fail(std::format!(
                "an effect names an unknown navigation API `{}`",
                cells[1]
              ))
            })?;
        log.effects.push(
          typewright::domain::vectors::host::host_effect::HostEffect::navigation(api, &cells[2]),
        );
      }
      other => {
        return std::result::Result::Err(fail(std::format!("an effect of unknown kind `{other}`")));
      }
    }
  }
  std::result::Result::Ok(log)
}
