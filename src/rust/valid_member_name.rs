//! `valid_member_name`: whether a name may follow `.` in a member read, as `MemberName::new` decides it. A `const fn`,
//! so that `module_export!` refuses an export's name when its crate is checked, and `record_keys!` a key's.
//!
//! Revision History
//! - 2026-12-14T15:00:01Z @AI(typewright-v1 0.2.0 Phase C B, on the owner's rulings "Sealed macros (Recommended)" and "Exhaustive closure (Recommended)"): NEW. The rule `MemberName::new` applies at run time, as a `const fn`: not a name of `HTML_SINK_NAMES`, and `JsIdent`'s shape, reserved words and restricted globals allowed.

/// Whether `name` is an IdentifierName as `MemberName::new` accepts one: ASCII `[A-Za-z_$][A-Za-z0-9_$]*`, a reserved
/// word, `undefined`, `NaN`, `Infinity` and a `typewright$` name included (each a binding refusal, not a member one),
/// and not a name of `html_sink_names::HTML_SINK_NAMES`, through which a script would parse a string as HTML.
pub(crate) const fn valid_member_name(name: &str) -> bool {
  let bytes = name.as_bytes();
  if bytes.is_empty() {
    return false;
  }
  let mut at = 0;
  while at < bytes.len() {
    let b = bytes[at];
    if !(b.is_ascii_alphabetic() || b == b'_' || b == b'$' || (at > 0 && b.is_ascii_digit())) {
      return false;
    }
    at += 1;
  }
  let sinks = crate::domain::ts_module::html_sink_names::HTML_SINK_NAMES;
  let mut sink = 0;
  while sink < sinks.len() {
    if crate::rust::same_text::same_text(name, sinks[sink]) {
      return false;
    }
    sink += 1;
  }
  true
}

#[cfg(test)]
mod tests {
  #[test]
  fn a_name_that_is_no_identifier_name_or_names_an_html_sink_is_refused() {
    // Test: the empty name, `1a`, `a-b`, `é`, and the sink names `innerHTML`, `write` and `srcdoc` are each refused;
    // `default`, `delete`, `class`, `undefined`, `typewright$html`, `__proto__`, `$`, `_a1`, `a1` and `innerHtml` pass.
    // Justification: an export is read and a key is typed as `x.name`, which takes any IdentifierName, a reserved word
    // too, but never a sink; the cases name each rule once, so a rule that stops refusing, or starts to, fails here.
    for name in ["", "1a", "a-b", "\u{e9}", "innerHTML", "write", "srcdoc"] {
      std::assert!(!super::valid_member_name(name), "{name:?}");
    }
    for name in [
      "default",
      "delete",
      "class",
      "undefined",
      "typewright$html",
      "__proto__",
      "$",
      "_a1",
      "a1",
      "innerHtml",
    ] {
      std::assert!(super::valid_member_name(name), "{name:?}");
    }
  }

  #[test]
  fn the_const_check_accepts_and_refuses_what_the_run_time_check_did() {
    // Test: over every reserved word, restricted global, HTML sink name and prototype name, `default`, `typewright$`
    // and `typewright`, each with a character before and after it, upper-cased and cut short by one, and every name of
    // one or two characters from a mixed alphabet, the `const fn` agrees with `MemberName::new`, which `narrow` and
    // `export` apply to an export's name at run time.
    // Justification: the owner's ruling moved WHERE an export's name is refused (to `cargo check`), never WHICH names
    // are, so the set must be exactly the run-time one, neither narrower nor wider; `default` must stay in it.
    let run_time =
      |name: &str| crate::domain::ts_module::member_name::MemberName::new(name).is_ok();
    let mut names: std::vec::Vec<std::string::String> = std::vec::Vec::new();
    for word in crate::domain::js_literal::reserved_words::RESERVED_WORDS
      .iter()
      .chain(crate::domain::js_literal::restricted_globals::RESTRICTED_GLOBALS.iter())
      .chain(crate::domain::ts_module::html_sink_names::HTML_SINK_NAMES.iter())
      .chain(
        [
          "__proto__",
          "constructor",
          "prototype",
          "default",
          "typewright$",
          "typewright",
        ]
        .iter(),
      )
    {
      for affix in ["", "a", "_", "$", "1", "-", "\u{e9}"] {
        names.push(std::format!("{word}{affix}"));
        names.push(std::format!("{affix}{word}"));
      }
      names.push(word.to_uppercase());
      names.push(word[..word.len() - 1].to_owned());
    }
    let alphabet = ['a', 'Z', '0', '9', '_', '$', '-', ' ', '.', '\u{e9}'];
    names.push(std::string::String::new());
    for first in alphabet {
      names.push(std::string::String::from(first));
      for second in alphabet {
        names.push(std::format!("{first}{second}"));
      }
    }
    let (mut accepted, mut refused) = (0, 0);
    for name in &names {
      let answer = super::valid_member_name(name);
      std::assert_eq!(answer, run_time(name), "{name:?}");
      if answer {
        accepted += 1;
      } else {
        refused += 1;
      }
    }
    std::assert!(super::valid_member_name("default"));
    std::assert!(
      accepted > 0 && refused > 0,
      "{accepted} accepted, {refused} refused"
    );
  }
}
