//! `read_key_ledger`: `dom-gen/keys.toml` read, and every entry checked on its own.
//!
//! Each Rust name must be UpperCamelCase (an ASCII capital, then ASCII letters and digits), must spell its DOM name's
//! letters (lowercased, they equal the DOM name lowercased with its hyphens dropped: plan §3's invariant, widened from
//! "lowercasing gives back the DOM name", which `DOMContentLoaded`, `clipPath` and `annotation-xml` break), and must
//! be given once per table. Whether the entries are exactly the names the maps declare is `key_names`' check.
//!
//! Revision History
//! - 2026-11-25T20:09:15Z @AI(typewright-v1 TW-7 (c) EventIn/listen, on the owner's rulings "Two new traits", "Block::listen + ListenTarget", "capture: bool now", "Checked ledger" and "Skip them"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The ledger `text`, or `Keys` naming the first entry that is wrong.
pub fn read_key_ledger(
  text: &str,
) -> std::result::Result<crate::key_ledger::KeyLedger, crate::dom_gen_error::DomGenError> {
  let refused = |reason: std::string::String| crate::dom_gen_error::DomGenError::Keys { reason };
  let ledger: crate::key_ledger::KeyLedger =
    toml::from_str(text).map_err(|error| refused(error.to_string()))?;
  for (table, entries) in [("event", &ledger.event), ("tag", &ledger.tag)] {
    let mut seen: std::collections::BTreeMap<&str, &str> = std::collections::BTreeMap::new();
    for (dom, rust) in entries {
      let mut chars = rust.chars();
      if !chars.next().is_some_and(|first| first.is_ascii_uppercase())
        || !chars.all(|rest| rest.is_ascii_alphanumeric())
      {
        return std::result::Result::Err(refused(std::format!(
          "[{table}] `{dom}` is `{rust}`, which is not an UpperCamelCase name"
        )));
      }
      if !rust.eq_ignore_ascii_case(&dom.replace('-', "")) {
        return std::result::Result::Err(refused(std::format!(
          "[{table}] `{dom}` is `{rust}`, which does not spell its letters"
        )));
      }
      if let std::option::Option::Some(other) = seen.insert(rust.as_str(), dom.as_str()) {
        return std::result::Result::Err(refused(std::format!(
          "[{table}] `{other}` and `{dom}` are both `{rust}`"
        )));
      }
    }
  }
  std::result::Result::Ok(ledger)
}

#[cfg(test)]
mod tests {
  #[test]
  fn a_ledger_of_camel_names_that_spell_their_dom_names_is_read() {
    // Test: `DOMContentLoaded`, `pointerdown` and `annotation-xml` read as `DomContentLoaded`, `PointerDown` and
    // `AnnotationXml`, each in its table.
    // Justification: these are the three spellings the invariant must admit (capitals, no break, a hyphen); a check
    // that refused one would refuse the vendored file's own names.
    let ledger = super::read_key_ledger(
      "[event]\nDOMContentLoaded = \"DomContentLoaded\"\npointerdown = \"PointerDown\"\n[tag]\nannotation-xml = \"AnnotationXml\"\n",
    );
    let s = std::string::String::from;
    std::assert_eq!(
      ledger,
      std::result::Result::Ok(crate::key_ledger::KeyLedger {
        event: [
          (s("DOMContentLoaded"), s("DomContentLoaded")),
          (s("pointerdown"), s("PointerDown"))
        ]
        .into_iter()
        .collect(),
        tag: [(s("annotation-xml"), s("AnnotationXml"))]
          .into_iter()
          .collect(),
      })
    );
  }

  #[test]
  fn a_name_that_is_not_camel_does_not_spell_its_dom_name_or_is_given_twice_is_refused() {
    // Test: `click = "click"` (no capital), `click = "Cl1ck"` (a digit for a letter), `a-b = "A_b"` (an underscore),
    // `[tag] a = "B"` (other letters), two DOM names given one name, and an unknown table are each `Keys`.
    // Justification: a key whose name does not spell its DOM name reads as another event in a script; one name for
    // two keys could not be generated; an unknown table would be a ledger entry that names nothing.
    let refused = |text: &str, reason: &str| {
      std::assert_eq!(
        super::read_key_ledger(text),
        std::result::Result::Err(crate::dom_gen_error::DomGenError::Keys {
          reason: std::string::String::from(reason),
        }),
        "{text}"
      );
    };
    refused(
      "[event]\nclick = \"click\"\n",
      "[event] `click` is `click`, which is not an UpperCamelCase name",
    );
    refused(
      "[event]\na-b = \"A_b\"\n",
      "[event] `a-b` is `A_b`, which is not an UpperCamelCase name",
    );
    refused(
      "[event]\nclick = \"Cl1ck\"\n",
      "[event] `click` is `Cl1ck`, which does not spell its letters",
    );
    refused(
      "[tag]\na = \"B\"\n",
      "[tag] `a` is `B`, which does not spell its letters",
    );
    refused(
      "[event]\nfocusin = \"FocusIn\"\nfocusIn = \"FocusIn\"\n",
      "[event] `focusIn` and `focusin` are both `FocusIn`",
    );
    std::assert!(std::matches!(
      super::read_key_ledger("[attribute]\nid = \"Id\"\n"),
      std::result::Result::Err(crate::dom_gen_error::DomGenError::Keys { .. })
    ));
  }
}
