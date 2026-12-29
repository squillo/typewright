//! A function's own `arguments` in one typed program (0.2.0, on the owner's rulings "Typed, function bodies only
//! (Recommended)" and "Void, 0-5 params (Recommended)").
//!
//! The shape of an analytics tag's start-up, which acts only on queue entries that are an `arguments` object:
//! `gtag`, a forward function of two strings built by `Gap::void_function2`, pushes its own `arguments` onto the
//! host's `dataLayer`, a foreign global array of `IArguments`; then `gtag('config', 'G-TEST')` runs. The function
//! prints as a `function` declaration, where `arguments` is its own.
//!
//! Revision History
//! - 2026-12-29T04:19:53Z @AI(typewright-v1 0.2.0 own arguments, on the owner's rulings "Typed, function bodies only (Recommended)" and "Void, 0-5 params (Recommended)"): created.

/// The program's TypeScript.
const TYPESCRIPT: &str = "declare var dataLayer: IArguments[];\n(function () {\n  function gtag(command: string, target: string): void {\n    dataLayer.push(arguments);\n  }\n  gtag('config', 'G-TEST');\n})();\n";

/// The program's JavaScript: the TypeScript without its annotations.
const JAVASCRIPT: &str = "(function () {\n  function gtag(command, target) {\n    dataLayer.push(arguments);\n  }\n  gtag('config', 'G-TEST');\n})();\n";

/// The audit projection: the TypeScript, since the program declares no `const` whose type it would write.
const AUDITED: &str = "declare var dataLayer: IArguments[];\n(function () {\n  function gtag(command: string, target: string): void {\n    dataLayer.push(arguments);\n  }\n  gtag('config', 'G-TEST');\n})();\n";

/// The program: `gtag`, then one call of it.
fn tagged() -> std::result::Result<
  typewright::rust::program::Program,
  typewright::error::build_error::BuildError,
> {
  let layer = typewright::rust::foreign_global::ForeignGlobal::<
    typewright::rust::ts_array::TsArray<typewright::rust::es::i_arguments::IArguments>,
    typewright::rust::in_page::InPage,
  >::value("dataLayer")?;
  typewright::rust::script::Script::iife(
    typewright::rust::script_kind::ScriptKind::Classic,
    typewright::rust::print_style::PrintStyle::SingleQuote,
    |b| {
      let gtag = b.forward::<typewright::rust::fn2::Fn2<
        typewright::rust::ts_string::TsString,
        typewright::rust::ts_string::TsString,
        typewright::rust::ts_void::TsVoid,
      >, _>("gtag", |gap, _| {
        gap.void_function2(["command", "target"], |body, _, _, arguments| {
          let queue = body.foreign_read(&layer)?;
          body.run(&queue.push(arguments)?)
        })
      })?;
      b.run(&gtag.call2(&b.string("config"), &b.string("G-TEST")))
    },
  )
}

#[test]
fn a_function_body_pushes_its_own_arguments_onto_the_hosts_queue_and_is_emitted_for_the_oracle()
-> std::result::Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: the program prints `gtag` as a `function` declaration of two strings whose body pushes `arguments` onto
  // `dataLayer`, then one call, byte for byte in both projections and in the audit projection; and the pair the
  // corpus holds, with its typed-layer label, is the pair compiled.
  // Justification: in a `function`'s body `arguments` is the function's own `IArguments`, which TypeScript's
  // strict check admits as an element of `IArguments[]`; the oracle and the pinned TypeScript compiler check the
  // written pair independently.
  let program = tagged()?;
  std::assert_eq!(program.ts(), TYPESCRIPT);
  std::assert_eq!(program.js(), JAVASCRIPT);
  let artifact = typewright::domain::compile_native::compile_native(program.module());
  std::assert_eq!(artifact.audit_ts(), AUDITED);
  let (typescript, javascript) =
    crate::corpus_typed::emit_typed("typed_own_arguments", program.module())?;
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
