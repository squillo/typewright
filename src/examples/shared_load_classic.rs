//! `shared_load_classic`: `shared_load`'s page as a classic script, which cannot import, naming ts-rs's declarations
//! with local import types.
//!
//! The statements are `shared_load_page`'s, the same as `shared_load`'s. Only the script around them differs: a classic
//! IIFE has no top level to import at, so the shared decode aliases each type it reaches at the top of the IIFE, in
//! the order of their names (`type SharedItem = import('./bindings/SharedItem').SharedItem;` and
//! `type SharedPage = import('./bindings/SharedPage').SharedPage;`), from the specifiers the module form imports, and
//! declares no `interface` of its own (the owner's ruling "Everywhere, bytes kept (Recommended)"). An import type is
//! a type, so the JavaScript has no import, no `require` and no `export`: it is `shared_load`'s less its last
//! `export {};`. It is built only because ts-rs's declarations of both types agree with their serde traces
//! (`TsRsAgreement`).
//!
//! Layer and what covers it: the typed layer (`rust`). Its TypeScript and JavaScript are pinned against
//! `shared_load`'s in `tests/suite/ts_rs_bindings.rs`, which also writes its labelled corpus pair with ts-rs's
//! bindings beside it, where the strict TypeScript check (`scripts/ts-check.sh`) resolves its import types.
//!
//! Revision History
//! - 2026-12-22T03:48:16Z @AI(typewright-v1 0.2.0 Phase C TsRs, on the owner's ruling "Everywhere, bytes kept (Recommended)"): NEW.
//! - 2026-12-24T17:58:30Z @AI(typewright-v1 0.2.0 Phase D door, on the owner's ruling "Opaque output (Recommended)"): a `Script` constructor returns a `Program`, so this file reads one (a test that still needs the body model reads it through the transitional `module()`).

/// The shared-page program as a classic IIFE, aliasing its declarations from `./bindings`.
pub fn shared_load_classic()
-> std::result::Result<crate::rust::program::Program, crate::examples::l0::Failure> {
  Ok(crate::rust::script::Script::iife(
    crate::domain::artifact::script_kind::ScriptKind::Classic,
    crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
    crate::examples::shared_load_page::shared_load_page,
  )?)
}
