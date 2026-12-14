//! `valid_record_keys`: whether every name of a key set may be a keyed record's key, as `Block::keyed_record` decides
//! it. A `const fn`, so that `record_keys!` refuses a key's name when its crate is checked.
//!
//! Revision History
//! - 2026-12-14T15:00:01Z @AI(typewright-v1 0.2.0 Phase C B, on the owner's rulings "Sealed macros (Recommended)" and "Exhaustive closure (Recommended)"): NEW. The rules `Block::keyed_record` applies to each key at run time, as a `const fn`: a member name (`MemberName::new`), and not `__proto__` (`check_property_key`).

/// Whether each name of `keys` is a member name (`valid_member_name`, the object type spells the key so) other than
/// `__proto__`, which an object literal's `key: value` entry would not make an own property.
pub(crate) const fn valid_record_keys<K>(keys: &[(&str, K)]) -> bool {
  let mut at = 0;
  while at < keys.len() {
    let name = keys[at].0;
    if !crate::rust::valid_member_name::valid_member_name(name)
      || crate::rust::same_text::same_text(name, "__proto__")
    {
      return false;
    }
    at += 1;
  }
  true
}

#[cfg(test)]
mod tests {
  #[test]
  fn a_key_set_with_one_refused_name_anywhere_is_refused() {
    // Test: `[a, b]` and the empty set pass; `__proto__`, `a-b` and `innerHTML`, each first, in the middle or last
    // among sound names, are refused, and so is `__proto__` alone.
    // Justification: `record_keys!` checks the whole set in one `const` item, so a check that stopped at the first
    // name, or skipped the last, would let a refused key through to the record's declaration.
    std::assert!(super::valid_record_keys(&[("a", ()), ("b", ())]));
    std::assert!(super::valid_record_keys::<()>(&[]));
    std::assert!(!super::valid_record_keys(&[("__proto__", ())]));
    for refused in ["__proto__", "a-b", "innerHTML"] {
      for keys in [
        [(refused, ()), ("a", ()), ("b", ())],
        [("a", ()), (refused, ()), ("b", ())],
        [("a", ()), ("b", ()), (refused, ())],
      ] {
        std::assert!(!super::valid_record_keys(&keys), "{keys:?}");
      }
    }
  }

  #[test]
  fn the_const_check_accepts_and_refuses_what_the_run_time_check_did() {
    // Test: over every reserved word, restricted global, HTML sink name and prototype name, `default`, `typewright$`
    // and `typewright`, each with a character before and after it, upper-cased and cut short by one, and every name of
    // one or two characters from a mixed alphabet, the `const fn` agrees with the two checks `Block::keyed_record` runs
    // on a key: `MemberName::new` (the object type's member) and `check_property_key` (the literal's entry).
    // Justification: the owner's ruling moved WHERE a key's name is refused (to `cargo check`), never WHICH names are,
    // so the set must be exactly the run-time one, neither narrower nor wider.
    let run_time = |name: &str| {
      crate::domain::ts_module::member_name::MemberName::new(name).is_ok()
        && crate::domain::js_literal::property_key::check_property_key(name, 0).is_ok()
    };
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
      let answer = super::valid_record_keys(&[(name.as_str(), ())]);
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
