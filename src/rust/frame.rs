//! `Frame`: one open scope of a typed script: what it declares, and what its statements used.
//!
//! A frame is pushed when a function body or an `if` body opens and popped when it closes.
//! `ids` holds every declaration and narrowing alias made in it (the visibility test), `names` holds
//! the declared names only (the no-shadowing test), and `used` holds every declaration its
//! statements read. On close, the uses that are not declared in the frame are its FREE refs: the
//! outer declarations the closed body depends on.
//!
//! Revision History
//! - 2026-10-22T14:50:00Z @AI(typewright-v1 TW-3): NEW.
//! - 2026-11-19T14:55:20Z @AI(typewright-v1, the typed layer's move, on the owner's rulings "Move and re-pin" and "Move now, first"): `src/domain/typed` is `src/rust`, and every `domain::typed` path is `rust` (path only; no behaviour change).
//! - 2026-11-28T22:21:01Z @AI(typewright-v1 TW-11 Unicode bindings, on the owner's ruling "A name enum per position"): compare declared Unicode and ASCII names by emitted text.
//! - 2026-11-29T17:32:59Z @AI(typewright-v1 FS, on the owner's ruling "we NEVER hardcord a vendor into typewright"): Collect each loader source once in committed read order.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// One open scope.
#[derive(Debug, Default)]
pub(crate) struct Frame {
  ids: std::vec::Vec<crate::rust::decl_id::DeclId>,
  names: std::vec::Vec<crate::domain::js_literal::name::Name>,
  used: std::vec::Vec<crate::rust::decl_ref::DeclRef>,
}

impl Frame {
  /// An empty frame.
  pub(crate) fn new() -> Frame {
    Frame::default()
  }

  /// Records a declaration of `name` as `id`.
  pub(crate) fn declare(
    &mut self,
    id: crate::rust::decl_id::DeclId,
    name: crate::domain::js_literal::name::Name,
  ) {
    self.ids.push(id);
    self.names.push(name);
  }

  /// Records a narrowing alias `id` (visible like a declaration, but it names nothing new).
  pub(crate) fn alias(&mut self, id: crate::rust::decl_id::DeclId) {
    self.ids.push(id);
  }

  /// Whether `id` is declared or aliased in this frame.
  pub(crate) fn holds_id(&self, id: crate::rust::decl_id::DeclId) -> bool {
    self.ids.contains(&id)
  }

  /// Whether `name` is declared in this frame.
  pub(crate) fn holds_name(&self, name: &crate::domain::js_literal::name::Name) -> bool {
    self.names.contains(name)
  }

  /// Records the declarations a pushed statement read.
  pub(crate) fn record_used(&mut self, refs: &[crate::rust::decl_ref::DeclRef]) {
    self.used.extend(refs.iter().cloned());
  }

  /// The uses that are not declared in this frame: what the closed body needs from outside.
  pub(crate) fn free_refs(&self) -> std::vec::Vec<crate::rust::decl_ref::DeclRef> {
    let mut free: std::vec::Vec<crate::rust::decl_ref::DeclRef> = self
      .used
      .iter()
      .filter(|used| !self.holds_id(used.id()))
      .cloned()
      .collect();
    free.dedup();
    free
  }

  /// The distinct script sources in the order their loads occur in this body's reads.
  pub(crate) fn script_urls(&self) -> std::vec::Vec<&'static str> {
    let mut urls = std::vec::Vec::new();
    for url in self.used.iter().filter_map(|read| read.script_url) {
      if !urls.contains(&url) {
        urls.push(url);
      }
    }
    urls
  }
}

#[cfg(test)]
mod tests {
  fn name(text: &str) -> crate::domain::js_literal::name::Name {
    match crate::domain::js_literal::js_ident::JsIdent::new(text) {
      std::result::Result::Ok(name) => name.into(),
      std::result::Result::Err(refusal) => std::panic!("fixture name {text:?}: {refusal}"),
    }
  }

  #[test]
  fn an_alias_is_visible_but_names_nothing() {
    // Test: an alias id is held, its name is not.
    // Justification: narrowing must not make a name unavailable to a later declaration.
    let mut frame = super::Frame::new();
    let id = crate::rust::decl_id::DeclId::new(1);
    frame.alias(id);
    std::assert!(frame.holds_id(id));
    std::assert!(!frame.holds_name(&name("x")));
  }

  #[test]
  fn free_refs_exclude_what_the_frame_declares() {
    // Test: a use of an own declaration is not free; a use of an outer one is.
    // Justification: a closed body depends only on the declarations it did not make.
    let mut frame = super::Frame::new();
    let own = crate::rust::decl_id::DeclId::new(1);
    let outer = crate::rust::decl_id::DeclId::new(2);
    frame.declare(own, name("inner"));
    frame.record_used(&[
      crate::rust::decl_ref::DeclRef::new(own, name("inner")),
      crate::rust::decl_ref::DeclRef::new(outer, name("outer")),
    ]);
    let free = frame.free_refs();
    std::assert_eq!(free.len(), 1);
    std::assert_eq!(free[0].id(), outer);
  }
}
