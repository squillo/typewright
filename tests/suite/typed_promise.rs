//! The corpus program `typed_promise`: a promise whose executor rejects with an `Error` when one number is greater than
//! another and resolves with a string otherwise, and a comparison of the two the other way.
//!
//! Revision History
//! - 2026-12-28T17:01:07Z @AI(typewright-v1 0.2.0 overlay promise and compare, on the owner's rulings "resolve + Error reject (Recommended)" and "Two, as named (Recommended)"): NEW.

/// The TypeScript projection of the program.
const PRINTED_TS: &str = "(function () {\n  const count = 2;\n  const limit = 3;\n  const ready = new Promise((resolve: (a: string) => void, reject: (a: Error) => void): void => {\n    if (count > limit) {\n      reject(new Error('over'));\n    } else {\n      resolve('ready');\n    }\n  });\n  const early = (count < limit);\n})();\n";

/// The JavaScript projection: the TypeScript with its annotations erased.
const PRINTED_JS: &str = "(function () {\n  const count = 2;\n  const limit = 3;\n  const ready = new Promise((resolve, reject) => {\n    if (count > limit) {\n      reject(new Error('over'));\n    } else {\n      resolve('ready');\n    }\n  });\n  const early = (count < limit);\n})();\n";

/// The audit projection: the TypeScript with each `const` annotated.
const PRINTED_AUDIT: &str = "(function () {\n  const count: number = 2;\n  const limit: number = 3;\n  const ready: Promise< string> = new Promise((resolve: (a: string) => void, reject: (a: Error) => void): void => {\n    if (count > limit) {\n      reject(new Error('over'));\n    } else {\n      resolve('ready');\n    }\n  });\n  const early: boolean = (count < limit);\n})();\n";

#[test]
fn a_promise_rejects_with_an_error_when_a_count_is_over_its_limit_and_resolves_otherwise()
-> std::result::Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: a script declares a count and a limit, constructs a promise whose executor rejects with `new Error('over')`
  // when the count is greater than the limit and resolves with `'ready'` otherwise, and declares whether the count is
  // less than the limit; the three projections are pinned byte for byte, and the corpus pair is the pair compiled.
  // Justification: the overlay settles a promise from a number it compares this way; the pinned TypeScript compiler
  // checks under --strict that the annotated executor infers `Promise<string>`, that `reject` is given an `Error`,
  // and that both comparisons are booleans.
  let module = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let count = b.constant("count", &b.number(2.0))?;
      let limit = b.constant("limit", &b.number(3.0))?;
      let settles = b.void_arrow2::<typewright::rust::fn1::Fn1<
        typewright::rust::ts_string::TsString,
        typewright::rust::ts_void::TsVoid,
      >, typewright::rust::fn1::Fn1<
        typewright::rust::es::error::Error,
        typewright::rust::ts_void::TsVoid,
      >, _>(["resolve", "reject"], |b, resolve, reject| {
        b.if_else(
          &count.greater_than_number(&limit),
          |b| {
            let over = b.new_error(&b.string("over"))?;
            b.run(&reject.call1(&over))
          },
          |b| b.run(&resolve.call1(&b.string("ready"))),
        )
      })?;
      let ready = b.new_promise(&settles)?;
      b.constant("ready", &ready)?;
      b.constant("early", &count.less_than_number(&limit))?;
      std::result::Result::Ok(())
    },
  )?;
  let artifact = typewright::domain::compile_native::compile_native(module.module());
  std::assert_eq!(artifact.ts(), PRINTED_TS);
  std::assert_eq!(artifact.js(), PRINTED_JS);
  std::assert_eq!(artifact.audit_ts(), PRINTED_AUDIT);
  let (typescript, javascript) = crate::corpus_typed::emit_typed("typed_promise", module.module())?;
  std::assert_eq!(std::fs::read_to_string(&typescript)?, artifact.ts());
  std::assert_eq!(std::fs::read_to_string(&javascript)?, artifact.js());
  std::result::Result::Ok(())
}
