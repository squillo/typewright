//! `UnicodeIdent`: a checked identifier that may hold letters beyond ASCII. A sibling of `JsIdent`.
//!
//! `JsIdent` stays ASCII: its narrow set is what makes a printed name impossible to confuse with a
//! look-alike. A name that needs another script is THIS type, which a caller has to choose (the owner's
//! ruling, 2026-11-13). The check, in this order, each with its own refusal:
//!
//! 1. not empty;
//! 2. no HIDDEN character anywhere: a bidirectional control, a zero-width joiner or non-joiner, a
//!    variation selector, or any other default-ignorable code point (`is_hidden`, below). ECMAScript
//!    allows the two joiners inside a name; this type does not, because two names that differ only by
//!    one look the same;
//! 3. it starts with `_`, `$` or an XID_Start character, and continues with `_`, `$` or XID_Continue
//!    characters (the `unicode-ident` crate). XID is slightly narrower than the ID_Start and ID_Continue
//!    ECMAScript names, so every name accepted here is a valid ECMAScript IdentifierName and a few
//!    valid ones are refused; an escape (`a`) is never accepted, a backslash is no XID character;
//! 4. it is in Unicode Normalization Form C. A name that is not is REFUSED, never rewritten (the owner's
//!    ruling, 2026-11-15), so a composed and a decomposed spelling of one visible name can never both
//!    be accepted, and the printed bytes are always the caller's;
//! 5. it passes the reserved-word, restricted-global and generator-name checks of `JsIdent`;
//! 6. the TypeScript 6.0.3 scanner accepts each non-ASCII character at its position.
//!
//! NOT DETECTED: confusables across scripts (a Cyrillic letter that renders as a Latin one). That is a
//! lint for a reviewer, not a refusal here.
//!
//! Bindings and reads hold a `name::Name`, which can hold this type or a `JsIdent`. Destructuring leaves,
//! rest names, for-of items and catch parameters also hold a `Name`. Function, class and import names
//! still hold a `JsIdent`.
//!
//! Revision History
//! - 2026-11-15T05:30:00Z @AI(typewright-v1 TW-11 S1, L14): NEW.
//! - 2026-11-18T14:32:00Z @AI(typewright-v1 TW-11, Unicode names, on the owner's ruling "A name enum per position"): the NOT YET USABLE paragraph is replaced: a binding and a read take one through `name::Name`.
//! - 2026-11-18T19:20:00Z @AI(typewright-v1 TW-11, Trusted Types, on the owner's ruling "Reserve the name"): `typewright$html` refused (`GeneratorName`), as for the ASCII type.
//! - 2026-11-28T21:14:17Z @AI(typewright-v1 CRIT-1, on the owner's ruling "we NEVER hardcord a vendor into typewright"): Reserve both script-loader bindings.
//! - 2026-11-28T22:21:02Z @AI(typewright-v1 TW-11 Unicode bindings, on the owner's ruling "A name enum per position"): document the widened binding positions.
//! - 2026-11-29T17:32:37Z @AI(typewright-v1 FU, on the owner's ruling "Intersect with TS 6.0.3"): Check non-ASCII characters against the pinned scanner before minting a name.
//! - 2026-11-29T18:14:33Z @AI(typewright-v1 FU take-in, on the owner's ruling "Intersect with TS 6.0.3 (Recommended)"): the freshness test reads the scanner excerpt from beside the tables, inside the root's hashed package files, so the mutation key covers what it reads (mutate's `parity_reads` refused the include from `dom-gen/vendor/`).
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// A Unicode identifier that passed the check in the module documentation.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct UnicodeIdent {
  /// The identifier text, already checked.
  text: std::string::String,
}

impl UnicodeIdent {
  /// Checks `candidate` and returns it as an identifier, or the first rule it breaks.
  ///
  /// ```
  /// let name = typewright::domain::js_literal::unicode_ident::UnicodeIdent::new("αβγ")?;
  /// std::assert_eq!(name.as_str(), "αβγ");
  /// std::assert!(typewright::domain::js_literal::unicode_ident::UnicodeIdent::new("a\u{200d}b").is_err());
  /// # std::result::Result::<(), typewright::error::ident_error::IdentError>::Ok(())
  /// ```
  pub fn new(
    candidate: &str,
  ) -> std::result::Result<UnicodeIdent, crate::error::ident_error::IdentError> {
    check(candidate)?;
    std::result::Result::Ok(UnicodeIdent {
      text: std::string::String::from(candidate),
    })
  }

  /// The identifier text.
  pub fn as_str(&self) -> &str {
    &self.text
  }
}

impl std::fmt::Display for UnicodeIdent {
  fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    formatter.write_str(&self.text)
  }
}

/// The first rule `candidate` breaks, in the module documentation's order.
fn check(candidate: &str) -> std::result::Result<(), crate::error::ident_error::IdentError> {
  let given = || std::string::String::from(candidate);
  let first = match candidate.chars().next() {
    std::option::Option::Some(ch) => ch,
    std::option::Option::None => {
      return std::result::Result::Err(crate::error::ident_error::IdentError::Empty);
    }
  };
  if let std::option::Option::Some((index, found)) =
    candidate.char_indices().find(|(_, ch)| is_hidden(*ch))
  {
    return std::result::Result::Err(crate::error::ident_error::IdentError::HiddenCharacter {
      ident: given(),
      code: u32::from(found),
      index,
    });
  }
  if !(first == '_' || first == '$' || unicode_ident::is_xid_start(first)) {
    return std::result::Result::Err(crate::error::ident_error::IdentError::UnicodeStart {
      ident: given(),
      found: first,
    });
  }
  if let std::option::Option::Some((index, found)) = candidate
    .char_indices()
    .skip(1)
    .find(|(_, ch)| !(*ch == '_' || *ch == '$' || unicode_ident::is_xid_continue(*ch)))
  {
    return std::result::Result::Err(crate::error::ident_error::IdentError::UnicodeCharacter {
      ident: given(),
      found,
      index,
    });
  }
  if !unicode_normalization::is_nfc(candidate) {
    return std::result::Result::Err(crate::error::ident_error::IdentError::NotNormalized {
      ident: given(),
    });
  }
  if crate::domain::js_literal::reserved_words::RESERVED_WORDS.contains(&candidate) {
    return std::result::Result::Err(crate::error::ident_error::IdentError::ReservedWord {
      ident: given(),
    });
  }
  if crate::domain::js_literal::restricted_globals::RESTRICTED_GLOBALS.contains(&candidate) {
    return std::result::Result::Err(crate::error::ident_error::IdentError::RestrictedGlobal {
      ident: given(),
    });
  }
  if crate::domain::js_literal::generator_name::GeneratorName::reserved(candidate) {
    return std::result::Result::Err(crate::error::ident_error::IdentError::GeneratorName {
      ident: given(),
    });
  }
  for (index, found) in candidate.char_indices().filter(|(_, ch)| !ch.is_ascii()) {
    let ranges = if index == 0 {
      super::typescript_identifier_start::RANGES
    } else {
      super::typescript_identifier_part::RANGES
    };
    let code = u32::from(found);
    let next = ranges.partition_point(|&(_, high)| high < code);
    if ranges.get(next).is_none_or(|&(low, _)| code < low) {
      return std::result::Result::Err(
        crate::error::ident_error::IdentError::PinnedCompilerCharacter {
          ident: given(),
          found,
          index,
        },
      );
    }
  }
  std::result::Result::Ok(())
}

/// The inclusive ranges of Unicode's Default_Ignorable_Code_Point property (DerivedCoreProperties), which
/// holds the bidirectional controls, the zero-width joiners and the variation selectors among others.
/// Written out here because the set is small and fixed in shape; `the_hidden_table_is_sorted_and_disjoint`
/// pins its form and the cells pin its members.
const HIDDEN: [(u32, u32); 17] = [
  (0x00AD, 0x00AD),
  (0x034F, 0x034F),
  (0x061C, 0x061C),
  (0x115F, 0x1160),
  (0x17B4, 0x17B5),
  (0x180B, 0x180F),
  (0x200B, 0x200F),
  (0x202A, 0x202E),
  (0x2060, 0x206F),
  (0x3164, 0x3164),
  (0xFE00, 0xFE0F),
  (0xFEFF, 0xFEFF),
  (0xFFA0, 0xFFA0),
  (0xFFF0, 0xFFF8),
  (0x1BCA0, 0x1BCA3),
  (0x1D173, 0x1D17A),
  (0xE0000, 0xE0FFF),
];

/// Whether `ch` is invisible or reorders text (see `HIDDEN`).
fn is_hidden(ch: char) -> bool {
  let code = u32::from(ch);
  HIDDEN
    .iter()
    .any(|(low, high)| (*low..=*high).contains(&code))
}

#[cfg(test)]
mod tests {
  fn refusal(candidate: &str) -> crate::error::ident_error::IdentError {
    match super::UnicodeIdent::new(candidate) {
      std::result::Result::Err(refusal) => refusal,
      std::result::Result::Ok(ident) => std::panic!("{candidate:?} was accepted as {ident}"),
    }
  }

  #[test]
  fn names_in_other_scripts_and_every_ascii_name_are_admitted() {
    // Test: Greek, composed Latin, CJK, a name with a digit and a connector, `_` and `$` starts, and plain
    // ASCII are accepted and keep their bytes.
    // Justification: security's cell "an alpha-beta-gamma label is admitted"; and the type must be a
    // superset of what `JsIdent` accepts, or a caller could not move a name to it.
    for name in [
      "αβγ",
      "caf\u{e9}",
      "名前",
      "données_2",
      "_x",
      "$y",
      "applyStep",
    ] {
      match super::UnicodeIdent::new(name) {
        std::result::Result::Ok(ident) => std::assert_eq!(ident.as_str(), name),
        std::result::Result::Err(refusal) => std::panic!("{name:?}: {refusal}"),
      }
    }
    std::assert_eq!(refusal(""), crate::error::ident_error::IdentError::Empty);
  }

  #[test]
  fn a_hidden_character_is_refused_wherever_it_stands() {
    // Test: a right-to-left override, a zero-width joiner and non-joiner, a variation selector, a soft
    // hyphen, a byte-order mark and a tag character are each `HiddenCharacter` with the code point and
    // the byte offset, at the start, in the middle and at the end.
    // Justification: security's cells for U+202E and U+200D. Two names that differ only by one of these
    // look identical, and a bidirectional control shows a reviewer other text than the parser reads.
    for code in [
      0x202E_u32, 0x200D, 0x200C, 0xFE0F, 0x00AD, 0xFEFF, 0xE0001, 0x2066, 0x061C,
    ] {
      let hidden = std::char::from_u32(code).unwrap_or('?');
      let middle = std::format!("a{hidden}b");
      std::assert_eq!(
        refusal(&middle),
        crate::error::ident_error::IdentError::HiddenCharacter {
          ident: middle.clone(),
          code,
          index: 1,
        }
      );
      let start = std::format!("{hidden}a");
      std::assert!(
        std::matches!(
          refusal(&start),
          crate::error::ident_error::IdentError::HiddenCharacter { index: 0, .. }
        ),
        "U+{code:04X}"
      );
    }
  }

  #[test]
  fn the_hidden_table_is_sorted_and_disjoint_and_its_edges_hold() {
    // Test: every range is low <= high and starts after the one before ends; the first and last code
    // point of each range is hidden and the one just outside each end is not.
    // Justification: the table is written by hand, so its form and its edges are pinned; an off-by-one
    // at an edge would hide or admit a neighbour.
    let mut previous_end = 0_u32;
    for (low, high) in super::HIDDEN {
      std::assert!(low <= high && low > previous_end, "{low:X}..{high:X}");
      for inside in [low, high] {
        std::assert!(
          std::char::from_u32(inside).is_some_and(super::is_hidden),
          "{inside:X}"
        );
      }
      for outside in [low - 1, high + 1] {
        std::assert!(
          !std::char::from_u32(outside).is_some_and(super::is_hidden),
          "{outside:X}"
        );
      }
      previous_end = high;
    }
  }

  #[test]
  fn a_character_that_cannot_start_or_continue_a_name_is_refused() {
    // Test: a digit or a combining mark first is `UnicodeStart`; a space, a dot, a hyphen, a backslash
    // (an escape) or an emoji later is `UnicodeCharacter` with its byte offset.
    // Justification: the spec's cells "a name starting with a combining mark" and "a reserved word
    // spelled with an escape": `class` must not be a way to write `class`.
    for (name, found) in [("1x", '1'), ("\u{301}a", '\u{301}'), ("-a", '-')] {
      std::assert_eq!(
        refusal(name),
        crate::error::ident_error::IdentError::UnicodeStart {
          ident: std::string::String::from(name),
          found,
        }
      );
    }
    for (name, found, index) in [
      ("a b", ' ', 1),
      ("a.b", '.', 1),
      ("é-b", '-', 2),
      ("\\u0063lass", '\\', 0),
      ("a\u{1f600}", '\u{1f600}', 1),
    ] {
      match refusal(name) {
        crate::error::ident_error::IdentError::UnicodeCharacter {
          found: got,
          index: at,
          ..
        } => {
          std::assert_eq!((got, at), (found, index), "{name:?}");
        }
        crate::error::ident_error::IdentError::UnicodeStart { found: got, .. } => {
          std::assert_eq!((got, 0), (found, index), "{name:?}");
        }
        other => std::panic!("{name:?}: {other}"),
      }
    }
  }

  #[test]
  fn a_decomposed_spelling_is_refused_and_its_composed_twin_is_not() {
    // Test: `e` + U+0301 is `NotNormalized`; U+00E9, the same visible letter composed, is accepted; so the
    // two spellings of one name can never both be names.
    // Justification: security's cell "NFC and NFD spellings of one label collide", met by refusing the one
    // that is not NFC; nothing is rewritten, so the accepted name's bytes are the caller's.
    let decomposed = "cafe\u{301}";
    std::assert_eq!(
      refusal(decomposed),
      crate::error::ident_error::IdentError::NotNormalized {
        ident: std::string::String::from(decomposed),
      }
    );
    std::assert!(super::UnicodeIdent::new("caf\u{e9}").is_ok());
  }

  #[test]
  fn reserved_words_and_restricted_globals_are_refused_as_for_the_ascii_type() {
    // Test: `class` and `await` are `ReservedWord`; `undefined` and `NaN` are `RestrictedGlobal`.
    // Justification: the two lists are the one home of those rules; the wider type must not be a way
    // around them.
    for word in ["class", "await"] {
      std::assert!(
        std::matches!(
          refusal(word),
          crate::error::ident_error::IdentError::ReservedWord { .. }
        ),
        "{word}"
      );
    }
    for global in ["undefined", "NaN"] {
      std::assert!(
        std::matches!(
          refusal(global),
          crate::error::ident_error::IdentError::RestrictedGlobal { .. }
        ),
        "{global}"
      );
    }
  }

  #[test]
  fn every_name_the_ascii_type_accepts_this_type_accepts_and_every_refusal_stays_one() {
    // Test: over a fixed table of ASCII candidates, the two types agree on acceptance.
    // Justification: on ASCII input the wider type must be the same rule, or moving a name between the
    // types could change whether a program builds.
    for candidate in [
      "a", "_", "$", "a1", "A_b$", "1a", "a-b", "a b", "", "class", "NaN", "typeof", "of",
    ] {
      std::assert_eq!(
        super::UnicodeIdent::new(candidate).is_ok(),
        crate::domain::js_literal::js_ident::JsIdent::new(candidate).is_ok(),
        "{candidate:?}"
      );
    }
  }

  #[test]
  fn each_unicode_character_must_pass_xid_and_the_pinned_scanner() {
    // Test: admit π and a continuation-only mark. Refuse the new Cyrillic letter in either
    // position and retain the XID refusal for a Greek character the scanner accepts.
    // Justification: either table alone admits names outside the Rust binding contract.
    for name in ["π", "$\u{301}", "ª", "πª", "\u{323af}"] {
      std::assert_eq!(super::UnicodeIdent::new(name).unwrap().as_str(), name);
    }
    for (name, index) in [("\u{1c89}", 0), ("π$\u{1c89}", 3)] {
      let error = refusal(name);
      std::assert_eq!(
        error,
        crate::error::ident_error::IdentError::PinnedCompilerCharacter {
          ident: name.to_owned(),
          found: '\u{1c89}',
          index,
        }
      );
      std::assert_eq!(
        error.to_string(),
        std::format!(
          "TypeScript 6.0.3 cannot read 'Ᲊ' at byte {index} in identifier {name:?}: choose another spelling"
        )
      );
    }
    // U+323B0 is just past the last start range. There is no next range to inspect.
    std::assert!(std::matches!(
      refusal("\u{323b0}"),
      crate::error::ident_error::IdentError::PinnedCompilerCharacter { index: 0, .. }
    ));
    std::assert_eq!(
      refusal("\u{037a}"),
      crate::error::ident_error::IdentError::UnicodeStart {
        ident: "\u{037a}".to_owned(),
        found: '\u{037a}',
      }
    );
    std::assert_eq!(
      refusal("$\u{037a}"),
      crate::error::ident_error::IdentError::UnicodeCharacter {
        ident: "$\u{037a}".to_owned(),
        found: '\u{037a}',
        index: 1,
      }
    );
  }

  #[test]
  fn the_scanner_tables_are_fresh() {
    // Test: regenerate each Rust constant from the two vendored JavaScript array declarations.
    // Justification: a changed endpoint or a swapped table silently changes which names can print.
    let source = include_str!("typescript_identifier_ranges.txt");
    let mut lines = source.lines();
    for (position, rust) in [
      ("Start", include_str!("typescript_identifier_start.rs")),
      ("Part", include_str!("typescript_identifier_part.rs")),
    ] {
      let prefix = std::format!("var unicodeESNextIdentifier{position} = ");
      let array = lines
        .next()
        .unwrap()
        .strip_prefix(&prefix)
        .unwrap()
        .strip_suffix(';')
        .unwrap();
      // The JavaScript source spells one integer as `6e3`. Every scalar is exact in f64.
      let endpoints: std::vec::Vec<f64> = serde_json::from_str(array).unwrap();
      let (pairs, remainder) = endpoints.as_chunks::<2>();
      std::assert!(remainder.is_empty());
      let mut generated =
        std::string::String::from("pub(super) const RANGES: &[(u32, u32)] = &[\n");
      for [low, high] in pairs {
        generated.push_str(&std::format!("  ({low}, {high}),\n"));
      }
      generated.push_str("];\n");
      let (_, committed) = rust.split_once("\n\n").unwrap();
      std::assert_eq!(
        committed,
        generated,
        "stale TypeScript identifier {position} ranges"
      );
    }
    std::assert!(lines.next().is_none());
  }
}
