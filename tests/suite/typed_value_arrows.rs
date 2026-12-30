//! Value arrows of no parameters and of three to five: `Block::arrow` and `arrow3` to `arrow5`, each declared and called
//! (Phase D step (b), on the owner's ruling "0 and 3-5 (Recommended)").
//!
//! Downstream writes a function that returns a value with no parameters, or with three to five, as often as with one
//! or two. The program declares one of each width, an expression body for three of them and a block that returns its
//! value for the fourth, and declares a constant of each call:
//!
//! ```text
//! (function () {
//!   const greeting = (): string => 'hello';
//!   const joined = (first: string, middle: string, last: string): string => first + middle + last;
//!   const pick = (on: boolean, yes: string, no: string, suffix: string): string => (on ? yes : no) + suffix;
//!   const total = (a: number, b: number, c: number, d: number, e: number): number => {
//!     const head = a + b;
//!     return head + c + d + e;
//!   };
//!   const text = joined(greeting(), ' ', 'world');
//!   const chosen = pick(true, text, '', '!');
//!   const sum = total(1, 2, 3, 4, 5);
//! })();
//! ```
//!
//! The program is byte-pinned in both projections and in its audit projection, and written to the corpus with its
//! typed-layer label.
//!
//! Revision History
//! - 2026-12-30T02:15:50Z @AI(typewright-v1 0.2.0 Phase D step (b), on the owner's ruling "0 and 3-5 (Recommended)"): NEW.

/// The program's TypeScript.
const TYPESCRIPT: &str = "(function () {\n  const greeting = (): string => 'hello';\n  const joined = (first: string, middle: string, last: string): string => first + middle + last;\n  const pick = (on: boolean, yes: string, no: string, suffix: string): string => (on ? yes : no) + suffix;\n  const total = (a: number, b: number, c: number, d: number, e: number): number => {\n    const head = a + b;\n    return head + c + d + e;\n  };\n  const text = joined(greeting(), ' ', 'world');\n  const chosen = pick(true, text, '', '!');\n  const sum = total(1, 2, 3, 4, 5);\n})();\n";

/// The program's JavaScript: the TypeScript without its annotations.
const JAVASCRIPT: &str = "(function () {\n  const greeting = () => 'hello';\n  const joined = (first, middle, last) => first + middle + last;\n  const pick = (on, yes, no, suffix) => (on ? yes : no) + suffix;\n  const total = (a, b, c, d, e) => {\n    const head = a + b;\n    return head + c + d + e;\n  };\n  const text = joined(greeting(), ' ', 'world');\n  const chosen = pick(true, text, '', '!');\n  const sum = total(1, 2, 3, 4, 5);\n})();\n";

/// The audit projection: every binding annotated with the type the typed layer gave it.
const AUDITED: &str = "(function () {\n  const greeting: () => string = (): string => 'hello';\n  const joined: (a: string, b: string, c: string) => string = (first: string, middle: string, last: string): string => first + middle + last;\n  const pick: (a: boolean, b: string, c: string, d: string) => string = (on: boolean, yes: string, no: string, suffix: string): string => (on ? yes : no) + suffix;\n  const total: (a: number, b: number, c: number, d: number, e: number) => number = (a: number, b: number, c: number, d: number, e: number): number => {\n    const head: number = a + b;\n    return head + c + d + e;\n  };\n  const text: string = joined(greeting(), ' ', 'world');\n  const chosen: string = pick(true, text, '', '!');\n  const sum: number = total(1, 2, 3, 4, 5);\n})();\n";

/// The program: four value arrows, one of each new width, and a call of each.
fn value_arrows() -> std::result::Result<
  typewright::rust::program::Program,
  typewright::error::build_error::BuildError,
> {
  type Text = typewright::rust::ts_string::TsString;
  type Number = typewright::rust::ts_number::TsNumber;
  type Flag = typewright::rust::ts_boolean::TsBoolean;
  typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let greeting = b.arrow::<Text, _>(|h| std::result::Result::Ok(h.string("hello")))?;
      let greeting = b.constant("greeting", &greeting)?;
      let joined = b.arrow3::<Text, Text, Text, Text, _>(
        ["first", "middle", "last"],
        |_, first, middle, last| std::result::Result::Ok(first.concat(middle).concat(last)),
      )?;
      let joined = b.constant("joined", &joined)?;
      let pick = b.arrow4::<Flag, Text, Text, Text, Text, _>(
        ["on", "yes", "no", "suffix"],
        |_, on, yes, no, suffix| std::result::Result::Ok(on.choose(yes, no).concat(suffix)),
      )?;
      let pick = b.constant("pick", &pick)?;
      let total = b.arrow5::<Number, Number, Number, Number, Number, Number, _>(
        ["a", "b", "c", "d", "e"],
        |h, a, b, c, d, e| {
          let head = h.constant("head", &a.plus_number(b))?;
          std::result::Result::Ok(head.plus_number(c).plus_number(d).plus_number(e))
        },
      )?;
      let total = b.constant("total", &total)?;
      let text = b.constant(
        "text",
        &joined.call3(&greeting.call0(), &b.string(" "), &b.string("world")),
      )?;
      b.constant(
        "chosen",
        &pick.call4(&b.boolean(true), &text, &b.string(""), &b.string("!")),
      )?;
      b.constant(
        "sum",
        &total.call5(
          &b.number(1.0),
          &b.number(2.0),
          &b.number(3.0),
          &b.number(4.0),
          &b.number(5.0),
        ),
      )?;
      std::result::Result::Ok(())
    },
  )
}

#[test]
fn each_value_arrow_prints_its_parameters_and_value_and_is_emitted_for_the_oracle()
-> std::result::Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: the program prints each arrow's parameters in order, each annotated, and the type of its value, an
  // expression body where the body only gives the value and a block that returns it otherwise, byte for byte in both
  // projections; its audit projection types each call by its arrow's value; and the pair the corpus holds, with its
  // typed-layer label, is the pair compiled.
  // Justification: a value arrow of no parameters or of three to five is a function TypeScript checks by its
  // annotations, so a call of it is typed by its value; the oracle and the pinned TypeScript compiler check the
  // written pair independently.
  let module = value_arrows()?;
  let artifact = typewright::domain::compile_native::compile_native(module.module());
  std::assert_eq!(artifact.ts(), TYPESCRIPT);
  std::assert_eq!(artifact.js(), JAVASCRIPT);
  std::assert_eq!(artifact.audit_ts(), AUDITED);
  let (typescript, javascript) =
    crate::corpus_typed::emit_typed("typed_value_arrows", module.module())?;
  std::assert_eq!(std::fs::read_to_string(&typescript)?, artifact.ts());
  std::assert_eq!(std::fs::read_to_string(&javascript)?, artifact.js());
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
