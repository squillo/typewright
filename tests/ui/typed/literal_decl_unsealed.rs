//! `LiteralDecl` is sealed: an `impl` written by hand, whose texts and variants `literal_enum!` would have written
//! from one list of variants (non-empty, each text once), does not compile.
//!
//! Revision History
//! - 2026-12-22T05:24:24Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Spell all (Recommended)"): NEW.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Mode {
  Open,
}

impl typewright::rust::literal_decl::LiteralDecl for Mode {
  const TEXTS: &'static [&'static str] = &["open"];
  const ALL: &'static [typewright::rust::literal::Literal<Self>] =
    &[typewright::rust::literal::Literal::of(Self::Open)];
  fn position(self) -> usize {
    self as usize
  }
}

fn main() {}
