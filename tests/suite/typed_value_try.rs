//! The value try in one typed program (0.2.0, on the owner's rulings "Try as a body's tail (Recommended)", "Sibling
//! builders (Recommended)" and "TryGiven (Recommended)").
//!
//! Four arrows, one from each `*_given` builder, each a body whose tail is `try { …; return a; } catch { return b; }`:
//! `check` throws on empty text in its attempt and gives `'none'` from its catch; `pick` gives `check(first)`, or
//! `second` when that throws; `settle` gives what its promise fulfils with, or `'rejected'`; and `ready` gives
//! `check('ready')`, or `'failed'`. Every path of each body returns, so no arrow has a value after its try.
//!
//! Revision History
//! - 2026-12-29T00:15:39Z @AI(typewright-v1 0.2.0 value try, on the owner's rulings "Try as a body's tail (Recommended)", "Sibling builders (Recommended)" and "TryGiven (Recommended)"): NEW.

/// The program's TypeScript.
const TYPESCRIPT: &str = "(function () {\n  const check = (text: string): string => {\n    try {\n      if (text === '') {\n        throw new Error('empty');\n      }\n      return text;\n    } catch {\n      return 'none';\n    }\n  };\n  const pick = (first: string, second: string): string => {\n    try {\n      return check(first);\n    } catch {\n      return second;\n    }\n  };\n  const settle = async (pending: Promise< string>): Promise< string> => {\n    try {\n      const value = await pending;\n      return value;\n    } catch {\n      return 'rejected';\n    }\n  };\n  const ready = async (): Promise< string> => {\n    try {\n      return check('ready');\n    } catch {\n      return 'failed';\n    }\n  };\n})();\n";

/// The program's JavaScript: the TypeScript without the arrows' annotations.
const JAVASCRIPT: &str = "(function () {\n  const check = (text) => {\n    try {\n      if (text === '') {\n        throw new Error('empty');\n      }\n      return text;\n    } catch {\n      return 'none';\n    }\n  };\n  const pick = (first, second) => {\n    try {\n      return check(first);\n    } catch {\n      return second;\n    }\n  };\n  const settle = async (pending) => {\n    try {\n      const value = await pending;\n      return value;\n    } catch {\n      return 'rejected';\n    }\n  };\n  const ready = async () => {\n    try {\n      return check('ready');\n    } catch {\n      return 'failed';\n    }\n  };\n})();\n";

/// The audit projection: each `const` with the type the typed layer derived for it.
const AUDITED: &str = "(function () {\n  const check: (a: string) => string = (text: string): string => {\n    try {\n      if (text === '') {\n        throw new Error('empty');\n      }\n      return text;\n    } catch {\n      return 'none';\n    }\n  };\n  const pick: (a: string, b: string) => string = (first: string, second: string): string => {\n    try {\n      return check(first);\n    } catch {\n      return second;\n    }\n  };\n  const settle: (a: Promise< string>) => Promise< string> = async (pending: Promise< string>): Promise< string> => {\n    try {\n      const value: string = await pending;\n      return value;\n    } catch {\n      return 'rejected';\n    }\n  };\n  const ready: () => Promise< string> = async (): Promise< string> => {\n    try {\n      return check('ready');\n    } catch {\n      return 'failed';\n    }\n  };\n})();\n";

/// The program: the four arrows, each declared at the root.
fn tried() -> std::result::Result<
  typewright::rust::program::Program,
  typewright::error::build_error::BuildError,
> {
  typewright::rust::script::Script::iife(
    typewright::rust::script_kind::ScriptKind::Classic,
    typewright::rust::print_style::PrintStyle::SingleQuote,
    |b| {
      let check = b.arrow1_given::<
        typewright::rust::ts_string::TsString,
        typewright::rust::ts_string::TsString,
        _,
      >("text", |body, text| {
        body.try_give(
          |attempt| {
            let empty = attempt.string("");
            attempt.if_(&text.strict_eq(&empty), |then| {
              let reason = then.string("empty");
              then.throw_error(&reason)
            })?;
            std::result::Result::Ok((**text).clone())
          },
          |recover| std::result::Result::Ok(recover.string("none")),
        )
      })?;
      let check = b.constant("check", &check)?;
      let pick = b.arrow2_given::<
        typewright::rust::ts_string::TsString,
        typewright::rust::ts_string::TsString,
        typewright::rust::ts_string::TsString,
        _,
      >(["first", "second"], |body, first, second| {
        body.try_give(
          |_| std::result::Result::Ok(check.call1(first)),
          |_| std::result::Result::Ok((**second).clone()),
        )
      })?;
      b.constant("pick", &pick)?;
      let settle = b.async_arrow1_given::<
        typewright::rust::promise::Promise<typewright::rust::ts_string::TsString>,
        typewright::rust::ts_string::TsString,
        _,
      >("pending", |body, pending| {
        body.try_give(
          |attempt| {
            let value = attempt.await_const("value", pending)?;
            std::result::Result::Ok((*value).clone())
          },
          |recover| std::result::Result::Ok(recover.body().string("rejected")),
        )
      })?;
      b.constant("settle", &settle)?;
      let ready = b.async_arrow_given::<typewright::rust::ts_string::TsString, _>(|body| {
        body.try_give(
          |attempt| {
            let word = attempt.body().string("ready");
            std::result::Result::Ok(check.call1(&word))
          },
          |recover| std::result::Result::Ok(recover.body().string("failed")),
        )
      })?;
      b.constant("ready", &ready).map(|_| ())
    },
  )
}

#[test]
fn a_value_try_from_each_given_builder_is_its_arrows_tail_and_is_emitted_for_the_oracle()
-> std::result::Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: the program prints each arrow's block body as one `try { …; return a; } catch { return b; }` with no catch
  // binding and nothing after it, byte for byte in both projections; its audit projection types `check` as
  // `(a: string) => string`, `pick` as a function of two strings, and `settle` and `ready` as functions giving a
  // `Promise< string>`, with `value` a `string`; and the pair the corpus holds, with its typed-layer label, is the pair compiled.
  // Justification: every path of each body returns its type, so TypeScript's strict check needs no final value; the
  // oracle and the pinned TypeScript compiler check the written pair independently.
  let program = tried()?;
  std::assert_eq!(program.ts(), TYPESCRIPT);
  std::assert_eq!(program.js(), JAVASCRIPT);
  let artifact = typewright::domain::compile_native::compile_native(program.module());
  std::assert_eq!(artifact.audit_ts(), AUDITED);
  let (typescript, javascript) =
    crate::corpus_typed::emit_typed("typed_value_try", program.module())?;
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
