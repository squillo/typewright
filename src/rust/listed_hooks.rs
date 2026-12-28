//! `ListedHooks`: a hook contract that lists its entries, the contract `Block::publish_global` publishes.
//!
//! Revision History
//! - 2026-12-28T04:32:39Z @AI(typewright-v1 0.2.0 overlay publish door, on the owner's ruling "Publish over hooks (Recommended)"): NEW.

/// A hook contract that lists its entries, so `Block::publish_global` can write each of them once.
///
/// The trait is sealed: `hook_contract!` implements it when it is given `const ENTRIES = [..];`, and checks the list
/// at `cargo check`. Each listed type must be an entry of this contract, and no two may have the same name.
#[diagnostic::on_unimplemented(
  message = "`{Self}` is not a hook contract that lists its entries",
  label = "no `const ENTRIES` in its `hook_contract!`",
  note = "`Block::publish_global` writes every entry of its contract once: list them with `const ENTRIES = [..];` in the contract's `typewright::hook_contract!`"
)]
pub trait ListedHooks:
  crate::rust::hook_contract::HookContract + crate::__private::listed_hooks_seal::ListedHooksSeal
{
  /// The listed entries' names, in the order `const ENTRIES` lists them, which is the order they are published in.
  const ENTRIES: &'static [&'static str];
}
