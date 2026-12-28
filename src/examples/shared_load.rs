//! `shared_load`: a page that loads a list whose TypeScript types ts-rs declares and whose wire typewright proves.
//!
//! The problem: a Rust service and a TypeScript page share the type of a response. ts-rs owns the shared
//! declaration (`bindings/SharedPage.ts`, `bindings/SharedItem.ts`); the page must not declare it again, and must
//! still refuse a body of the wrong shape at run time. The page's statements are `shared_load_page`'s: a click on
//! `more` asks `/v1/shared` and decodes the body with the decoder built from `SharedPage`'s serde trace
//! (`then_decode_shared`), listing each item's name in `results` and the total count in `note`, or `Refused`.
//!
//! The printed program is an ES module: `import type { SharedItem } from './bindings/SharedItem';` and
//! `import type { SharedPage } from './bindings/SharedPage';`, then the house IIFE with the decoders and no
//! `interface` of its own. It is built only because ts-rs's declarations of both types agree with their serde
//! traces (`TsRsAgreement`), under `ts_rs::Config::new().with_large_int("number")`. `shared_load_classic` prints the
//! same statements as a classic script, which aliases the two types instead.
//!
//! Layer and what covers it: the typed layer (`rust`). Its TypeScript is pinned byte for byte, with its
//! JavaScript, in `tests/suite/ts_rs_bindings.rs`, which also writes its labelled corpus pair; its behaviour vectors,
//! a good payload and three of the wrong shape, are in `harness/tests/suite/ts_rs_bindings.rs`.
//!
//! Revision History
//! - 2026-12-09T03:31:17Z @AI(typewright-v1 ts-rs integration, on the owner's ruling "Build option A (Recommended)"): NEW.
//! - 2026-12-22T03:48:16Z @AI(typewright-v1 0.2.0 Phase C TsRs, on the owner's ruling "Everywhere, bytes kept (Recommended)"): the statements moved unchanged to `shared_load_page`, which `shared_load_classic` builds too, and `module_iife` takes no bindings (the shared decode takes them at the call); no printed byte changes.
//! - 2026-12-24T17:58:30Z @AI(typewright-v1 0.2.0 Phase D door, on the owner's ruling "Opaque output (Recommended)"): a `Script` constructor returns a `Program`, so this file reads one (a test that still needs the body model reads it through the transitional `module()`).

/// The shared-page program, importing its declarations from `./bindings`.
pub fn shared_load()
-> std::result::Result<crate::rust::program::Program, crate::examples::l0::Failure> {
  Ok(crate::rust::script::Script::module_iife(
    crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
    crate::examples::shared_load_page::shared_load_page,
  )?)
}
