//! Reading through a value that may be missing with `?.`: `chain` on a `Nullable` and on an `OrUndefined` (the owner's
//! ruling "Add it as x.chain(b, |v| ..) (Recommended)").
//!
//! The program is the shape of the downstream reads that lost their untyped `?.` at 0.2.0: a field of a record that may
//! be `null`, a method of a string that may be `undefined` with a member read on its result, an element of an array
//! that may be `null` at a run-time index, and a function that may be `undefined` called with its argument; then a
//! chain's value given a fallback, since it may be `undefined` itself:
//!
//! ```text
//! (function () {
//!   const label = (visit: { url: string; count: number } | null): string | undefined => visit?.url;
//!   const size = (text: string | undefined): number | undefined => text?.trim().length;
//!   const pick = (items: string[] | null, at: number): string | undefined => items?.[at];
//!   const apply = (step: ((a: number) => number) | undefined, one: number): number | undefined => step?.(one);
//!   const shown = label(null) ?? 'none';
//! })();
//! ```
//!
//! Each arrow's return type is derived from its chain, so it is pinned with the program: a chain is always `T |
//! undefined`, an element read's own `undefined` and the chain's are one, and `pick`'s and `apply`'s are inferred from
//! the chain, not written. The program is byte-pinned in both projections and in its audit projection, and written to
//! the corpus with its typed-layer label.
//!
//! Revision History
//! - 2026-12-31T15:52:14Z @AI(typewright-v1 0.2.0 Phase D step (b), the typed optional chain, on the owner's ruling "Add it as x.chain(b, |v| ..) (Recommended)"): NEW.

/// The program's TypeScript.
const TYPESCRIPT: &str = "(function () {\n  const label = (visit: { url: string; count: number } | null): string | undefined => visit?.url;\n  const size = (text: string | undefined): number | undefined => text?.trim().length;\n  const pick = (items: string[] | null, at: number): string | undefined => items?.[at];\n  const apply = (step: ((a: number) => number) | undefined, one: number): number | undefined => step?.(one);\n  const shown = label(null) ?? 'none';\n})();\n";

/// The program's JavaScript: the TypeScript without its annotations.
const JAVASCRIPT: &str = "(function () {\n  const label = (visit) => visit?.url;\n  const size = (text) => text?.trim().length;\n  const pick = (items, at) => items?.[at];\n  const apply = (step, one) => step?.(one);\n  const shown = label(null) ?? 'none';\n})();\n";

/// The audit projection: every binding annotated with the type the typed layer gave it.
const AUDITED: &str = "(function () {\n  const label: (a: { url: string; count: number } | null) => string | undefined = (visit: { url: string; count: number } | null): string | undefined => visit?.url;\n  const size: (a: string | undefined) => number | undefined = (text: string | undefined): number | undefined => text?.trim().length;\n  const pick: (a: string[] | null, b: number) => string | undefined = (items: string[] | null, at: number): string | undefined => items?.[at];\n  const apply: (a: ((a: number) => number) | undefined, b: number) => number | undefined = (step: ((a: number) => number) | undefined, one: number): number | undefined => step?.(one);\n  const shown: string = label(null) ?? 'none';\n})();\n";

typewright::state_record! {
  /// A page visit: where it went and how often.
  pub struct Visit {
    pub url: typewright::rust::ts_string::TsString,
    pub count: typewright::rust::ts_number::TsNumber,
  }
}

/// The program: four chains, one of each link, and a fallback for a chain's value.
fn optional_chain() -> std::result::Result<
  typewright::rust::program::Program,
  typewright::error::build_error::BuildError,
> {
  type Text = typewright::rust::ts_string::TsString;
  type Number = typewright::rust::ts_number::TsNumber;
  type Nullable<P> = typewright::rust::nullable::Nullable<P>;
  type OrUndefined<P> = typewright::rust::or_undefined::OrUndefined<P>;
  typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let label = b
        .arrow1::<Nullable<typewright::rust::state::State<Visit>>, _, _>("visit", |b, visit| {
          visit.chain(b, |v| std::result::Result::Ok(v.places()?.url.get()))
        })?;
      let label = b.constant("label", &label)?;
      let size = b.arrow1::<OrUndefined<Text>, _, _>("text", |b, text| {
        text.chain(b, |v| v.trim().length())
      })?;
      b.constant("size", &size)?;
      let pick = b.arrow2::<Nullable<typewright::rust::ts_array::TsArray<Text>>, Number, _, _>(
        ["items", "at"],
        |b, items, at| items.chain(b, |v| std::result::Result::Ok(v.index(at))),
      )?;
      b.constant("pick", &pick)?;
      let apply = b
        .arrow2::<OrUndefined<typewright::rust::fn1::Fn1<Number, Number>>, Number, _, _>(
          ["step", "one"],
          |b, step, one| step.chain(b, |v| std::result::Result::Ok(v.call1(one))),
        )?;
      b.constant("apply", &apply)?;
      let none = b.string("none");
      let shown = label.call1(&b.null()).unwrap_or(&none);
      b.constant("shown", &shown)?;
      std::result::Result::Ok(())
    },
  )
}

#[test]
fn each_chain_prints_its_root_link_optional_and_is_emitted_for_the_oracle()
-> std::result::Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: the program prints `visit?.url`, `text?.trim().length`, `items?.[at]` and `step?.(one)`, each `?.` on the
  // link on the parameter only, and each arrow typed `T | undefined` by its chain; `label`'s value is given a fallback
  // with `??`; both projections and the audit projection are byte-pinned, and the pair the corpus holds, with its
  // typed-layer label, is the pair compiled.
  // Justification: these are the four links a chain is made of; a `?.` on another link, or a chain typed as its
  // link's plain type, would print a program that reads a missing value; the oracle and the pinned TypeScript compiler
  // check the written pair independently.
  let module = optional_chain()?;
  let artifact = typewright::domain::compile_native::compile_native(module.module());
  std::assert_eq!(artifact.ts(), TYPESCRIPT);
  std::assert_eq!(artifact.js(), JAVASCRIPT);
  std::assert_eq!(artifact.audit_ts(), AUDITED);
  let (typescript, javascript) =
    crate::corpus_typed::emit_typed("typed_optional_chain", module.module())?;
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
