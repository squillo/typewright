//! `valid_hook_name`: whether a hook contract's global or a hook entry's name may be written into a hook object. A
//! `const fn`, so that `hook_contract!` and `hook_entry!` refuse a name when their crate is checked, and
//! `Block::export_hooks` and `HookWrites::set` again when it is built.
//!
//! Revision History
//! - 2026-12-14T06:34:08Z @AI(typewright-v1 0.2.0 Phase C P, on the owner's rulings "Sealed macros (Recommended)" and "Yes, all of Phase C (Recommended)"): NEW. The rule `HookWrites::checked` applied at run time, as a `const fn`: `JsIdent`'s rules, then not `__proto__`, `constructor` or `prototype`.

/// Whether `name` is a plain identifier, as `JsIdent::new` accepts one (ASCII `[A-Za-z_$][A-Za-z0-9_$]*`, not a
/// reserved word, not `undefined`, `NaN` or `Infinity`, not a `typewright$` name), other than `__proto__`,
/// `constructor` and `prototype`, which would reach an object's prototype rather than a property of its own.
pub(crate) const fn valid_hook_name(name: &str) -> bool {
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
  let refused: [&[&str]; 3] = [
    &crate::domain::js_literal::reserved_words::RESERVED_WORDS,
    &crate::domain::js_literal::restricted_globals::RESTRICTED_GLOBALS,
    &["__proto__", "constructor", "prototype"],
  ];
  let mut list = 0;
  while list < refused.len() {
    let mut word = 0;
    while word < refused[list].len() {
      let text = refused[list][word].as_bytes();
      let mut same = text.len() == bytes.len();
      let mut at = 0;
      while same && at < text.len() {
        same = text[at] == bytes[at];
        at += 1;
      }
      if same {
        return false;
      }
      word += 1;
    }
    list += 1;
  }
  // `GeneratorName::reserved`: the names the printer and the typed sinks introduce.
  let generated = b"typewright$";
  if bytes.len() < generated.len() {
    return true;
  }
  let mut at = 0;
  while at < generated.len() {
    if bytes[at] != generated[at] {
      return true;
    }
    at += 1;
  }
  false
}

#[cfg(test)]
mod tests {
  #[test]
  fn a_name_that_reaches_a_prototype_or_is_no_identifier_is_refused() {
    // Test: `__proto__`, `constructor`, `prototype`, a reserved word, a restricted global, a `typewright$` name,
    // `on-x`, `1a` and the empty name are each refused; `onReady`, `$`, `_a1` and `typewright` pass.
    // Justification: a write under one of the three would reach an object's prototype rather than a property of its
    // own, and a name that is no identifier is not a plain property a harness reads by name; the cases name each rule
    // once, so a rule that stops refusing fails here.
    for name in [
      "__proto__",
      "constructor",
      "prototype",
      "class",
      "undefined",
      "typewright$hook",
      "on-x",
      "1a",
      "",
    ] {
      std::assert!(!super::valid_hook_name(name), "{name:?}");
    }
    for name in ["onReady", "$", "_a1", "typewright"] {
      std::assert!(super::valid_hook_name(name), "{name:?}");
    }
  }

  #[test]
  fn the_const_check_accepts_and_refuses_what_the_run_time_check_did() {
    // Test: over every reserved word, restricted global and prototype name, each with a character before and after
    // it, every `typewright$` boundary, and every name of one or two characters from a mixed alphabet, the `const fn`
    // agrees with the rule `HookWrites::checked` applied at run time: `JsIdent::new` accepts the name and it is not
    // `__proto__`, `constructor` or `prototype`.
    // Justification: the owner's ruling moved WHERE a hook name is refused (to `cargo check`), never WHICH names
    // are, so the set must be exactly the run-time one, neither narrower nor wider.
    let run_time = |name: &str| {
      crate::domain::js_literal::js_ident::JsIdent::new(name).is_ok()
        && !["__proto__", "constructor", "prototype"].contains(&name)
    };
    let mut names: std::vec::Vec<std::string::String> = std::vec::Vec::new();
    for word in crate::domain::js_literal::reserved_words::RESERVED_WORDS
      .iter()
      .chain(crate::domain::js_literal::restricted_globals::RESTRICTED_GLOBALS.iter())
      .chain(
        [
          "__proto__",
          "constructor",
          "prototype",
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
      let answer = super::valid_hook_name(name);
      std::assert_eq!(answer, run_time(name), "{name:?}");
      if answer {
        accepted += 1;
      } else {
        refused += 1;
      }
    }
    std::assert!(
      accepted > 0 && refused > 0,
      "{accepted} accepted, {refused} refused"
    );
  }
}
