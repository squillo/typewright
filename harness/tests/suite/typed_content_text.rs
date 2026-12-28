//! A content script's string operations run in Boa: the typed text program of `tests/suite/typed_content_text.rs` in
//! the root crate (G16, for the STC content script).
//!
//! The program is built here through the typed layer and pinned to the same JavaScript. It reports `text.trim()`,
//! `String(text.startsWith(prefix))`, `JSON.stringify(text.split(separator))`, `text.replace(/\s+/g, ' ')`,
//! `text.replace(/\s+/g, '')` and `JSON.stringify(text.trim().split(/\s+/))` for one text, separator and prefix. Each
//! vector builds it for another text and reads the six reports back. The expected values are what Boa gave, and each
//! was checked against what Node (V8) gives for the same expression: white space at either end, the empty string,
//! white space only, Unicode white space (U+00A0, U+3000, U+FEFF, U+2028, U+2003) beside a zero-width space U+200B
//! that is not white space, a separator that does not occur, one at both ends, and an empty separator, which splits
//! a character outside the Basic Multilingual Plane into its two surrogates.
//!
//! Revision History
//! - 2026-12-10T13:33:14Z @AI(typewright-v1 G16-G17 for the STC content script, on the owner's word "CODE EVERYTHING WE CAN!"): NEW.
//! - 2026-12-22T02:29:02Z @AI(typewright-v1 0.2.0 Phase C D, on the owner's ruling "Yes, all of Phase C (Recommended)"): `report` names its place, `InContentScript`, in its type, as `tell`'s parameter does, and `function2` takes a name alone. No expected value changes (census mechanism D).
//! - 2026-12-24T18:00:35Z @AI(typewright-v1 0.2.0 Phase D door, on the owner's ruling "Opaque output (Recommended)"): a `Script` constructor returns a `Program`, so this file reads one (a test that still needs the body model reads it through the transitional `module()`).

type Failure = crate::common::Failure;

/// The keys the program reports under, in the order it reports them.
const KEYS: [&str; 6] = [
  "trimmed",
  "opens",
  "parts",
  "collapsed",
  "stripped",
  "words",
];

/// The JavaScript of the text program for ` Hello,  world\n`, `,` and `Hello`, the bytes
/// `tests/suite/typed_content_text.rs` pins in the root crate.
const PRINTED: &str = "(function () {\n  const text = ' Hello,  world\\n';\n  const separator = ',';\n  report('trimmed', text.trim());\n  report('opens', String(text.startsWith('Hello')));\n  report('parts', JSON.stringify(text.split(separator)));\n  report('collapsed', text.replace(/\\s+/g, ' '));\n  report('stripped', text.replace(/\\s+/g, ''));\n  report('words', JSON.stringify(text.trim().split(/\\s+/)));\n})();\n";

/// `report(key, text);`.
fn tell<'s>(
  b: &mut typewright::rust::block::Block<
    's,
    '_,
    typewright::rust::ts_void::TsVoid,
    typewright::rust::in_content_script::InContentScript,
  >,
  report: &typewright::rust::foreign_global::ForeignGlobal<
    typewright::rust::fn2::Fn2<
      typewright::rust::ts_string::TsString,
      typewright::rust::ts_string::TsString,
      typewright::rust::ts_void::TsVoid,
    >,
    typewright::rust::in_content_script::InContentScript,
  >,
  key: &str,
  text: &typewright::rust::ex::Ex<'s, typewright::rust::ts_string::TsString>,
) -> std::result::Result<(), typewright::error::build_error::BuildError> {
  let key = b.string(key);
  let call = b.foreign_call2(report, &key, text)?;
  b.run(&call)
}

/// The text program of `tests/suite/typed_content_text.rs`, built through the same typed-layer calls.
fn content_text(
  text: &str,
  separator: &str,
  prefix: &str,
) -> std::result::Result<
  typewright::rust::program::Program,
  typewright::error::build_error::BuildError,
> {
  let report = typewright::rust::foreign_global::ForeignGlobal::<
    typewright::rust::fn2::Fn2<
      typewright::rust::ts_string::TsString,
      typewright::rust::ts_string::TsString,
      typewright::rust::ts_void::TsVoid,
    >,
    typewright::rust::in_content_script::InContentScript,
  >::function2("report")?;
  typewright::rust::script::Script::content_script_iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let text = b.constant("text", &b.string(text))?;
      let separator = b.constant("separator", &b.string(separator))?;
      tell(b, &report, "trimmed", &text.trim())?;
      let prefix = b.string(prefix);
      let opens = b.string_of(&text.starts_with(&prefix))?;
      tell(b, &report, "opens", &opens)?;
      let parts = b.json_stringify(&text.split(&separator))?;
      tell(b, &report, "parts", &parts)?;
      tell(b, &report, "collapsed", &text.collapse_whitespace())?;
      tell(b, &report, "stripped", &text.strip_whitespace())?;
      let words = b.json_stringify(&text.split_whitespace())?;
      tell(b, &report, "words", &words)
    },
  )
}

/// The six reports of the text program for `text`, `separator` and `prefix`, run after a `report` that publishes.
fn reports(text: &str, separator: &str, prefix: &str) -> std::result::Result<[String; 6], Failure> {
  let program = content_text(text, separator, prefix)?;
  let report = crate::common::Expr::value_arrow(
    std::vec![
      typewright::domain::ts_module::binding::Binding::untyped(crate::common::ident("key")?),
      typewright::domain::ts_module::binding::Binding::untyped(crate::common::ident("text")?),
    ],
    std::option::Option::None,
    crate::common::Expr::call(
      crate::common::name(typewright::domain::vectors::host::publish_global::PUBLISH_GLOBAL)?,
      std::vec![crate::common::name("key")?, crate::common::name("text")?],
    ),
  );
  let mut body = std::vec![crate::common::set_global("report", report)?];
  body.extend(program.module().body().iter().cloned());
  let values = crate::common::values(body, &KEYS)?;
  let mut texts: [String; 6] = std::default::Default::default();
  for (slot, value) in texts.iter_mut().zip(values) {
    *slot = value
      .as_str()
      .ok_or_else(|| std::format!("a report that is not text: {value}"))?
      .to_owned();
  }
  std::result::Result::Ok(texts)
}

#[test]
fn the_text_program_prints_the_javascript_the_root_crate_pins() -> std::result::Result<(), Failure>
{
  // Test: the text program built here prints the JavaScript `tests/suite/typed_content_text.rs` pins.
  // Justification: the vectors below run this program, so it must be the one the root crate pins and the oracle and
  // the TypeScript compiler check, not a lookalike.
  let module = content_text(" Hello,  world\n", ",", "Hello")?;
  std::assert_eq!(
    typewright::domain::compile_native::compile_native(module.module()).js(),
    PRINTED
  );
  std::result::Result::Ok(())
}

#[test]
fn white_space_at_either_end_is_trimmed_collapsed_to_one_space_and_never_a_word()
-> std::result::Result<(), Failure> {
  // Test: on ` Hello,  world\n`, `trim` gives `Hello,  world`, the test for `Hello` is `false` (the text begins with a
  // space), the split on `,` keeps both ends' white space, the collapse gives ` Hello, world ` (each run, an end
  // included, one space), the strip gives `Hello,world`, and the words are `["Hello,","world"]`, no empty first or
  // last word.
  // Justification: text read from a page begins and ends with white space; the words are trimmed first so that
  // JavaScript's empty first and last parts never reach the program, while the collapse keeps the ends as one space,
  // as documented.
  std::assert_eq!(
    reports(" Hello,  world\n", ",", "Hello")?,
    [
      "Hello,  world",
      "false",
      "[\" Hello\",\"  world\\n\"]",
      " Hello, world ",
      "Hello,world",
      "[\"Hello,\",\"world\"]",
    ]
  );
  std::result::Result::Ok(())
}

#[test]
fn the_empty_string_and_white_space_only_give_one_empty_word() -> std::result::Result<(), Failure> {
  // Test: on the empty string, with the empty prefix, `trim` gives `''`, the test is `true`, the split on `,` gives
  // `[""]`, the collapse and the strip give `''`, and the words are `[""]`; on `  \t\n ` with the prefix ` `, `trim`
  // gives `''`, the test is `true`, the split on `,` gives the text whole, the collapse gives one space, the strip
  // `''`, and the words are `[""]` again.
  // Justification: text that is empty after trimming is the one case where the words are not all non-empty: it gives
  // one empty word, never `[]`, and the documentation says so; an empty prefix begins every string.
  std::assert_eq!(
    reports("", ",", "")?,
    ["", "true", "[\"\"]", "", "", "[\"\"]"]
  );
  std::assert_eq!(
    reports("  \t\n ", ",", " ")?,
    ["", "true", "[\"  \\t\\n \"]", " ", "", "[\"\"]"]
  );
  std::result::Result::Ok(())
}

#[test]
fn unicode_white_space_is_white_space_and_a_zero_width_space_is_not()
-> std::result::Result<(), Failure> {
  // Test: on U+00A0 `a` U+3000 `b` U+FEFF `c` U+2028 `d` U+200B `e` U+2003, `trim` drops the U+00A0 and the U+2003,
  // the test for U+00A0 is `true`, the split on U+3000 gives two parts, the collapse turns each of U+00A0, U+3000,
  // U+FEFF, U+2028 and U+2003 into one space, the strip removes all five, and the words are `a`, `b`, `c` and
  // `d` U+200B `e`: U+200B is kept everywhere.
  // Justification: `\s` and `trim` are ECMAScript's WhiteSpace and LineTerminator, Unicode space separators, the byte
  // order mark and the line separator included, and a zero-width space is not one; a content script reads such text
  // from pages, and the documentation names this set.
  std::assert_eq!(
    reports(
      "\u{a0}a\u{3000}b\u{feff}c\u{2028}d\u{200b}e\u{2003}",
      "\u{3000}",
      "\u{a0}"
    )?,
    [
      "a\u{3000}b\u{feff}c\u{2028}d\u{200b}e",
      "true",
      "[\"\u{a0}a\",\"b\u{feff}c\u{2028}d\u{200b}e\u{2003}\"]",
      " a b c d\u{200b}e ",
      "abcd\u{200b}e",
      "[\"a\",\"b\",\"c\",\"d\u{200b}e\"]",
    ]
  );
  std::result::Result::Ok(())
}

#[test]
fn a_separator_absent_at_the_ends_or_empty_splits_as_lib_says() -> std::result::Result<(), Failure>
{
  // Test: on `a b` split on `;`, absent, the parts are the text whole, and the test for `A` is `false` (no case
  // folding); on `,a,` split on `,`, the parts are an empty first part, `a` and an empty last part; on `a` U+1F600
  // split on the empty separator, the parts are `a` and the two surrogates of U+1F600, which `JSON.stringify` writes
  // as escapes.
  // Justification: `split` takes a string, matched character for character; a separator that is absent gives one
  // part, one at the ends gives empty parts, and an empty separator splits by UTF-16 code units, as the documentation
  // says, so a program that splits on `''` is warned that it can break a character.
  let absent = reports("a b", ";", "A")?;
  std::assert_eq!(absent[1], "false");
  std::assert_eq!(absent[2], "[\"a b\"]");
  std::assert_eq!(reports(",a,", ",", ",")?[2], "[\"\",\"a\",\"\"]");
  std::assert_eq!(
    reports("a\u{1f600}", "", "a")?[2],
    "[\"a\",\"\\ud83d\",\"\\ude00\"]"
  );
  std::result::Result::Ok(())
}
