//! `Literal<L>`: the typed marker and value of a consumer's `literal_enum!`, as `Data<R>` is of a `data_record!`.
//!
//! It is the sealed `Ty` of `L`'s texts, spelled as their string-literal union right-nested so it prints flat (`"a" | "b" | "c"`), `NonNull`, and (with `dom-core`) a
//! `LiteralEnum`, so `Block::guard_literal` narrows a string to it and `Block::match_literal` matches it; each arm
//! gets a `Literal<L>`, and `value` gives the `L` to match on exhaustively in Rust.
//!
//! Revision History
//! - 2026-12-05T21:59:19Z @AI(typewright-v1 21-literal-guard, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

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
  fn ts_type() -> std::option::Option<crate::domain::ts_module::types::TsType> {
    L::TEXTS
      .iter()
      .rev()
      .map(|text| {
        crate::domain::ts_module::types::TsType::StringLiteral(std::string::String::from(*text))
      })
      .reduce(|later, earlier| crate::domain::ts_module::types::TsType::union(earlier, later))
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
