//! The declaration of a module a corpus program imports, printed from the consumer's contract and written beside the
//! corpus, where the strict TypeScript check (`scripts/ts-check.sh`) finds it.
//!
//! Revision History
//! - 2026-12-12T17:17:38Z @AI(typewright-v1 0.2.0 Phase A, on the owner's ruling "Close all four as 0.2.0 (Recommended)"): NEW. The
//!   popup's module calls import `./wasm/shim.js`; its declaration is the contract's (`contract_declaration`).
//! - 2026-12-24T17:58:30Z @AI(typewright-v1 0.2.0 Phase D door, on the owner's ruling "Opaque output (Recommended)"): a `Script` constructor returns a `Program`, so this file reads one (a test that still needs the body model reads it through the transitional `module()`).

/// The error a build fails with.
type Failure = std::boxed::Box<dyn std::error::Error>;

/// The declaration `PopupModule` prints: one ambient constant per export, in the contract's order, then the export list.
const SHIM_DECLARATION: &str = "declare const typewright$export0: (a: string) => Promise< unknown>;\n\
  declare const typewright$export1: () => string;\n\
  declare const typewright$export2: (a: string) => string;\n\
  declare const typewright$export3: (a: string) => string;\n\
  declare const typewright$export4: (a: string) => string;\n\
  declare const typewright$export5: (a: string, b: string, c: string) => string;\n\
  declare const typewright$export6: (a: string, b: string, c: string) => string;\n\
  declare const typewright$export7: (a: string, b: string | null, c: string) => string;\n\
  export { typewright$export0 as default, typewright$export1 as version, typewright$export2 as origin_key, \
  typewright$export3 as site_label, typewright$export4 as site_title, typewright$export5 as summarize, \
  typewright$export6 as compose, typewright$export7 as row };\n";

/// Test: the popup's contract prints exactly `SHIM_DECLARATION`, and it is written as `wasm/shim.d.ts` (the shim's
/// `./wasm/shim.js`, less `./`, as a declaration file) in the imports directory of the module calls' corpus pair,
/// which this test writes with the same bytes `printer_roundtrip` pins.
/// Justification: strict `tsc` refuses the program's `import("./wasm/shim.js")` (TS2307) unless a declaration of the
/// module is where it resolves the path; the declaration is the contract the program's run-time check reads, so a type
/// that differed from the one `narrow` asserts, or a dropped export, would change these bytes.
#[test]
fn module_calls_import_the_declaration_their_contract_prints() -> std::result::Result<(), Failure> {
  let module = typewright::examples::extension_popup::module_calls()?;
  let (typescript, _) =
    crate::corpus_typed::emit_typed("typed_extension_module_calls", module.module())?;
  let declaration = typewright::rust::contract_declaration::contract_declaration::<
    typewright::examples::popup_module::PopupModule,
  >()?;
  std::assert_eq!(declaration, SHIM_DECLARATION);
  let imported = <typewright::examples::popup_module::ShimModule as typewright::domain::ts_module::static_path::StaticPath>::PATH;
  let relative = imported
    .strip_prefix("./")
    .and_then(|path| path.strip_suffix(".js"))
    .ok_or("the shim's path is `./<path>.js`")?;
  let file = crate::corpus_imports::imports_of(&typescript)?.join([relative, ".d.ts"].concat());
  std::fs::create_dir_all(file.parent().ok_or("the declaration has a directory")?)?;
  std::fs::write(file, declaration)?;
  std::result::Result::Ok(())
}
