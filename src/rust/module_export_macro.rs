//! `module_export!`: the only implementation of the sealed `ModuleExport`, checked when the consumer's crate is
//! checked.
//!
//! Revision History
//! - 2026-12-14T15:00:01Z @AI(typewright-v1 0.2.0 Phase C B, on the owner's rulings "Sealed macros (Recommended)" and "Exhaustive closure (Recommended)"): NEW.
//! - 2026-12-22T05:24:24Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Spell all (Recommended)"): a second `const` item, appended last in the expansion, refuses at `cargo check` a signature that names a decoded record (`Ty::LOCAL`), which no declaration file can spell; with every other marker spelled, a contract the macros declare is never refused when the script is built (pinned by `tests/ui/serde/module_export_local_signature.rs`); the doc says so.

/// Declares one export of a module contract: the consumer's own type implements `ModuleExport` with the contract it
/// belongs to, its function marker (`Fn0` to `Fn3`) and its exported name. The macro also implements the trait's
/// seal, and adds a `const` item that checks the name, so a name that `narrow` could not type nor `export` read (not an
/// ASCII identifier, or an HTML sink name such as `innerHTML`) fails `cargo check`, at this macro's line. A reserved
/// word is a sound name, `default` (the default export) among them. A second `const` item checks the signature: one
/// that names a decoded record (`Data<R>`, behind `serde-trace`), whose interface only the script that declares it can
/// spell, fails `cargo check` too, so every contract the macros declare is spelled in its declaration file
/// (`contract_declaration`) and in `narrow`'s assertion. The name is any constant `&'static str`
/// expression: a literal, or a path to a constant. The contract lists the export with `module_contract!`.
///
/// ```
/// /// The page's hook.
/// pub struct Page;
///
/// /// `ready(): void`.
/// pub struct Ready;
///
/// typewright::module_export! {
///   impl ModuleExport for Ready {
///     type Contract = Page;
///     type Signature = typewright::rust::fn0::Fn0<typewright::rust::ts_void::TsVoid>;
///     const NAME = "ready";
///   }
/// }
///
/// typewright::module_contract! {
///   impl ModuleContract for Page {
///     exports = [Ready];
///   }
/// }
/// std::assert_eq!(<Ready as typewright::rust::module_export::ModuleExport>::NAME, "ready");
/// ```
///
/// A name that is an HTML sink does not compile:
///
/// ```compile_fail,E0080
/// struct Page;
///
/// struct Write;
///
/// typewright::module_export! {
///   impl ModuleExport for Write {
///     type Contract = Page;
///     type Signature = typewright::rust::fn0::Fn0<typewright::rust::ts_void::TsVoid>;
///     const NAME = "innerHTML";
///   }
/// }
///
/// typewright::module_contract! {
///   impl ModuleContract for Page {
///     exports = [Write];
///   }
/// }
/// ```
#[macro_export]
macro_rules! module_export {
  (
    impl ModuleExport for $export:ty {
      type Contract = $contract:ty;
      type Signature = $signature:ty;
      const NAME = $name:expr;
    }
  ) => {
    // Unlisted in diagnostics: an unsealed impl's error names the macro, not the types that used it.
    #[diagnostic::do_not_recommend]
    impl $crate::__private::module_export_seal::ModuleExportSeal for $export {}

    impl $crate::rust::module_export::ModuleExport for $export {
      type Contract = $contract;
      type Signature = $signature;
      const NAME: &'static str = $name;
    }

    const _: () = ::std::assert!(
      $crate::__private::valid_export_name::valid_export_name(
        <$export as $crate::rust::module_export::ModuleExport>::NAME
      ),
      "module_export!: the name is not an ASCII identifier, or is an HTML sink name such as `innerHTML`"
    );

    const _: () = ::std::assert!(
      !<<$export as $crate::rust::module_export::ModuleExport>::Signature as $crate::rust::ty::Ty>::LOCAL,
      "module_export!: the signature names a decoded record (`Data<R>`), whose interface only the script that declares it can spell, so the module's declaration file could not name it"
    );
  };
}
