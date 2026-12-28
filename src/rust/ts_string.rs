//! `TsString`: TypeScript's `string`.
//!
//! `ts_type` is `string` (`TsType::String`). Until the model's type was in HEAD this marker reported "no spelling
//! yet" and a string parameter was refused as `Unannotatable`; the owner's word "Yes, spell all three" (2026-11-19) made
//! the one-line change, with `number` and `boolean`. `concat` joins two strings with `+`; it takes a string only, so
//! `'a' + 1`, which JavaScript would coerce, has no constructor. `includes` asks whether a string holds another; it
//! takes a string only too, so `'a1'.includes(1)`, which JavaScript would coerce, has none either.
//!
//! Revision History
//! - 2026-10-22T14:50:00Z @AI(typewright-v1 TW-3): NEW.
//! - 2026-11-19T01:07:53Z @AI(typewright-v1 TW-11, record read, on the owner's word "Yes, spell all three"): `ts_type` is `Some(TsType::String)`, the model's type being in HEAD; the test pins the spelling (it pinned `None`, as its justification said it would until this wiring).
//! - 2026-11-19T14:55:20Z @AI(typewright-v1, the typed layer's move, on the owner's rulings "Move and re-pin" and "Move now, first"): `src/domain/typed` is `src/rust`, and every `domain::typed` path is `rust` (path only; no behaviour change).
//! - 2026-12-01T01:35:14Z @AI(typewright-v1 tour gap G1, on the owner's ruling "`Ex<TsString>::concat` (Recommended)"): `concat`, `left + right` on two strings, appended LAST; its tests, appended LAST.
//! - 2026-12-01T18:08:01Z @AI(typewright-v1 tour gap G8, on the owner's ruling "Build all three (Recommended)"): `includes`, `self.includes(search)` on two strings, appended LAST; the module doc names it; its tests, appended LAST.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-22T16:46:54Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Make it total (Recommended)"): `spelling` in place of `ts_type`.
//! - 2026-12-23T16:27:40Z @AI(typewright-v1 0.2.0 Phase C C+D, on the owner's ruling "B: Ambient+Reach (Recommended)"): `Ambient`, appended last: its reach is `Everywhere`, since it names no DOM interface that lib.webworker.d.ts lacks, so a foreign global of it can be declared for every place.
//! - 2026-12-24T17:58:30Z @AI(typewright-v1 0.2.0 Phase D door, on the owner's ruling "Opaque output (Recommended)"): a `Script` constructor returns a `Program`, so this file reads one (a test that still needs the body model reads it through the transitional `module()`).

/// TypeScript's `string`.
#[derive(Debug)]
pub enum TsString {}

impl crate::rust::seal::Seal for TsString {}

impl crate::rust::ty::Ty for TsString {
  fn spelling()
  -> std::result::Result<crate::rust::spelling::Spelling, crate::error::build_error::BuildError> {
    std::result::Result::Ok(crate::rust::spelling::Spelling::plain(
      crate::domain::ts_module::types::TsType::String,
    ))
  }
}

impl crate::rust::non_null::NonNull for TsString {}

impl<'s> crate::rust::ex::Ex<'s, TsString> {
  /// `self + other`: the two strings joined, `self` first.
  ///
  /// Both operands are strings, so `+` is concatenation and never addition or a coercion. The value reads every
  /// declaration either operand reads, `self`'s first.
  pub fn concat(
    &self,
    other: &crate::rust::ex::Ex<'s, TsString>,
  ) -> crate::rust::ex::Ex<'s, TsString> {
    crate::rust::ex::Ex::from_parts(
      crate::domain::ts_module::expr::Expr::binary(
        crate::domain::ts_module::binary_op::BinaryOp::Add,
        self.expr().clone(),
        other.expr().clone(),
      ),
      [self.refs(), other.refs()].concat(),
    )
  }

  /// `self.includes(search)`: whether `search` occurs in `self`, as a `boolean`.
  ///
  /// `search` is a string, so JavaScript never converts it: lib.es2015.core.d.ts takes a `string` there, and a number
  /// or a `null` would be turned into its text first. An empty `search` occurs in every string. The receiver prints
  /// grouped where a member access needs it, so a joined receiver is `('; ' + cookie).includes(…)`. The value reads
  /// every declaration either operand reads, `self`'s first.
  pub fn includes(
    &self,
    search: &crate::rust::ex::Ex<'s, TsString>,
  ) -> crate::rust::ex::Ex<'s, crate::rust::ts_boolean::TsBoolean> {
    crate::rust::ex::Ex::from_parts(
      crate::domain::ts_module::expr::Expr::method_call(
        self.expr().clone(),
        crate::domain::ts_module::member_name::MemberName::fixed("includes"),
        std::vec![search.expr().clone()],
      ),
      [self.refs(), search.refs()].concat(),
    )
  }
}

#[diagnostic::do_not_recommend]
impl crate::rust::ambient::Ambient for TsString {
  type Reach = crate::rust::everywhere::Everywhere;
}

#[cfg(test)]
mod tests {
  #[test]
  fn a_string_is_spelled_string() {
    // Test: the marker spells `string`.
    // Justification: every annotation of a string (a parameter, a `let`, a record's values) is derived from here.
    std::assert_eq!(
      <super::TsString as crate::rust::ty::Ty>::ts_type(),
      std::option::Option::Some(crate::domain::ts_module::types::TsType::String)
    );
  }

  #[test]
  fn concat_prints_a_plus_with_the_left_operand_first_and_keeps_a_right_grouping()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: `a.concat(&b)` prints `a + b`, left operand first; a chain built to the left prints with no parentheses and
    // one built to the right keeps them.
    // Justification: the joined text depends on the order, and the printer must keep the tree the builder made; `+`
    // is left-associative, so only a right-nested join needs its parentheses.
    let module = crate::rust::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
      |b| {
        let visitor = b.constant("visitor", &b.string("Ada"))?;
        b.constant("greeting", &b.string("Hello, ").concat(&visitor))?;
        b.constant(
          "left",
          &b.string("a").concat(&b.string("b")).concat(&b.string("c")),
        )?;
        b.constant(
          "right",
          &b.string("a").concat(&b.string("b").concat(&b.string("c"))),
        )?;
        std::result::Result::Ok(())
      },
    )?;
    std::assert_eq!(
      crate::domain::compile_native::compile_native(module.module()).js(),
      "(function () {\n  const visitor = 'Ada';\n  const greeting = 'Hello, ' + visitor;\n  const left = 'a' + 'b' + 'c';\n  const right = 'a' + ('b' + 'c');\n})();\n"
    );
    std::result::Result::Ok(())
  }

  #[test]
  fn a_joined_string_keeps_the_reads_of_both_operands() {
    // Test: a string joined in an `if` body from that body's `inner`, kept and declared after the body closed, is
    // `OutOfScope` naming `inner`, whether `inner` is the left or the right operand.
    // Justification: the value prints both operands, so it carries each one's reads to every statement it reaches; a
    // join that dropped one would let a statement outside the body print a name it cannot see.
    for left in [true, false] {
      let built = crate::rust::script::Script::iife(
        crate::domain::artifact::script_kind::ScriptKind::Classic,
        crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
        |b| {
          let mut kept = std::option::Option::None;
          b.if_(&b.boolean(true), |inner| {
            let read = inner.constant("inner", &inner.string("x"))?;
            let plain = inner.string("y");
            kept = std::option::Option::Some(if left {
              read.concat(&plain)
            } else {
              plain.concat(&read)
            });
            std::result::Result::Ok(())
          })?;
          b.constant("joined", &kept.expect("the body runs once"))?;
          std::result::Result::Ok(())
        },
      );
      std::assert_eq!(
        built.err(),
        std::option::Option::Some(crate::error::build_error::BuildError::OutOfScope {
          ident: std::string::String::from("inner"),
        }),
        "left {left}"
      );
    }
  }

  #[test]
  fn includes_prints_a_call_on_its_receiver_and_groups_a_joined_or_chosen_one()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: `cookie.includes(&wanted)` prints `cookie.includes(wanted)`, the receiver before the dot and the search in
    // the call; a joined receiver prints `('; ' + cookie).includes('; consent=yes')`, a chosen one
    // `(true ? cookie : wanted).includes('=')`, and a literal one bare, `'abc'.includes('b')`.
    // Justification: swapping the receiver and the search asks the other question; a member access binds tighter than
    // `+` and `?:`, so without its parentheses `'; ' + cookie.includes(…)` would join a boolean to a string, and the
    // printed program would ask something the builder never built.
    let module = crate::rust::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
      |b| {
        let cookie = b.constant("cookie", &b.string("theme=dark; consent=yes"))?;
        let wanted = b.constant("wanted", &b.string("consent=yes"))?;
        b.constant("held", &cookie.includes(&wanted))?;
        b.constant(
          "consented",
          &b.string("; ")
            .concat(&cookie)
            .includes(&b.string("; consent=yes")),
        )?;
        let yes = b.boolean(true);
        b.constant(
          "chosen",
          &yes.choose(&*cookie, &*wanted).includes(&b.string("=")),
        )?;
        b.constant("literal", &b.string("abc").includes(&b.string("b")))?;
        std::result::Result::Ok(())
      },
    )?;
    let artifact = crate::domain::compile_native::compile_native(module.module());
    std::assert_eq!(
      artifact.js(),
      "(function () {\n  const cookie = 'theme=dark; consent=yes';\n  const wanted = 'consent=yes';\n  const held = cookie.includes(wanted);\n  const consented = ('; ' + cookie).includes('; consent=yes');\n  const chosen = (true ? cookie : wanted).includes('=');\n  const literal = 'abc'.includes('b');\n})();\n"
    );
    std::assert_eq!(artifact.ts(), artifact.js());
    std::result::Result::Ok(())
  }

  #[test]
  fn a_string_test_keeps_the_reads_of_its_receiver_and_its_search() {
    // Test: a test built in an `if` body from that body's `inner`, kept and declared after the body closed, is
    // `OutOfScope` naming `inner`, whether `inner` is the receiver or the search.
    // Justification: the value prints both operands, so it carries each one's reads to every statement it reaches; a
    // test that dropped one would let a statement outside the body print a name it cannot see.
    for receiver in [true, false] {
      let built = crate::rust::script::Script::iife(
        crate::domain::artifact::script_kind::ScriptKind::Classic,
        crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
        |b| {
          let mut kept = std::option::Option::None;
          b.if_(&b.boolean(true), |inner| {
            let read = inner.constant("inner", &inner.string("x"))?;
            let plain = inner.string("y");
            kept = std::option::Option::Some(if receiver {
              read.includes(&plain)
            } else {
              plain.includes(&read)
            });
            std::result::Result::Ok(())
          })?;
          b.constant("held", &kept.expect("the body runs once"))?;
          std::result::Result::Ok(())
        },
      );
      std::assert_eq!(
        built.err(),
        std::option::Option::Some(crate::error::build_error::BuildError::OutOfScope {
          ident: std::string::String::from("inner"),
        }),
        "receiver {receiver}"
      );
    }
  }
}
