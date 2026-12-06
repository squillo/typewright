//! `install_console`: a `console` whose five methods write into a log the harness reads back.
//!
//! The log lives in the JavaScript heap (a `JsArray` the closures capture), so no Rust state is shared
//! across the engine boundary and no lock exists. Each line is `[level index, text]`; the text is the
//! arguments' string forms joined by one space, the way a browser console shows them.
//!
//! Revision History
//! - 2026-10-23T15:02:17Z @AI(typewright-v1 P1): NEW.
//! - 2026-10-23T20:20:00Z @AI(typewright-v1 P1): Boa 0.22: `JsArray::new` returns a `JsResult`.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The five levels in the order their index names them; `read_console` reads the same table.
pub const LEVELS: [typewright::domain::vectors::console_level::ConsoleLevel; 5] = [
  typewright::domain::vectors::console_level::ConsoleLevel::Log,
  typewright::domain::vectors::console_level::ConsoleLevel::Info,
  typewright::domain::vectors::console_level::ConsoleLevel::Warn,
  typewright::domain::vectors::console_level::ConsoleLevel::Error,
  typewright::domain::vectors::console_level::ConsoleLevel::Debug,
];

/// Installs the global `console` and returns the log array it writes to.
pub fn install_console(
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<boa_engine::object::builtins::JsArray> {
  let log = boa_engine::object::builtins::JsArray::new(context)?;
  let mut builder = boa_engine::object::ObjectInitializer::new(context);
  for (index, level) in LEVELS.iter().enumerate() {
    builder.function(
      boa_engine::NativeFunction::from_copy_closure_with_captures(
        |_this, arguments, captures: &(boa_engine::object::builtins::JsArray, usize), context| {
          let parts = arguments
            .iter()
            .map(|argument| {
              argument
                .to_string(context)
                .map(|text| text.to_std_string_escaped())
            })
            .collect::<boa_engine::JsResult<std::vec::Vec<std::string::String>>>()?;
          let line = boa_engine::object::builtins::JsArray::from_iter(
            [
              boa_engine::JsValue::from(captures.1 as i32),
              boa_engine::JsValue::from(boa_engine::JsString::from(parts.join(" ").as_str())),
            ],
            context,
          );
          captures.0.push(line, context)?;
          std::result::Result::Ok(boa_engine::JsValue::undefined())
        },
        (log.clone(), index),
      ),
      boa_engine::JsString::from(level.method_name()),
      0,
    );
  }
  let console = builder.build();
  context.register_global_property(
    boa_engine::JsString::from("console"),
    console,
    boa_engine::property::Attribute::WRITABLE | boa_engine::property::Attribute::CONFIGURABLE,
  )?;
  std::result::Result::Ok(log)
}
