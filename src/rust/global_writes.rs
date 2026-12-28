//! `GlobalWrites`: the entries one `Block::publish_global` publishes on `globalThis`.
//!
//! Revision History
//! - 2026-12-28T04:32:49Z @AI(typewright-v1 0.2.0 overlay publish door, on the owner's ruling "Publish over hooks (Recommended)"): NEW.

/// The entries of one `Block::publish_global`, in the order they were written.
pub struct GlobalWrites<'s, C> {
  writes: std::vec::Vec<(&'static str, crate::domain::ts_module::expr::Expr)>,
  refs: std::vec::Vec<crate::rust::decl_ref::DeclRef>,
  brand: std::marker::PhantomData<fn(&'s ()) -> &'s ()>,
  contract: std::marker::PhantomData<fn() -> C>,
}

impl<'s, C: crate::rust::listed_hooks::ListedHooks> GlobalWrites<'s, C> {
  /// No writes yet; only `Block::publish_global` calls this.
  pub(crate) fn new() -> GlobalWrites<'s, C> {
    GlobalWrites {
      writes: std::vec::Vec::new(),
      refs: std::vec::Vec::new(),
      brand: std::marker::PhantomData,
      contract: std::marker::PhantomData,
    }
  }

  /// Writes `value`, a function of the entry's own marker, under the entry's name. Only an entry `C` lists is
  /// taken, so an unlisted one does not compile; `Block::publish_global` refuses an entry written twice or never.
  /// The name was checked when `hook_entry!` declared the entry; an entry that bypassed the seal with a refused name
  /// fails the build here.
  pub fn set<E: crate::__private::listed_hook::ListedHook<C>>(
    &mut self,
    value: &crate::rust::ex::Ex<'s, E::Signature>,
  ) {
    const { std::assert!(crate::rust::valid_hook_name::valid_hook_name(E::NAME)) };
    self.writes.push((E::NAME, value.expr().clone()));
    self.refs.extend(value.refs().iter().cloned());
  }

  /// The writes and the declarations they read; only `Block::publish_global` calls this.
  pub(crate) fn into_parts(
    self,
  ) -> (
    std::vec::Vec<(&'static str, crate::domain::ts_module::expr::Expr)>,
    std::vec::Vec<crate::rust::decl_ref::DeclRef>,
  ) {
    (self.writes, self.refs)
  }
}
