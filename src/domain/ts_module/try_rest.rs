//! `TryRest`: what follows the block of a `try`. A `try` must have a `catch`, a `finally` or both, so the
//! three cases are the three variants and a `try` with neither cannot be built.
//!
//! Revision History
//! - 2026-11-17T19:00:00Z @AI(typewright-v1 TW-11 L7): NEW.
//! - 2026-11-20T03:37:20Z @AI(typewright-v1 TW-10 E8, the vocabulary parameter, on the owner's ruling "Generic now, Page in core"): `CatchClause` and `TryRest` gain the vocabulary parameter `V` (default `Page`); the statements they carry are at `V`.
//! - 2026-11-20T18:07:51Z @AI(typewright-v1 TW-10 E8, on the owner's ruling "Fix it now"): `TryRest::CatchFinally` holds a `CatchClause<V>`, as `Catch` does, where it held a `Page` clause in every vocabulary; the accessors are generic over `V`, and the test's clause and its finally-only rest are annotated at the default.
//! - 2026-11-28T22:33:37Z @AI(typewright-v1 TW-11 Unicode bindings, on the owner's ruling "A name enum per position"): store the checked lexical binding in the control statement.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The `catch` clause of a `try`: its optional parameter and its body.
#[derive(Debug, Clone, PartialEq)]
pub struct CatchClause<
  V: crate::domain::ts_module::vocabulary::Vocabulary = crate::domain::ts_module::page::Page,
> {
  /// The name the thrown value is bound to; `None` prints `catch { … }`.
  pub param: std::option::Option<crate::domain::js_literal::name::Name>,
  /// The statements run when the block throws.
  pub body: std::vec::Vec<crate::domain::ts_module::stmt::Stmt<V>>,
}

/// What follows the block of a `try`.
#[derive(Debug, Clone, PartialEq)]
pub enum TryRest<
  V: crate::domain::ts_module::vocabulary::Vocabulary = crate::domain::ts_module::page::Page,
> {
  /// `catch (param) { … }`.
  Catch(CatchClause<V>),
  /// `finally { … }`.
  Finally(std::vec::Vec<crate::domain::ts_module::stmt::Stmt<V>>),
  /// `catch (param) { … } finally { … }`.
  CatchFinally(
    CatchClause<V>,
    std::vec::Vec<crate::domain::ts_module::stmt::Stmt<V>>,
  ),
}

impl<V: crate::domain::ts_module::vocabulary::Vocabulary> TryRest<V> {
  /// The catch clause, if there is one.
  pub fn catch(&self) -> std::option::Option<&CatchClause<V>> {
    match self {
      TryRest::Catch(clause) | TryRest::CatchFinally(clause, _) => {
        std::option::Option::Some(clause)
      }
      TryRest::Finally(_) => std::option::Option::None,
    }
  }

  /// The `finally` body, if there is one.
  pub fn finally(&self) -> std::option::Option<&[crate::domain::ts_module::stmt::Stmt<V>]> {
    match self {
      TryRest::Finally(body) | TryRest::CatchFinally(_, body) => std::option::Option::Some(body),
      TryRest::Catch(_) => std::option::Option::None,
    }
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn each_case_has_exactly_the_parts_it_names() {
    // Test: `Catch` has a clause and no finally, `Finally` the reverse, `CatchFinally` both.
    // Justification: the printer and the digest read a `try` through these two accessors only.
    let clause: super::CatchClause = super::CatchClause {
      param: std::option::Option::None,
      body: std::vec![],
    };
    let only_catch = super::TryRest::Catch(clause.clone());
    std::assert!(only_catch.catch().is_some() && only_catch.finally().is_none());
    let only_finally: super::TryRest = super::TryRest::Finally(std::vec![]);
    std::assert!(only_finally.catch().is_none() && only_finally.finally().is_some());
    let both = super::TryRest::CatchFinally(clause, std::vec![]);
    std::assert!(both.catch().is_some() && both.finally().is_some());
  }
}
