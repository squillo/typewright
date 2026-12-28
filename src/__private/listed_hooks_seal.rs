//! `ListedHooksSeal`: the seal of `rust::listed_hooks::ListedHooks`.
//!
//! Revision History
//! - 2026-12-28T04:32:33Z @AI(typewright-v1 0.2.0 overlay publish door, on the owner's ruling "Publish over hooks (Recommended)"): NEW.

/// Implemented by `hook_contract!` only, when it is given `const ENTRIES`, so that every `ListedHooks` had its
/// entries checked at `cargo check`: each one the contract's own, and no two with the same name.
#[diagnostic::on_unimplemented(
  message = "`{Self}` is not a hook contract that lists its entries",
  label = "no `const ENTRIES` in its `hook_contract!`",
  note = "`Block::publish_global` writes every entry of its contract once: list them with `const ENTRIES = [..];` in the contract's `typewright::hook_contract!`"
)]
pub trait ListedHooksSeal {}
