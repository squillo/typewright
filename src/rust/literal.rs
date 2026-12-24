//! `Literal<L>`: the typed marker and value of a consumer's `literal_enum!`, as `Data<R>` is of a `data_record!`.
//!
//! It is the sealed `Ty` of `L`'s texts, spelled as their string-literal union right-nested so it prints flat
//! (`"a" | "b" | "c"`), and a set with no text, which only a seal bypassed through `__private` can declare, as `never`
//! (the owner's ruling "Spell all (Recommended)"); it is `NonNull`, and (with `dom-core`) a `LiteralEnum`, so `Block::guard_literal` narrows a string to it and `Block::match_literal` matches it; each arm
//! gets a `Literal<L>`, and `value` gives the `L` to match on exhaustively in Rust.
//!
//! Revision History
//! - 2026-12-05T21:59:19Z @AI(typewright-v1 21-literal-guard, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-22T05:24:24Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Spell all (Recommended)"): a set with no text is spelled `never`, so the type always has a spelling; the doc says so; a test, appended last.
//! - 2026-12-22T16:46:54Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Make it total (Recommended)"): `spelling` in place of `ts_type`: the union of the texts, or `never` for none.
//! - 2026-12-23T16:27:40Z @AI(typewright-v1 0.2.0 Phase C C+D, on the owner's ruling "B: Ambient+Reach (Recommended)"): `Ambient`, appended last: its reach is `Everywhere`, since a union of string literals names no DOM interface.

/// A value of the consumer's literal set `L`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Literal<L>(L);

impl<L: crate::rust::literal_decl::LiteralDecl> Literal<L> {
  /// `value` as a `Literal`.
  pub const fn of(value: L) -> Literal<L> {
    Literal(value)
  }

  /// The consumer's variant.
  pub fn value(self) -> L {
    self.0
  }
}

impl<L: crate::rust::literal_decl::LiteralDecl> crate::rust::seal::Seal for Literal<L> {}

impl<L: crate::rust::literal_decl::LiteralDecl> crate::rust::ty::Ty for Literal<L> {
  fn spelling()
  -> std::result::Result<crate::rust::spelling::Spelling, crate::error::build_error::BuildError> {
    std::result::Result::Ok(crate::rust::spelling::Spelling::plain(
      L::TEXTS
        .iter()
        .rev()
        .map(|text| {
          crate::domain::ts_module::types::TsType::StringLiteral(std::string::String::from(*text))
        })
        .reduce(|later, earlier| crate::domain::ts_module::types::TsType::union(earlier, later))
        .unwrap_or(crate::domain::ts_module::types::TsType::Never),
    ))
  }

  fn widens() -> bool {
    true
  }
}

impl<L: crate::rust::literal_decl::LiteralDecl> crate::rust::non_null::NonNull for Literal<L> {}

#[cfg(feature = "dom-core")]
impl<L: crate::rust::literal_decl::LiteralDecl> crate::rust::literal_enum::LiteralEnum
  for Literal<L>
{
  fn text(self) -> &'static str {
    L::TEXTS[self.0.position()]
  }

  const ALL: &'static [Self] = L::ALL;
}

#[diagnostic::do_not_recommend]
impl<L: crate::rust::literal_decl::LiteralDecl> crate::rust::ambient::Ambient for Literal<L> {
  type Reach = crate::rust::everywhere::Everywhere;
}

#[cfg(test)]
mod tests {
  #[test]
  fn a_set_is_spelled_as_its_union_and_a_set_with_no_text_as_never() {
    // Test: a set of `"open"` and `"shut"` is spelled `'open' | 'shut'`, right-nested; a set with no text, whose seal
    // is written by hand as only a bypass through `__private` could, is spelled `never`.
    // Justification: every marker is spelled (the owner's ruling "Spell all (Recommended)"); a set with no text has
    // no value, which is exactly what `never` says, so a door that annotates it is still sound.
    #[derive(Debug, Clone, Copy)]
    enum Mode {
      Open,
      Shut,
    }
    impl crate::__private::literal_decl_seal::LiteralDeclSeal for Mode {}
    impl crate::rust::literal_decl::LiteralDecl for Mode {
      const TEXTS: &'static [&'static str] = &["open", "shut"];
      const ALL: &'static [super::Literal<Self>] = &[
        super::Literal::of(Mode::Open),
        super::Literal::of(Mode::Shut),
      ];
      fn position(self) -> usize {
        self as usize
      }
    }
    #[derive(Debug, Clone, Copy)]
    enum Nothing {}
    impl crate::__private::literal_decl_seal::LiteralDeclSeal for Nothing {}
    impl crate::rust::literal_decl::LiteralDecl for Nothing {
      const TEXTS: &'static [&'static str] = &[];
      const ALL: &'static [super::Literal<Self>] = &[];
      fn position(self) -> usize {
        match self {}
      }
    }
    std::assert_eq!(
      <super::Literal<Mode> as crate::rust::ty::Ty>::ts_type(),
      std::option::Option::Some(crate::domain::ts_module::types::TsType::union(
        crate::domain::ts_module::types::TsType::StringLiteral(std::string::String::from("open")),
        crate::domain::ts_module::types::TsType::StringLiteral(std::string::String::from("shut")),
      ))
    );
    std::assert_eq!(
      <super::Literal<Nothing> as crate::rust::ty::Ty>::ts_type(),
      std::option::Option::Some(crate::domain::ts_module::types::TsType::Never)
    );
  }
}
