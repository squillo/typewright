//! The Svelte component model and its one printer (typewright-v1 TW-11 L12).
//!
//! A component is an instance script (the SAME statements the TypeScript printer prints) and markup built
//! from typed nodes. The floor it is built under:
//!
//! 1. No raw string reaches markup. Text and attribute values go through `encode_markup`; an expression is
//!    printed by the one expression printer; the script by the one statement printer.
//! 2. There is NO raw-HTML node, so `{@html ...}` cannot be printed.
//! 3. Tag, attribute and event names are validated types. A handler is a `Reference`, never text. A
//!    URL-bearing attribute is its own variant and takes only a checked `UrlValue`.
//! 4. The script's string and comment text is neutralised by the encoders the TypeScript printer uses.
//!
//! A component's instance script may import (`script_import`, on the owner's ruling "Typed imports field", 2026-11-19):
//! value imports print in both projections, type imports in the TypeScript one only.
//!
//! Markup may hold an `{#if}` block (`if_block`, `if_branch`), with `{:else if}` branches and an `{:else}`; a block
//! is transparent to the element rules, and no block stands in `textarea` or `title`. It may hold a child component
//! with no props (`component_tag`, `<Name />`) and a render tag (`render_tag`, `{@render snippet()}`); neither stands
//! in `textarea` or `title`, and the element rules do not read through a component.
//!
//! NOT BUILT in this slice: component props and children, directives (`bind:`, `use:`, `class:`), the other
//! blocks (`{#each}`, `{#await}`, `{#key}`, `{#snippet}`), spreads, a URL computed at run time, `srcdoc`, and the
//! elements whose content is not ordinary text (`script`, `style`, `svg`, `math` and the raw-text elements).
//!
//! Revision History
//! - 2026-11-17T16:00:00Z @AI(typewright-v1 TW-11 L12): NEW.
//! - 2026-11-18T18:05:00Z @AI(typewright-v1 TW-11, the Svelte content model): `placement_refusal` declared.
//! - 2026-11-19T23:16:55Z @AI(typewright-v1, Svelte imports for a consumer's Layout-by-route, on the owner's ruling "Typed imports field"): `script_import` declared, appended last.
//! - 2026-11-19T23:40:58Z @AI(typewright-v1, Svelte blocks for a consumer's Layout-by-route): `if_branch` and `if_block` declared, appended last.
//! - 2026-11-20T02:45:46Z @AI(typewright-v1, Svelte component and render tags for a consumer's Layout-by-route): `component_tag` and `render_tag` declared, appended last.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

pub mod attribute;
pub mod attribute_name;
pub mod component;
pub mod element;
pub mod encode_markup;
pub mod event_name;
pub mod node;
pub mod placement_refusal;
pub mod print_component;
pub mod svelte_error;
pub mod tag_name;
pub mod url_attribute;
pub mod url_value;

// typewright-v1, Svelte imports (2026-11-19), appended last.
pub mod script_import;

// typewright-v1, Svelte blocks (2026-11-19), appended last.
pub mod if_block;
pub mod if_branch;

// typewright-v1, Svelte component and render tags (2026-11-20), appended last.
pub mod component_tag;
pub mod render_tag;
