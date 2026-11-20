//! `IfBlock`: Svelte's `{#if}` block, with its `{:else if}` branches and its `{:else}`.
//!
//! The block has at least one branch by construction (`first`), so `{#if}{/if}` with no condition cannot be built.
//! It prints as `{#if A}…{:else if B}…{:else}…{/if}`, with no whitespace added. A block is transparent to the
//! element rules: an element inside a branch is checked against the elements around the block as if the block were
//! not there, because Svelte's server render prints the branch's markup in place, and the HTML parser reads it there.
//!
//! Revision History
//! - 2026-11-19T23:40:58Z @AI(PRD-875-EXT, Svelte blocks for Nimble's Layout-by-route): NEW.

/// One `{#if}` block.
#[derive(Debug, Clone, PartialEq)]
pub struct IfBlock {
  /// `{#if condition}nodes`.
  pub first: crate::domain::svelte::if_branch::IfBranch,
  /// Each `{:else if condition}nodes`, in order.
  pub else_ifs: std::vec::Vec<crate::domain::svelte::if_branch::IfBranch>,
  /// `{:else}nodes`, when the block has one.
  pub otherwise: std::option::Option<std::vec::Vec<crate::domain::svelte::node::Node>>,
}
