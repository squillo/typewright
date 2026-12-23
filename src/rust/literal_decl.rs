//! `LiteralDecl` and `literal_enum!`: a consumer's own closed set of string literals, declared in Rust.
//!
//! `Ty` is sealed, so a consumer cannot implement it. The route is the one `data_record!` takes through `Record`:
//! the macro writes the enum and this public trait, and typewright's `Literal<L>` (as `Data<R>` is for a record) is
//! the sealed `Ty`, spelled as the union of the texts' string-literal types (`"a" | "b"`, through the type printer's
//! one string-literal spelling), `NonNull`, and (with `dom-core`) a `LiteralEnum` whose `ALL` is the declaration
//! order. The macro accepts string literals only, refuses an empty enum (no rule matches) and a text written twice
//! (a compile-time assertion). The trait is sealed by `__private::literal_decl_seal::LiteralDeclSeal`: `literal_enum!`
//! is its only implementation, so every set is non-empty and every text distinct (the owner's ruling "Spell all
//! (Recommended)"); a set whose seal was bypassed through `__private` with no text is still spelled, `never`.
//!
//! Revision History
//! - 2026-12-05T21:59:19Z @AI(typewright-v1 21-literal-guard, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-22T05:24:24Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Spell all (Recommended)"): sealed by `__private::literal_decl_seal::LiteralDeclSeal`; the expansion of `literal_enum!` implements the seal, appended last, so the macro is its only implementation (`tests/ui/typed/literal_decl_unsealed.rs`); the documentation says so.

/// A consumer-declared closed set of string literals; written by `literal_enum!`.
pub trait LiteralDecl:
  crate::__private::literal_decl_seal::LiteralDeclSeal + Copy + 'static
{
  /// Every text, in declaration order.
  const TEXTS: &'static [&'static str];
  /// Every variant, as a `Literal`, in declaration order.
  const ALL: &'static [crate::rust::literal::Literal<Self>];
  /// The variant's position in `ALL` and `TEXTS`.
  fn position(self) -> usize;
}

/// Whether two of `texts` are equal; `literal_enum!`'s compile-time check.
pub const fn has_duplicate(texts: &[&str]) -> bool {
  let mut i = 0;
  while i < texts.len() {
    let mut j = i + 1;
    while j < texts.len() {
      let (left, right) = (texts[i].as_bytes(), texts[j].as_bytes());
      let mut same = left.len() == right.len();
      let mut k = 0;
      while same && k < left.len() {
        same = left[k] == right[k];
        k += 1;
      }
      if same {
        return true;
      }
      j += 1;
    }
    i += 1;
  }
  false
}

/// Declares a closed set of string literals: `literal_enum! { pub enum Mode { Open = "open", Shut = "shut" } }`.
#[macro_export]
macro_rules! literal_enum {
  (
    $(#[$meta:meta])*
    $vis:vis enum $name:ident { $( $(#[$vmeta:meta])* $variant:ident = $text:literal ),+ $(,)? }
  ) => {
    $(#[$meta])*
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    $vis enum $name { $( $(#[$vmeta])* $variant ),+ }

    impl $crate::rust::literal_decl::LiteralDecl for $name {
      const TEXTS: &'static [&'static str] = &[$($text),+];
      const ALL: &'static [$crate::rust::literal::Literal<Self>] =
        &[$($crate::rust::literal::Literal::of(Self::$variant)),+];
      fn position(self) -> usize {
        self as usize
      }
    }

    const _: () = ::std::assert!(
      !$crate::rust::literal_decl::has_duplicate(<$name as $crate::rust::literal_decl::LiteralDecl>::TEXTS),
      "literal_enum!: a text is written twice"
    );

    // Unlisted in diagnostics: an unsealed impl's error names the macro, not the types that used it.
    #[diagnostic::do_not_recommend]
    impl $crate::__private::literal_decl_seal::LiteralDeclSeal for $name {}
  };
}

#[cfg(test)]
mod tests {
  #[test]
  fn a_text_written_twice_is_found_and_distinct_texts_are_not() {
    // Test: `["a", "b", "a"]` and `["ab", "ab"]` have a duplicate; `["a", "b"]`, `["a", "ab"]`, `["ab", "ac"]` and
    // `[]` do not.
    // Justification: `literal_enum!` refuses a duplicate text through this check; two variants of one text would make
    // `match_literal` print two cases of one value, the second never reached.
    std::assert!(super::has_duplicate(&["a", "b", "a"]));
    std::assert!(super::has_duplicate(&["ab", "ab"]));
    for distinct in [
      &["a", "b"][..],
      &["a", "ab"][..],
      &["ab", "ac"][..],
      &[][..],
    ] {
      std::assert!(!super::has_duplicate(distinct), "{distinct:?}");
    }
  }
}
