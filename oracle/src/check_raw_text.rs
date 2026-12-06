//! `check_raw_text`: does a printed script's text, byte for byte as written, hold an HTML script-data hazard or a
//! raw line separator?
//!
//! The other checks cannot see how a value was SPELLED. oxc prints each string from its cooked value, and the digest
//! compares cooked values, so `'\u003c/script>'` and `'</script>'` erase and digest alike; yet inside an inline
//! `<script>` element the second ends the element there. This scan reads the printed text itself and refuses it
//! when, with ASCII letters folded to lower case, it holds:
//!
//! - `</script`, which ends the script element;
//! - `<!--`, which enters the script-data escaped state (and in a classic script opens an Annex B comment);
//! - `<script`, which inside the escaped state enters the double-escaped state, where a later `</script>` no longer
//!   ends the element;
//!
//! or holds U+2028 or U+2029 raw.
//!
//! That is the generator's list exactly: the three hazards its one scanner names and the two separators its string
//! and comment encoders escape, spelled here a second time on purpose, since the oracle shares no code with the
//! generator. NOT `-->`: the string encoder leaves it raw (the corpus holds `'\u003c!-- c -->'`), which is harmless
//! once `<!--` cannot form, so a scan for it would refuse correct output. The folding is ASCII only, as the HTML
//! tokenizer's is: a non-ASCII look-alike (`ſ`, U+017F) is not a hazard.
//!
//! It reads each `.ts` and `.js` of a corpus pair (`corpus`) and the text of each script element of a printed
//! Svelte component (`check_svelte_corpus`), never a component's whole file: its `<script>` tags are the printer's
//! own, and its markup is not script data.
//!
//! Revision History
//! - 2026-11-27T21:17:15Z @AI(typewright-v1, the security landing, on the owner's ruling "One reductive landing first"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// `Ok` when `text`, printed as `language`, holds no raw hazard; otherwise the first one, by its byte offset.
pub fn check_raw_text(
  text: &str,
  language: crate::language::Language,
) -> std::result::Result<(), crate::oracle_error::OracleError> {
  // Folding only ASCII letters keeps every byte where it was, so an offset in the folded text is one in `text`.
  let folded = text.to_ascii_lowercase();
  let first = ["</script", "<!--", "<script", "\u{2028}", "\u{2029}"]
    .into_iter()
    .filter_map(|hazard| folded.find(hazard).map(|offset| (offset, hazard)))
    .min();
  match first {
    std::option::Option::None => std::result::Result::Ok(()),
    std::option::Option::Some((offset, hazard)) => {
      std::result::Result::Err(crate::oracle_error::OracleError::RawHazard {
        hazard,
        language,
        offset,
      })
    }
  }
}

#[cfg(test)]
mod tests {
  /// The hazard and offset the refusal of `text` names, or `None` when it passes.
  fn found(text: &str) -> std::option::Option<(&'static str, usize)> {
    match super::check_raw_text(text, crate::language::Language::JavaScript) {
      std::result::Result::Ok(()) => std::option::Option::None,
      std::result::Result::Err(crate::oracle_error::OracleError::RawHazard {
        hazard,
        language: crate::language::Language::JavaScript,
        offset,
      }) => std::option::Option::Some((hazard, offset)),
      std::result::Result::Err(other) => std::panic!("{text:?}: {other}"),
    }
  }

  #[test]
  fn each_raw_hazard_is_refused_in_any_ascii_case_at_its_byte_offset() {
    // Test: `</script`, `<!--` and `<script`, in lower and mixed case, and a raw U+2028 and U+2029, are each refused
    // as themselves at the byte where they start, a two-byte character before one counted as two; with two in one
    // text, the earlier is the one named, whichever kind it is.
    // Justification: these are the generator's hazards and separators. The HTML tokenizer matches `script` ASCII
    // case-insensitively, so the scan must; and a refusal that named another hazard or place would aim the fix at
    // the wrong text.
    for (text, hazard, offset) in [
      ("x('</script>');", "</script", 3),
      ("x('</ScRiPt >');", "</script", 3),
      ("x('<!--');", "<!--", 3),
      ("x('<SCRIPT>');", "<script", 3),
      ("x('\u{e9}<script');", "<script", 5),
      ("x('a\u{2028}');", "\u{2028}", 4),
      ("x('a\u{2029}');", "\u{2029}", 4),
      ("x('\u{2029}', '<!--');", "\u{2029}", 3),
      ("x('<!--', '\u{2028}');", "<!--", 3),
    ] {
      std::assert_eq!(
        found(text),
        std::option::Option::Some((hazard, offset)),
        "{text:?}"
      );
    }
  }

  #[test]
  fn the_escaped_spellings_and_the_near_misses_pass() {
    // Test: each hazard and separator spelled as the encoder escapes it, `-->` raw, another element's closing tag, a
    // short prefix of each hazard, a non-ASCII look-alike of `script`, two spaced comparisons and a type argument
    // written `< string>` all pass, as does the empty text.
    // Justification: the generator prints each of these (a type argument is spaced after its `<`, and `-->` stays
    // raw inside a string); a scan that refused them would refuse correct output and stop the corpus gate.
    for text in [
      "x('\\u003c/script>', '\\u003c!-- c -->', '\\u003cscript', '\\u2028\\u2029');",
      "x('</span>', '<!-', '</scrip', '<scrip', '</\u{17f}cript', '-->');",
      "if (a < b && c <= d) {\n  const e: Record< string, number> = {};\n}\n",
      "",
    ] {
      std::assert_eq!(found(text), std::option::Option::None, "{text:?}");
    }
  }
}
