//! `HookWrites<'s, C>`: the entries one `Block::export_hooks` writes into the hook object of contract `C`.
//!
//! Revision History
//! - 2026-12-05T14:59:41Z @AI(typewright-v1 18-hook-contract, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-14T06:34:08Z @AI(typewright-v1 0.2.0 Phase C P, on the owner's rulings "Sealed macros (Recommended)" and "Yes, all of Phase C (Recommended)"): `set` cannot fail and returns nothing: `hook_entry!` checks the name at `cargo check`, and `set` asserts the same `const fn` check after monomorphization, the backstop of an entry that bypassed the seal. `checked` and its run-time test are gone (`BuildError::HookName` with them); the check and its test are `valid_hook_name`'s, and the refusals are ui pins.

/// The writes of one `export_hooks`, in order.
pub struct HookWrites<'s, C> {
  writes: std::vec::Vec<(&'static str, crate::domain::ts_module::expr::Expr)>,
  refs: std::vec::Vec<crate::rust::decl_ref::DeclRef>,
  brand: std::marker::PhantomData<fn(&'s ()) -> &'s ()>,
  contract: std::marker::PhantomData<fn() -> C>,
}

impl<'s, C: crate::rust::hook_contract::HookContract> HookWrites<'s, C> {
  /// No writes yet; only `Block::export_hooks` calls this.
  pub(crate) fn new() -> HookWrites<'s, C> {
    HookWrites {
      writes: std::vec::Vec::new(),
      refs: std::vec::Vec::new(),
      brand: std::marker::PhantomData,
      contract: std::marker::PhantomData,
    }
  }

  /// Writes `value`, a function of the entry's own marker, under the entry's name. A function marker is the only
  /// value an entry takes: data is not one. The name was checked when `hook_entry!` declared the entry; an entry
  /// that bypassed the seal with a refused name fails the build here.
  pub fn set<E: crate::rust::hook_entry::HookEntry<Contract = C>>(
    &mut self,
    value: &crate::rust::ex::Ex<'s, E::Signature>,
  ) {
    const { std::assert!(crate::rust::valid_hook_name::valid_hook_name(E::NAME)) };
    self.writes.push((E::NAME, value.expr().clone()));
    self.refs.extend(value.refs().iter().cloned());
  }

  /// The writes and the declarations they read; only `Block::export_hooks` calls this.
  pub(crate) fn into_parts(
    self,
  ) -> (
    std::vec::Vec<(&'static str, crate::domain::ts_module::expr::Expr)>,
    std::vec::Vec<crate::rust::decl_ref::DeclRef>,
  ) {
    (self.writes, self.refs)
  }
}
