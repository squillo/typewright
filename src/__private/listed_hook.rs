//! `ListedHook<C>`: an entry the contract `C` lists in `hook_contract!`'s `const ENTRIES`.
//!
//! Revision History
//! - 2026-12-28T04:32:33Z @AI(typewright-v1 0.2.0 overlay publish door, on the owner's ruling "Publish over hooks (Recommended)"): NEW. Implemented by `hook_contract!` only, for each entry its `const ENTRIES` lists; its supertrait is
//!   that entry's `HookEntry<Contract = C>`, so a list naming another contract's entry does not compile.

/// Implemented by `hook_contract!` only, for each entry its `const ENTRIES` lists, so that `Block::publish_global`
/// writes only the entries its contract lists. The supertrait makes the entry one of `C`'s: a list that names an
/// entry of another contract does not compile.
#[diagnostic::on_unimplemented(
  message = "`{Self}` is not an entry the hook contract `{C}` lists",
  label = "not in `{C}`'s `const ENTRIES`",
  note = "`Block::publish_global` writes only the entries its contract lists: add `{Self}` to `const ENTRIES` in the contract's `typewright::hook_contract!`"
)]
pub trait ListedHook<C>: crate::rust::hook_entry::HookEntry<Contract = C> {}
