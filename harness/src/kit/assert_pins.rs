//! `assert_pins`: "this module prints exactly these bytes, twice", in one call.
//!
//! Revision History
//! - 2026-11-15T07:30:00Z @AI(typewright-v1 TW-12): NEW.
//! - 2026-11-20T19:26:22Z @AI(typewright-v1 TW-9, on the owner's ruling "SingleQuote / DoubleQuote"): `PrintStyle::HouseClassic` is `PrintStyle::SingleQuote` and `PrintStyle::HouseDouble` is `PrintStyle::DoubleQuote` (names only; no printed byte and no expected value changes).
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Passes when `module` prints `typescript` and `javascript` byte for byte, and prints the same bytes when
/// compiled a second time. The first difference fails with the projection named and both texts, so a pin
/// is re-read from the message, never blindly overwritten.
pub fn assert_pins(
  module: &typewright::domain::ts_module::module::TsModule,
  typescript: &str,
  javascript: &str,
) -> std::result::Result<(), typewright::examples::l0::Failure> {
  let artifact = typewright::domain::compile_native::compile_native(module);
  if artifact != typewright::domain::compile_native::compile_native(module) {
    return std::result::Result::Err(typewright::examples::l0::Failure::from(
      "compiling the module twice printed different bytes",
    ));
  }
  for (projection, printed, pinned) in [
    ("TypeScript", artifact.ts(), typescript),
    ("JavaScript", artifact.js(), javascript),
  ] {
    if printed != pinned {
      return std::result::Result::Err(typewright::examples::l0::Failure::from(std::format!(
        "the {projection} is not the pin.\n--- printed\n{printed}\n--- pinned\n{pinned}"
      )));
    }
  }
  std::result::Result::Ok(())
}

#[cfg(test)]
mod tests {
  #[test]
  fn the_printed_bytes_pass_and_a_one_byte_difference_names_its_projection() {
    // Test: an empty ES module prints `export {};` in both projections and passes; a pin that differs by one
    // byte in the JavaScript fails and the message says JavaScript.
    // Justification: a byte pin is the printer's contract; the helper must fail on any difference and say
    // which of the two texts moved.
    let module = typewright::domain::ts_module::module::TsModule::module(
      typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
      std::vec![],
    );
    let pass = super::assert_pins(&module, "export {};\n", "export {};\n");
    std::assert!(pass.is_ok(), "{pass:?}");
    match super::assert_pins(&module, "export {};\n", "export {}\n") {
      std::result::Result::Err(message) => {
        std::assert!(
          message
            .to_string()
            .contains("the JavaScript is not the pin"),
          "{message}"
        );
      }
      std::result::Result::Ok(()) => std::panic!("a wrong pin passed"),
    }
  }
}
