//! `throw new Error(message)` in one typed program (0.2.0 Phase D step (b), on the owner's rulings "Typed throw of an
//! Error (Recommended)" and "Hand-typed, lib-checked (Recommended)").
//!
//! A value arrow throws in an `if_` when its text is empty and gives the text otherwise; the root builds an `Error`,
//! reads its `message`, and throws a new one in an `if_` when that message is empty:
//!
//! ```text
//! (function () {
//!   const check = (text: string): string => {
//!     if (text === '') {
//!       throw new Error('empty');
//!     }
//!     return text;
//!   };
//!   const failure = new Error('late');
//!   const said = failure.message;
//!   if (said === '') {
//!     throw new Error(said);
//!   }
//! })();
//! ```
//!
//! The program is byte-pinned in both projections and in its audit projection, and written to the corpus with its
//! typed-layer label, so the oracle and the strict check (`--lib es2022,dom`, whose `Error` the marker is checked
//! against) compile it.
//!
//! Revision History
//! - 2026-12-24T22:16:42Z @AI(typewright-v1 0.2.0 Phase D step (b), lane take-in, on the owner's rulings "Typed throw of an Error (Recommended)" and "Hand-typed, lib-checked (Recommended)"): NEW.

/// The program's TypeScript.
const TYPESCRIPT: &str = "(function () {\n  const check = (text: string): string => {\n    if (text === '') {\n      throw new Error('empty');\n    }\n    return text;\n  };\n  const failure = new Error('late');\n  const said = failure.message;\n  if (said === '') {\n    throw new Error(said);\n  }\n})();\n";

/// The program's JavaScript: the TypeScript without the arrow's two annotations.
const JAVASCRIPT: &str = "(function () {\n  const check = (text) => {\n    if (text === '') {\n      throw new Error('empty');\n    }\n    return text;\n  };\n  const failure = new Error('late');\n  const said = failure.message;\n  if (said === '') {\n    throw new Error(said);\n  }\n})();\n";

/// The audit projection: each `const` with the type the typed layer derived for it.
const AUDITED: &str = "(function () {\n  const check: (a: string) => string = (text: string): string => {\n    if (text === '') {\n      throw new Error('empty');\n    }\n    return text;\n  };\n  const failure: Error = new Error('late');\n  const said: string = failure.message;\n  if (said === '') {\n    throw new Error(said);\n  }\n})();\n";

/// The program: an arrow that throws on empty text, and an `Error` whose message is read and thrown again when empty.
fn thrower() -> std::result::Result<
  typewright::rust::program::Program,
  typewright::error::build_error::BuildError,
> {
  typewright::rust::script::Script::iife(
    typewright::rust::script_kind::ScriptKind::Classic,
    typewright::rust::print_style::PrintStyle::SingleQuote,
    |b| {
      let check = b
        .arrow1::<typewright::rust::ts_string::TsString, typewright::rust::ts_string::TsString, _>(
          "text",
          |inner, text| {
            let empty = inner.string("");
            inner.if_(&text.strict_eq(&empty), |then| {
              let reason = then.string("empty");
              then.throw_error(&reason)
            })?;
            std::result::Result::Ok((**text).clone())
          },
        )?;
      b.constant("check", &check)?;
      let late = b.string("late");
      let failure = b.new_error(&late)?;
      let failure = b.constant("failure", &failure)?;
      let message = failure.message()?;
      let said = b.constant("said", &message)?;
      let empty = b.string("");
      b.if_(&said.strict_eq(&empty), |then| then.throw_error(&said))
    },
  )
}

#[test]
fn a_typed_throw_prints_throw_new_error_and_is_emitted_for_the_oracle()
-> std::result::Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: the program prints `throw new Error('empty');` in the arrow's `if`, `new Error('late')`, `failure.message`
  // and `throw new Error(said);` byte for byte in both projections; its audit projection types `check` as
  // `(a: string) => string`, `failure` as `Error` and `said` as `string`; and the pair the corpus holds, with its
  // typed-layer label, is the pair compiled.
  // Justification: a throw is only ever `throw new Error(message)` with a string message, so what a `catch` gets is an
  // `Error`; the oracle and the pinned TypeScript compiler check the written pair independently, against the ES2022
  // `Error` the marker is proved against.
  let program = thrower()?;
  std::assert_eq!(program.ts(), TYPESCRIPT);
  std::assert_eq!(program.js(), JAVASCRIPT);
  let artifact = typewright::domain::compile_native::compile_native(program.module());
  std::assert_eq!(artifact.audit_ts(), AUDITED);
  let (typescript, javascript) = crate::corpus_typed::emit_typed("typed_throw", program.module())?;
  std::assert_eq!(std::fs::read_to_string(&typescript)?, program.ts());
  std::assert_eq!(std::fs::read_to_string(&javascript)?, program.js());
  std::assert_eq!(
    std::fs::read_to_string(typescript.with_extension("audit.ts"))?,
    artifact.audit_ts()
  );
  std::assert_eq!(
    std::fs::read_to_string(typescript.with_extension("layer"))?,
    "typed\n"
  );
  std::result::Result::Ok(())
}
