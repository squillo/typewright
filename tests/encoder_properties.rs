//! The one encoder's property suite and fixed vectors (PRD-875 W0-A; plan D5; SQUILLO_BOOK ch15
//! §527 "The one encoder").
//!
//! Properties, over generated text biased toward every escape the encoder makes (the three HTML
//! script-data hazards in mixed case, the quotes, `${`, backslashes, controls and U+2028/U+2029,
//! interleaved with arbitrary characters):
//! - for any text with no D5 hazard, `Double` output equals `serde_json::to_string`;
//! - in every style the output never contains a raw hazard, U+2028/U+2029 or a C0 control, never an
//!   unescaped quote of its own style, and (in `Template`) never an unescaped `${`;
//! - `serde_json::from_str` of `Double` output returns the input.
//!
//! Fixed vectors pin each escape in each style, and a 1 MiB input proves the encoder is linear and
//! complete at size.
//!
//! The ORACLES here are independent of the code under test: a hazard is found by an ASCII-lowercased
//! substring search, never by asking the crate's own scanner, so a scanner defect cannot hide an
//! encoder defect. Runs are deterministic: a fixed case count, proptest's fixed ChaCha seed, and
//! failure persistence off, so a gate run never writes a regression file and never varies.
//!
//! Revision History
//! - 2026-10-15T02:50:00Z @AI(PRD-875 W0-A): NEW. Four properties, the fixed-vector table, 1 MiB.
//! - 2026-10-15T05:00:00Z @AI(PRD-875 W0-A review fix): the serde_json property draws from a
//!   hazard-free fragment soup and FILTERS hazardous cases instead of passing them (most of the full
//!   soup's cases carried a hazard, so most of them passed without testing anything).
//! - 2026-10-22T14:50:00Z @AI(PRD-875-EXT TW-3): the `trybuild` marker for the new dev-dependency.
//! - 2026-10-23T13:35:21Z @AI(PRD-875-EXT TW-1): the package and every path in this file renamed squillo_tsgen -> typewright (name only; no behaviour change).
//! - 2026-10-23T14:19:01Z @AI(PRD-875-EXT production readiness): a blank doc line ends the property list before the paragraph (clippy::doc_lazy_continuation); no test or pin changed.
//! - 2026-11-15T00:30:00Z @AI(PRD-875-EXT TW-11 S1): the comment encoder's two properties (nothing raw; the
//!   body decodes back to its input) and a 1 MiB input, with a decoder and a raw-text check written here.
//! - 2026-11-15T05:30:00Z @AI(PRD-875-EXT TW-11 S1, L14): the markers for the two new dependencies (`unicode-ident`, `unicode-normalization`).
//! - 2026-11-19T15:56:14Z @AI(PRD-875-EXT, the Rust front end, on Scott's ruling "Trace its serde impl"): the `serde-trace` feature's two crates marked, present only on an `--all-features` leg.

// The crate's other dependencies are not exercised here; the house marker keeps
// `unused_crate_dependencies` (workspace `warn`) quiet for this test target.
extern crate hexser as _;
extern crate squillo_neutrality_guard as _;
extern crate thiserror as _;
extern crate trybuild as _;
extern crate unicode_ident as _;
extern crate unicode_normalization as _;
// Present only when the optional parse-only `syntax` feature is on (an `--all-features` leg).
#[cfg(feature = "syntax")]
extern crate boa_ast as _;
#[cfg(feature = "syntax")]
extern crate boa_interner as _;
#[cfg(feature = "syntax")]
extern crate boa_parser as _;
// Present only when the optional `serde-trace` feature is on (an `--all-features` leg).
#[cfg(feature = "serde-trace")]
extern crate serde as _;
#[cfg(feature = "serde-trace")]
extern crate serde_reflection as _;

/// Cases per property. Fixed, so every gate run is the same run.
const CASES: u32 = 512;

/// The three HTML script-data hazards, lowercase, as the independent oracle spells them.
const HAZARDS: [&str; 3] = ["<!--", "<script", "</script"];

/// Fragments the generator draws from, so every escape the encoder makes is exercised often.
const FRAGMENTS: &[&str] = &[
  "<!--",
  "<script",
  "</script",
  "</SCRIPT",
  "<ScRiPt",
  "</script>",
  "<",
  "!",
  "-",
  "/",
  "'",
  "\"",
  "`",
  "$",
  "{",
  "${",
  "\\",
  "\n",
  "\r",
  "\t",
  "\u{0}",
  "\u{1f}",
  "\u{7f}",
  "\u{2028}",
  "\u{2029}",
  "\u{e9}",
  "\u{1f600}",
  "</span>",
  "a",
];

/// The escape-bearing fragments that are NOT a D5 hazard, for the serde_json property: every quote,
/// `$`, `{`, `\`, every control the encoder escapes, non-ASCII, and the near-misses of a hazard
/// (`<`, `!`, `-`, `/`, `</span>`), which must print exactly as serde_json prints them.
const HAZARD_FREE_FRAGMENTS: &[&str] = &[
  "<",
  "!",
  "-",
  "/",
  "'",
  "\"",
  "`",
  "$",
  "{",
  "${",
  "\\",
  "\n",
  "\r",
  "\t",
  "\u{0}",
  "\u{1f}",
  "\u{7f}",
  "\u{e9}",
  "\u{1f600}",
  "</span>",
  "a",
];

/// A deterministic runner: fixed cases, the fixed ChaCha seed, no persistence file.
fn runner() -> proptest::test_runner::TestRunner {
  let config = proptest::test_runner::Config {
    cases: CASES,
    failure_persistence: std::option::Option::None,
    ..proptest::test_runner::Config::default()
  };
  proptest::test_runner::TestRunner::new_with_rng(
    config,
    proptest::test_runner::TestRng::deterministic_rng(proptest::test_runner::RngAlgorithm::ChaCha),
  )
}

/// One fragment: one of `listed` or any single character.
fn fragment(
  listed: &'static [&'static str],
) -> proptest::strategy::BoxedStrategy<std::string::String> {
  let listed = proptest::strategy::Strategy::prop_map(
    proptest::sample::select(listed),
    |text: &'static str| std::string::String::from(text),
  );
  let any_char = proptest::strategy::Strategy::prop_map(proptest::char::any(), |ch: char| {
    std::string::String::from(ch)
  });
  proptest::strategy::Strategy::boxed(proptest::strategy::Union::new(std::vec![
    proptest::strategy::Strategy::boxed(listed),
    proptest::strategy::Strategy::boxed(any_char),
  ]))
}

/// Text built from up to 48 fragments of `listed` and single characters.
fn soup_of(
  listed: &'static [&'static str],
) -> proptest::strategy::BoxedStrategy<std::string::String> {
  let parts = proptest::collection::vec(fragment(listed), 0..48);
  proptest::strategy::Strategy::boxed(proptest::strategy::Strategy::prop_map(
    parts,
    |parts: std::vec::Vec<std::string::String>| parts.concat(),
  ))
}

/// Text biased toward every escape the encoder makes, hazards included.
fn soup() -> proptest::strategy::BoxedStrategy<std::string::String> {
  soup_of(FRAGMENTS)
}

/// `strategy`'s text with every case that carries a D5 hazard FILTERED OUT (not passed vacuously),
/// so each counted case tests the property. The hazard-free soup makes a filtered case rare (a
/// hazard has to be assembled from single fragments), well inside proptest's reject budget.
fn hazard_free(
  strategy: proptest::strategy::BoxedStrategy<std::string::String>,
) -> proptest::strategy::BoxedStrategy<std::string::String> {
  proptest::strategy::Strategy::boxed(proptest::strategy::Strategy::prop_filter(
    strategy,
    "carries a D5 hazard",
    |text: &std::string::String| !has_d5_hazard(text),
  ))
}

/// The independent oracle: whether `text` holds any hazard (ASCII case-insensitive) or U+2028/9.
fn has_d5_hazard(text: &str) -> bool {
  let lower = text.to_ascii_lowercase();
  HAZARDS.iter().any(|hazard| lower.contains(hazard)) || text.contains(['\u{2028}', '\u{2029}'])
}

/// Fails unless `output` is one closed literal of `style` with no raw hazard, line separator,
/// control, unescaped quote or (in `Template`) unescaped `${`.
fn check_closed_literal(
  output: &str,
  style: typewright::domain::js_literal::quote_style::QuoteStyle,
) -> std::result::Result<(), proptest::test_runner::TestCaseError> {
  let quote = typewright::domain::js_literal::quote_style::QuoteStyle::quote_char(style);
  let lower = output.to_ascii_lowercase();
  if HAZARDS.iter().any(|hazard| lower.contains(hazard)) {
    return std::result::Result::Err(proptest::test_runner::TestCaseError::fail(std::format!(
      "raw hazard in {output:?}"
    )));
  }
  if output
    .chars()
    .any(|ch| ch < '\u{20}' || ch == '\u{2028}' || ch == '\u{2029}')
  {
    return std::result::Result::Err(proptest::test_runner::TestCaseError::fail(std::format!(
      "raw control or separator in {output:?}"
    )));
  }
  let inner = match output
    .strip_prefix(quote)
    .and_then(|rest| rest.strip_suffix(quote))
  {
    std::option::Option::Some(inner) => inner,
    std::option::Option::None => {
      return std::result::Result::Err(proptest::test_runner::TestCaseError::fail(std::format!(
        "not quoted with {quote:?}: {output:?}"
      )));
    }
  };
  check_inner_escapes(inner, quote, style)
}

/// Walks a literal's inside: after a `\` the next character is escaped; otherwise the style's quote
/// and (in `Template`) a `$` before `{` must not appear.
fn check_inner_escapes(
  inner: &str,
  quote: char,
  style: typewright::domain::js_literal::quote_style::QuoteStyle,
) -> std::result::Result<(), proptest::test_runner::TestCaseError> {
  let template = style == typewright::domain::js_literal::quote_style::QuoteStyle::Template;
  let mut chars = inner.chars().peekable();
  while let std::option::Option::Some(ch) = chars.next() {
    if ch == '\\' {
      if chars.next().is_none() {
        return std::result::Result::Err(proptest::test_runner::TestCaseError::fail(
          "a trailing `\\` escapes the closing quote",
        ));
      }
      continue;
    }
    if ch == quote || (template && ch == '$' && chars.peek() == std::option::Option::Some(&'{')) {
      return std::result::Result::Err(proptest::test_runner::TestCaseError::fail(std::format!(
        "unescaped {ch:?} in {inner:?}"
      )));
    }
  }
  std::result::Result::Ok(())
}

/// Runs `property` over `strategy` with the deterministic runner and panics on the first failure.
fn hold(
  strategy: &proptest::strategy::BoxedStrategy<std::string::String>,
  property: impl Fn(
    std::string::String,
  ) -> std::result::Result<(), proptest::test_runner::TestCaseError>,
) {
  let mut runner = runner();
  if let std::result::Result::Err(failure) = runner.run(strategy, property) {
    std::panic!("{failure}");
  }
}

#[test]
fn hazard_free_double_output_equals_serde_json() {
  // Test: on hazard-free text (arbitrary strings, and a soup of every non-hazard escape and every
  // near-miss of a hazard), `Double` output is byte-identical to serde_json's. Hazardous cases are
  // filtered out rather than passed, so all 512 cases of each leg exercise the property.
  // Justification: D5's byte-identity promise to every seam that quoted with serde_json before.
  let double = typewright::domain::js_literal::quote_style::QuoteStyle::Double;
  let check = move |text: std::string::String| {
    let expected = serde_json::Value::String(text.clone()).to_string();
    let printed = typewright::domain::js_literal::encode::encode(&text, double);
    proptest::prop_assert_eq!(printed, expected);
    std::result::Result::Ok(())
  };
  hold(
    &hazard_free(proptest::strategy::Strategy::boxed(
      proptest::arbitrary::any::<std::string::String>(),
    )),
    check,
  );
  hold(&hazard_free(soup_of(HAZARD_FREE_FRAGMENTS)), check);
}

#[test]
fn every_style_prints_one_closed_literal_with_nothing_raw() {
  // Test: in all three styles, no raw hazard, separator, control, unescaped quote or `${`.
  // Justification: each of those is a breakout from the literal or from the inline script element.
  for style in typewright::domain::js_literal::quote_style::QuoteStyle::all() {
    hold(&soup(), move |text: std::string::String| {
      check_closed_literal(
        &typewright::domain::js_literal::encode::encode(&text, style),
        style,
      )
    });
  }
}

#[test]
fn double_output_round_trips_through_serde_json() {
  // Test: parsing `Double` output as JSON returns the input exactly.
  // Justification: the escapes the encoder adds (`\u003c`, `\u2028`) are JSON escapes too, so the
  // literal decodes to the value it was given; a lossy escape would change the script's data.
  let double = typewright::domain::js_literal::quote_style::QuoteStyle::Double;
  hold(&soup(), move |text: std::string::String| {
    let printed = typewright::domain::js_literal::encode::encode(&text, double);
    let decoded: std::string::String = serde_json::from_str(&printed).map_err(|error| {
      proptest::test_runner::TestCaseError::fail(std::format!("{error}: {printed:?}"))
    })?;
    proptest::prop_assert_eq!(decoded, text);
    std::result::Result::Ok(())
  });
}

/// (input, Single, Double, Template): each escape, pinned byte for byte in each style.
const FIXED: [(&str, &str, &str, &str); 13] = [
  (
    "</script>",
    "'\\u003c/script>'",
    "\"\\u003c/script>\"",
    "`\\u003c/script>`",
  ),
  (
    "</SCRIPT ",
    "'\\u003c/SCRIPT '",
    "\"\\u003c/SCRIPT \"",
    "`\\u003c/SCRIPT `",
  ),
  ("<!--", "'\\u003c!--'", "\"\\u003c!--\"", "`\\u003c!--`"),
  (
    "<script",
    "'\\u003cscript'",
    "\"\\u003cscript\"",
    "`\\u003cscript`",
  ),
  ("'", "'\\''", "\"'\"", "`'`"),
  ("\"", "'\"'", "\"\\\"\"", "`\"`"),
  ("`", "'`'", "\"`\"", "`\\``"),
  ("${", "'${'", "\"${\"", "`\\${`"),
  ("\\", "'\\\\'", "\"\\\\\"", "`\\\\`"),
  ("\n", "'\\n'", "\"\\n\"", "`\\n`"),
  ("\u{2028}", "'\\u2028'", "\"\\u2028\"", "`\\u2028`"),
  ("\u{2029}", "'\\u2029'", "\"\\u2029\"", "`\\u2029`"),
  ("</span>", "'</span>'", "\"</span>\"", "`</span>`"),
];

#[test]
fn the_fixed_vectors_print_byte_for_byte() {
  // Test: every row of FIXED, in every style.
  // Justification: the plan's fixed vectors (D5, W0-A); '</span>' proves the narrow rule leaves a
  // non-hazard closing tag untouched, which byte-identical transliteration depends on.
  for (input, single, double, template) in FIXED {
    let printed = |style| typewright::domain::js_literal::encode::encode(input, style);
    std::assert_eq!(
      printed(typewright::domain::js_literal::quote_style::QuoteStyle::Single),
      single
    );
    std::assert_eq!(
      printed(typewright::domain::js_literal::quote_style::QuoteStyle::Double),
      double
    );
    std::assert_eq!(
      printed(typewright::domain::js_literal::quote_style::QuoteStyle::Template),
      template
    );
  }
}

#[test]
fn a_one_mebibyte_input_is_escaped_completely() {
  // Test: 1 MiB of repeated `</script>` escapes every `<` (and only those, length exact), stays
  // hazard-free and round-trips; 1 MiB of hazard-free text equals serde_json's output.
  // Justification: a size-dependent defect (a skipped tail, a quadratic scan) shows only at size.
  let double = typewright::domain::js_literal::quote_style::QuoteStyle::Double;
  let repeats = (1 << 20) / "</script>".len() + 1;
  let hazardous = "</script>".repeat(repeats);
  let printed = typewright::domain::js_literal::encode::encode(&hazardous, double);
  std::assert_eq!(printed.len(), hazardous.len() + 2 + 5 * repeats);
  std::assert!(!has_d5_hazard(&printed));
  let decoded: std::string::String = serde_json::from_str(&printed).expect("Double output is JSON");
  std::assert_eq!(decoded, hazardous);
  let plain = "a".repeat(1 << 20);
  let expected = serde_json::Value::String(plain.clone()).to_string();
  std::assert_eq!(
    typewright::domain::js_literal::encode::encode(&plain, double),
    expected
  );
}

/// Fragments for the comment encoder: everything `FRAGMENTS` biases toward, plus the comment closer,
/// the HTML comment closer, their near-misses and the bidirectional controls.
const COMMENT_FRAGMENTS: &[&str] = &[
  "*/",
  "*",
  "/",
  "*\\/",
  "-->",
  "--",
  ">",
  "<!--",
  "<script",
  "</script",
  "</SCRIPT",
  "<",
  "\\",
  "\\n",
  "\\u{",
  "}",
  "\n",
  "\r",
  "\t",
  "\u{0}",
  "\u{7f}",
  "\u{85}",
  "\u{2028}",
  "\u{2029}",
  "\u{61c}",
  "\u{200e}",
  "\u{200f}",
  "\u{202a}",
  "\u{202e}",
  "\u{2066}",
  "\u{2069}",
  "\u{e9}",
  "\u{1f600}",
  "a",
];

/// The characters a comment body must never hold raw, listed here and not asked of the crate: the
/// line terminators, the controls except TAB, and the bidirectional controls.
fn is_raw_forbidden_in_a_comment(ch: char) -> bool {
  let code = u32::from(ch);
  (code < 0x20 && ch != '\t')
    || (0x7f..=0x9f).contains(&code)
    || code == 0x2028
    || code == 0x2029
    || code == 0x061c
    || code == 0x200e
    || code == 0x200f
    || (0x202a..=0x202e).contains(&code)
    || (0x2066..=0x2069).contains(&code)
}

/// The independent inverse of the comment encoder: `\\`, `\n`, `\r`, `\/` and `\u{X}` back to their
/// characters. `None` when the body holds a backslash that begins none of those.
fn decode_comment(body: &str) -> std::option::Option<std::string::String> {
  let mut out = std::string::String::new();
  let mut rest = body.chars();
  while let std::option::Option::Some(ch) = rest.next() {
    if ch != '\\' {
      out.push(ch);
      continue;
    }
    match rest.next()? {
      '\\' => out.push('\\'),
      'n' => out.push('\n'),
      'r' => out.push('\r'),
      '/' => out.push('/'),
      'u' => {
        if rest.next()? != '{' {
          return std::option::Option::None;
        }
        let digits: std::string::String = rest.by_ref().take_while(|digit| *digit != '}').collect();
        out.push(std::char::from_u32(u32::from_str_radix(&digits, 16).ok()?)?);
      }
      _ => return std::option::Option::None,
    }
  }
  std::option::Option::Some(out)
}

#[test]
fn a_comment_body_holds_nothing_raw() {
  // Test: over text biased toward every sequence the comment encoder neutralises, the body never
  // holds `*/`, a script-data hazard, `-->`, a line terminator, a control or a bidirectional control.
  // Justification: each is a way out of the comment, out of the inline script, or out of the
  // reviewer's sight. The checks are substring searches written here, never the crate's scanner.
  let check = |text: std::string::String| {
    let body = typewright::domain::js_literal::encode_comment::encode_comment(&text);
    let lower = body.to_ascii_lowercase();
    proptest::prop_assert!(!body.contains("*/"), "{:?}", body);
    proptest::prop_assert!(!body.contains("-->"), "{:?}", body);
    proptest::prop_assert!(
      !HAZARDS.iter().any(|hazard| lower.contains(hazard)),
      "{:?}",
      body
    );
    proptest::prop_assert!(
      !body.chars().any(is_raw_forbidden_in_a_comment),
      "{:?}",
      body
    );
    std::result::Result::Ok(())
  };
  hold(&soup_of(COMMENT_FRAGMENTS), check);
  hold(&soup(), check);
}

#[test]
fn a_comment_body_decodes_back_to_its_input() {
  // Test: the decoder written in this file returns the input from the encoder's output.
  // Justification: the encoder is injective, so no two texts print the same comment, and total, so
  // no text is refused.
  let check = |text: std::string::String| {
    let body = typewright::domain::js_literal::encode_comment::encode_comment(&text);
    proptest::prop_assert_eq!(decode_comment(&body), std::option::Option::Some(text));
    std::result::Result::Ok(())
  };
  hold(&soup_of(COMMENT_FRAGMENTS), check);
  hold(
    &proptest::strategy::Strategy::boxed(proptest::arbitrary::any::<std::string::String>()),
    check,
  );
}

#[test]
fn a_one_mebibyte_comment_is_neutralised_completely() {
  // Test: 1 MiB of repeated `*/-->` breaks every closer (length exact) and decodes back.
  // Justification: a size-dependent defect (a skipped tail, a quadratic scan) shows only at size.
  let unit = "*/-->";
  let repeats = (1 << 20) / unit.len() + 1;
  let text = unit.repeat(repeats);
  let body = typewright::domain::js_literal::encode_comment::encode_comment(&text);
  std::assert_eq!(body.len(), text.len() + (1 + 5) * repeats);
  std::assert!(!body.contains("*/"));
  std::assert!(!body.contains("-->"));
  std::assert_eq!(decode_comment(&body), std::option::Option::Some(text));
}
