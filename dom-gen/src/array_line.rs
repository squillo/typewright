//! `array_line`: the arrays revision line of a generated file that the arrays mechanism changed.
//!
//! A generated file is altered by the arrays mechanism exactly when its text names an array marker (`names_array`),
//! names a dictionary only arrays made buildable or a dictionary or literal type arrays moved to another area (a
//! member that takes or gives one, or its module in an area module's listing), is itself one arrays moved, is a
//! dictionary whose marker widens only through what arrays made mappable, or is an area module whose modules arrays
//! changed. So the line is derived from the text rather than kept by hand, as `promise_line` is.
//!
//! Revision History
//! - 2026-11-26T14:23:42Z @AI(typewright-v1 TW-7 arrays, on the owner's rulings "Make it NonNull", "New `TsReadonlyArray<T>`" and "Exact element only"): NEW.
//! - 2026-11-27T23:05:48Z @AI(typewright-v1, the arrays ruling name in rustdoc): docs only: `TsReadonlyArray<T>` is in backticks wherever a doc comment names it, as in the ruling name "New `TsReadonlyArray<T>`", since rustdoc reads a bare `<T>` as an unclosed HTML tag and step 5 of verify.sh denies that warning; no other word changed.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The revision line for a generated file of `text`: the arrays line when the text names an array, or one of the
/// paths `born` of the dictionaries and literal types arrays made buildable or moved (a moved file is given its own
/// path as `text`), or when `widens` (its marker widens only since arrays, or, for an area module, its modules changed
/// with them), else nothing.
pub fn array_line(text: &str, born: &[std::string::String], widens: bool) -> &'static str {
  if crate::names_array::names_array(text)
    || born.iter().any(|path| text.contains(path.as_str()))
    || widens
  {
    "//! - 2026-11-26T14:23:42Z @AI(typewright-v1 TW-7 (c) arrays, on the owner's rulings \"Make it NonNull\", \"New `TsReadonlyArray<T>`\" and \"Exact element only\"): it names arrays (`TsArray<T>`, `TsReadonlyArray<T>`), dictionaries they made buildable, or dictionaries and literal types they moved (members that take or give one, or their modules), or it is one they moved, or its marker widens through one, generated.\n"
  } else {
    ""
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn a_text_naming_an_array_or_a_born_dictionary_or_widening_through_one_gets_the_line() {
    // Test: a text naming `TsArray<..>`, one naming `TsReadonlyArray<..>`, one naming only the path of a dictionary
    // arrays made buildable, and a text naming neither but whose marker widens through arrays each get the arrays
    // line; the index reads line's prose "Plain Ex, like TsArray", a text naming only an older dictionary's path, and
    // the empty text of a marker without members get nothing.
    // Justification: a file whose text the arrays mechanism did not change must keep its revision history, and one
    // it did change must say so: by an array it names, by a dictionary arrays made buildable, which names no array
    // itself, or by a `widens` that only arrays turned on.
    let born = [std::string::String::from(
      "crate::rust::dom::webrtc::rtc_rtp_parameters::RtcRtpParameters",
    )];
    for (text, widens) in [
      (
        "V: crate::rust::assignable::Assignable<crate::rust::ts_array::TsArray<crate::rust::ts_string::TsString>>",
        false,
      ),
      (
        "crate::rust::promise::Promise<crate::rust::ts_readonly_array::TsReadonlyArray<crate::rust::ts_string::TsString>>",
        false,
      ),
      (
        "fn get_parameters(&self) -> std::result::Result<crate::rust::ex::Ex<'s, crate::rust::dom::webrtc::rtc_rtp_parameters::RtcRtpParameters>, crate::error::build_error::BuildError>",
        false,
      ),
      ("fn widens() -> bool {\n    true\n  }", true),
    ] {
      std::assert!(
        super::array_line(text, &born, widens)
          .ends_with("or its marker widens through one, generated.\n"),
        "{text}"
      );
    }
    for text in [
      "on the owner's ruling \"Plain Ex, like TsArray\"): its index read",
      "crate::rust::dom::core::event_init::EventInit",
      "",
    ] {
      std::assert_eq!(super::array_line(text, &born, false), "", "{text}");
    }
  }
}
