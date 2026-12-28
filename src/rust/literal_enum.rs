//! `LiteralEnum`: a DOM string-literal type whose values are the variants of its Rust enum.
//!
//! lib.dom.d.ts declares 239 types as unions of string literals (`type AudioSampleFormat = "f32" | "f32-planar" |
//! ...`). Each is generated as one Rust enum that is both its marker and its closed set of values (the owner's ruling
//! "Enum is the marker"): `AudioSampleFormat::F32` is a value, and `Block::literal` makes it an
//! `Ex<'s, AudioSampleFormat>` printed `'f32'`. The marker extends `TsString`, so a literal passes where a string is
//! wanted, and nothing makes a plain string pass where the literal type is wanted. A literal type `widens`, so a
//! `const` holding an array or object literal of one is annotated (the owner's ruling "Annotate the const"). `Ty` is sealed, so only the
//! generated enums are literal types. It is compiled with `dom-core`, which every `dom-*` area turns on, because only
//! the generated enums implement it.
//!
//! Revision History
//! - 2026-11-23T14:07:39Z @AI(typewright-v1 TW-7 (c) literal enums, on the owner's rulings "Enum is the marker" and "N prefix, Empty"): NEW.
//! - 2026-11-23T17:50:47Z @AI(typewright-v1 TW-7 (c) literal enums, on the owner's ruling "Annotate the const"): the stand-in widens, as every generated literal type does, and a test that a `const` holding an array of literals is annotated while one holding a literal or a read is not.
//! - 2026-11-28T20:38:53Z @AI(typewright-v1 iteration landing I4, on the owner's ruling "Replace with a match"): literal matches can visit every variant.
//! - 2026-12-03T20:33:56Z @AI(typewright-v1 G8, on the owner's ruling "Refuse an all-null array (Recommended)"): Check the numeric guard and array construction contract.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-22T16:46:54Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Make it total (Recommended)"): the test probe gives `spelling`, the one required `Ty` item.
//! - 2026-12-24T17:58:30Z @AI(typewright-v1 0.2.0 Phase D door, on the owner's ruling "Opaque output (Recommended)"): a `Script` constructor returns a `Program`, so this file reads one (a test that still needs the body model reads it through the transitional `module()`).

/// A string-literal type whose values are `Self`'s variants.
pub trait LiteralEnum: crate::rust::non_null::NonNull + Copy {
  /// The text of the literal `self`, as lib.dom.d.ts spells it.
  fn text(self) -> &'static str;

  /// Every variant exactly once, in declaration order.
  const ALL: &'static [Self];
}

#[cfg(test)]
mod tests {
  /// A literal type of two literals, standing in for a generated one.
  #[derive(Clone, Copy)]
  enum Probe {
    First,
    SecondOne,
  }

  impl crate::rust::seal::Seal for Probe {}

  impl crate::rust::ty::Ty for Probe {
    fn spelling()
    -> std::result::Result<crate::rust::spelling::Spelling, crate::error::build_error::BuildError>
    {
      std::result::Result::Ok(crate::rust::spelling::Spelling::plain(
        crate::domain::ts_module::types::TsType::String,
      ))
    }

    fn widens() -> bool {
      true
    }
  }

  impl crate::rust::non_null::NonNull for Probe {}

  impl super::LiteralEnum for Probe {
    fn text(self) -> &'static str {
      match self {
        Probe::First => "first",
        Probe::SecondOne => "second-one",
      }
    }

    const ALL: &'static [Self] = &[Self::First, Self::SecondOne];
  }

  #[test]
  fn a_literal_prints_as_its_text_and_reads_nothing()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: `literal(Probe::SecondOne)` is an expression that reads no declaration and prints as the string
    // `'second-one'`, its text; `Probe::First` prints `'first'`.
    // Justification: a literal type's value is its text, so the printed program must carry exactly that text; and a
    // literal reads nothing, so it may be used in any scope.
    let module = crate::rust::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
      |b| {
        let second = b.literal(Probe::SecondOne);
        std::assert!(second.refs().is_empty(), "{second:?}");
        b.constant("second", &second)?;
        b.constant("first", &b.literal(Probe::First))?;
        std::result::Result::Ok(())
      },
    )?;
    std::assert_eq!(
      crate::domain::compile_native::compile_native(module.module()).js(),
      "(function () {\n  const second = 'second-one';\n  const first = 'first';\n})();\n"
    );
    std::result::Result::Ok(())
  }

  #[test]
  fn a_const_of_an_array_of_literals_is_annotated_and_one_of_a_literal_or_a_read_is_not()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: `both` holds the array literal `['first', 'second-one']` and is annotated with its type (the stand-in
    // spells `string`, so `string[]`); `again` holds a read of `both` and `one` holds a single literal, and neither is
    // annotated.
    // Justification: TypeScript infers `string[]` for an unannotated array of literals, which a parameter of the
    // literal type's array refuses, so the `const` must say its type (the owner's ruling "Annotate the const"); a read
    // keeps the type it was declared with and a `const` keeps a single literal's type, so nothing else changes.
    let module = crate::rust::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
      |b| {
        let array = b.array(&b.literal(Probe::First), &[&b.literal(Probe::SecondOne)])?;
        let both = b.constant("both", &array)?;
        b.constant("again", &*both)?;
        b.constant("one", &b.literal(Probe::First))?;
        std::result::Result::Ok(())
      },
    )?;
    std::assert_eq!(
      crate::domain::compile_native::compile_native(module.module()).ts(),
      "(function () {\n  const both: string[] = ['first', 'second-one'];\n  const again = both;\n  const one = 'first';\n})();\n"
    );
    std::result::Result::Ok(())
  }

  #[test]
  fn the_table_visits_every_literal_in_declaration_order() {
    // Test: the two values of Probe give the exact texts in their declared order.
    // Justification: match_literal takes its labels and its iteration order from this trait.
    let texts: std::vec::Vec<_> = <Probe as super::LiteralEnum>::ALL
      .iter()
      .copied()
      .map(super::LiteralEnum::text)
      .collect();
    std::assert_eq!(texts, ["first", "second-one"]);
  }
}
