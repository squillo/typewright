//! `GlobalPath`: a property path from the global object, made of validated identifiers.
//!
//! What a vector calls and what it reads back are named by a typed path, never by a string of
//! script an executor would evaluate: the executor walks `globalThis` one property at a time, so a
//! read can never become code. The root and every member are `JsIdent`s, so a path is non-empty by
//! construction and carries no character that needs quoting. Reserved words are refused in member
//! position too (`x.default` cannot be named); that is narrower than JavaScript, which allows them
//! as property names, and a vector that needs one is a LAST-POSITION widening with its own type.
//!
//! Revision History
//! - 2026-10-15T01:50:00Z @AI(typewright-v1 W0-A): NEW. `root`, `members`, `segments`, `Display`.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// A path from the global object: `root`, then each member in order.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct GlobalPath {
  /// The global binding the path starts at.
  pub root: crate::domain::js_literal::js_ident::JsIdent,
  /// The properties read after the root, in order; empty for the global binding itself.
  pub members: std::vec::Vec<crate::domain::js_literal::js_ident::JsIdent>,
}

impl GlobalPath {
  /// Every segment, root first.
  pub fn segments(&self) -> impl Iterator<Item = &crate::domain::js_literal::js_ident::JsIdent> {
    std::iter::once(&self.root).chain(self.members.iter())
  }
}

/// Writes the dotted form (`root.member.member`) for messages and reports; executors walk
/// [`GlobalPath::segments`] instead of parsing this.
impl std::fmt::Display for GlobalPath {
  fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    formatter.write_str(self.root.as_str())?;
    for member in &self.members {
      formatter.write_str(".")?;
      formatter.write_str(member.as_str())?;
    }
    std::result::Result::Ok(())
  }
}

#[cfg(test)]
mod tests {
  fn ident(text: &str) -> crate::domain::js_literal::js_ident::JsIdent {
    match crate::domain::js_literal::js_ident::JsIdent::new(text) {
      std::result::Result::Ok(value) => value,
      std::result::Result::Err(refusal) => std::panic!("test fixture {text:?} refused: {refusal}"),
    }
  }

  #[test]
  fn segments_start_at_the_root_in_order() {
    // Test: the iterator yields the root, then the members in order.
    // Justification: an executor walks exactly this order; a reordered walk reads the wrong value.
    let path = super::GlobalPath {
      root: ident("app"),
      members: std::vec![ident("state"), ident("step")],
    };
    let walked: std::vec::Vec<&str> = path.segments().map(|segment| segment.as_str()).collect();
    std::assert_eq!(walked, std::vec!["app", "state", "step"]);
  }

  #[test]
  fn display_joins_with_dots_and_a_bare_root_prints_alone() {
    // Test: the dotted form, with and without members.
    // Justification: refusals and reports name a path the way a reader writes it.
    let path = super::GlobalPath {
      root: ident("app"),
      members: std::vec![ident("ready")],
    };
    std::assert_eq!(path.to_string(), "app.ready");
    let bare = super::GlobalPath {
      root: ident("flag"),
      members: std::vec::Vec::new(),
    };
    std::assert_eq!(bare.to_string(), "flag");
  }
}
