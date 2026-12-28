//! A content script's text and storage changes in two typed programs (G16-G17, for the STC content script).
//!
//! `content_text` reads one piece of text, as a content script reads it from a page, and reports what each string
//! operation the typed layer offers for it gives: `trim`, `starts_with`, `split` on a string, and the three white-space
//! operations, each printing one pattern the library owns (`collapse_whitespace`, `strip_whitespace`,
//! `split_whitespace`). A list is reported as its JSON text.
//!
//! ```text
//! (function () {
//!   const text = ' Hello,  world\n';
//!   const separator = ',';
//!   report('trimmed', text.trim());
//!   report('opens', String(text.startsWith('Hello')));
//!   report('parts', JSON.stringify(text.split(separator)));
//!   report('collapsed', text.replace(/\s+/g, ' '));
//!   report('stripped', text.replace(/\s+/g, ''));
//!   report('words', JSON.stringify(text.trim().split(/\s+/)));
//! })();
//! ```
//!
//! `storage_changes` listens on `chrome.storage.onChanged` and reports the changes as JSON text and the area's name.
//!
//! ```text
//! (function () {
//!   chrome.storage.onChanged.addListener((changes, area) => {
//!     report('changes', JSON.stringify(changes));
//!     report('area', area);
//!   });
//! })();
//! ```
//!
//! Both are content scripts (`Script::content_script_iife`), and `report(key, text)` is the consumer's declared
//! function. Each is byte-pinned in both projections and in its audit projection, and written to the corpus with its
//! typed-layer label, where the oracle reads the regular-expression literals. The harness runs the same programs
//! (`harness/tests/suite/typed_content_text.rs`, over many texts, and `harness/tests/suite/modules.rs`, against the
//! stand-in `chrome`), pinned to the same JavaScript.
//!
//! Revision History
//! - 2026-12-10T13:33:14Z @AI(typewright-v1 G16-G17 for the STC content script, on the owner's word "CODE EVERYTHING WE CAN!"): NEW.
//! - 2026-12-22T02:29:10Z @AI(typewright-v1 0.2.0 Phase C D, on the owner's ruling "Yes, all of Phase C (Recommended)"): `report` names its place, `InContentScript`, in its return type, as `tell`'s parameter does, and `function2` takes a name alone. No expected value changes (census mechanism D).
//! - 2026-12-24T17:58:30Z @AI(typewright-v1 0.2.0 Phase D door, on the owner's ruling "Opaque output (Recommended)"): a `Script` constructor returns a `Program`, so this file reads one (a test that still needs the body model reads it through the transitional `module()`).

/// The consumer's `report(key, text)`, declared for a content script.
fn report() -> std::result::Result<
  typewright::rust::foreign_global::ForeignGlobal<
    typewright::rust::fn2::Fn2<
      typewright::rust::ts_string::TsString,
      typewright::rust::ts_string::TsString,
      typewright::rust::ts_void::TsVoid,
    >,
    typewright::rust::in_content_script::InContentScript,
  >,
  typewright::error::build_error::BuildError,
> {
  typewright::rust::foreign_global::ForeignGlobal::function2("report")
}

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

/// The text program: `text` trimmed, tested for `prefix`, split on `separator`, its white space collapsed and
/// stripped, and its words, each reported.
fn content_text(
  text: &str,
  separator: &str,
  prefix: &str,
) -> std::result::Result<
  typewright::rust::program::Program,
  typewright::error::build_error::BuildError,
> {
  let report = report()?;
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

/// The storage program: a listener on `chrome.storage.onChanged` that reports the changes as JSON text and the
/// area's name.
fn storage_changes() -> std::result::Result<
  typewright::rust::program::Program,
  typewright::error::build_error::BuildError,
> {
  let report = report()?;
  typewright::rust::script::Script::content_script_iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let listener = b.void_arrow2::<
        typewright::rust::json_value::JsonValue,
        typewright::rust::ts_string::TsString,
        _,
      >(["changes", "area"], |b, changes, area| {
        let text = b.json_stringify(changes)?;
        tell(b, &report, "changes", &text)?;
        tell(b, &report, "area", area)
      })?;
      let call = b.storage_on_changed(&listener)?;
      b.run(&call)
    },
  )
}

#[test]
fn the_text_program_prints_each_string_operation_and_is_emitted_for_the_oracle()
-> std::result::Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: the text program prints `text.trim()`, `text.startsWith('Hello')`, `text.split(separator)`,
  // `text.replace(/\s+/g, ' ')`, `text.replace(/\s+/g, '')` and `text.trim().split(/\s+/)` byte for byte, the
  // TypeScript with `report` declared and the JavaScript without; its audit projection types `text` and `separator` as
  // `string`; and the pair the corpus holds, with its typed-layer label, is the pair compiled.
  // Justification: these are the content script's string operations, so each must print exactly lib's spelling with
  // the library's own patterns; the oracle reads the written pair, regular-expression literals included, against the
  // model's digest, and the pinned TypeScript compiler checks the TypeScript with a stand-in `chrome`.
  let module = content_text(" Hello,  world\n", ",", "Hello")?;
  let artifact = typewright::domain::compile_native::compile_native(module.module());
  let body = "(function () {\n  const text = ' Hello,  world\\n';\n  const separator = ',';\n  report('trimmed', text.trim());\n  report('opens', String(text.startsWith('Hello')));\n  report('parts', JSON.stringify(text.split(separator)));\n  report('collapsed', text.replace(/\\s+/g, ' '));\n  report('stripped', text.replace(/\\s+/g, ''));\n  report('words', JSON.stringify(text.trim().split(/\\s+/)));\n})();\n";
  let declared = "declare var report: (a: string, b: string) => void;\n";
  std::assert_eq!(artifact.ts(), std::format!("{declared}{body}"));
  std::assert_eq!(artifact.js(), body);
  std::assert_eq!(
    artifact.audit_ts(),
    std::format!(
      "{declared}{}",
      body
        .replace("const text =", "const text: string =")
        .replace("const separator =", "const separator: string =")
    )
  );
  let (typescript, javascript) =
    crate::corpus_typed::emit_typed("typed_content_text", module.module())?;
  std::assert_eq!(std::fs::read_to_string(&typescript)?, artifact.ts());
  std::assert_eq!(std::fs::read_to_string(&javascript)?, artifact.js());
  std::assert_eq!(
    std::fs::read_to_string(typescript.with_extension("layer"))?,
    "typed\n"
  );
  std::result::Result::Ok(())
}

#[test]
fn the_storage_program_prints_the_on_changed_listener_and_is_emitted_for_the_oracle()
-> std::result::Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: the storage program prints `chrome.storage.onChanged.addListener(…)` with a listener of `changes: unknown`
  // and `area: string` returning `void` in TypeScript and a bare `(changes, area) =>` in JavaScript, its body
  // reporting `JSON.stringify(changes)` and `area`; and the pair the corpus holds, with its typed-layer label, is the
  // pair compiled.
  // Justification: the listener's types are what TypeScript checks against the browser's declaration of the event, so
  // the changes must stay `unknown` until the program narrows them; the oracle reads the written pair against the
  // model's digest.
  let module = storage_changes()?;
  let artifact = typewright::domain::compile_native::compile_native(module.module());
  std::assert_eq!(
    artifact.ts(),
    "declare var report: (a: string, b: string) => void;\n(function () {\n  chrome.storage.onChanged.addListener((changes: unknown, area: string): void => {\n    report('changes', JSON.stringify(changes));\n    report('area', area);\n  });\n})();\n"
  );
  std::assert_eq!(
    artifact.js(),
    "(function () {\n  chrome.storage.onChanged.addListener((changes, area) => {\n    report('changes', JSON.stringify(changes));\n    report('area', area);\n  });\n})();\n"
  );
  let (typescript, javascript) =
    crate::corpus_typed::emit_typed("typed_storage_changes", module.module())?;
  std::assert_eq!(std::fs::read_to_string(&typescript)?, artifact.ts());
  std::assert_eq!(std::fs::read_to_string(&javascript)?, artifact.js());
  std::result::Result::Ok(())
}
