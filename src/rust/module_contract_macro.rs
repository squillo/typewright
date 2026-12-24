//! `module_contract!`: the only implementation of the sealed `ModuleContract`, checked when the consumer's crate is
//! checked.
//!
//! Revision History
//! - 2026-12-14T15:00:01Z @AI(typewright-v1 0.2.0 Phase C B, on the owner's rulings "Sealed macros (Recommended)" and "Exhaustive closure (Recommended)"): NEW.
//! - 2026-12-23T16:27:40Z @AI(typewright-v1 0.2.0 Phase C C+D, on the owner's ruling "Carry via macros (Recommended)"): the expansion also implements `__private::ambient_exports::AmbientExports`, appended last, with the reach of the listed exports' signatures joined, over `for<'__a> (<A as ModuleExport>::Signature, (..)): AmbientList<Reach = __R>`, the list written by the internal rule `@reach`, appended last; the documentation says so.

/// Declares a module contract: the consumer's own type implements `ModuleContract` with the exports it lists, in
/// order, each declared with `module_export!`. The macro also implements the trait's seal, marks each listed export
/// `__private::listed::Listed` for the contract, which `Namespace::export` asks for, and adds a `const` item that
/// checks that no two listed exports have the same name. So, at `cargo check`: reading an export the contract does not
/// list is `error[E0277]`, an export listed twice `error[E0119]`, a listed export of another contract
/// `error[E0271]`, and two exports of one name `error[E0080]`, at this macro's line. It also writes the contract's
/// reach carrier (`__private::ambient_exports::AmbientExports`) from the listed exports' signatures, over a
/// higher-ranked bound checked where the contract is used, so `Namespace<C>` is `Ambient` with their reach joined.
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
/// std::assert_eq!(
///   typewright::rust::contract_declaration::contract_declaration::<Page>()?,
///   "declare const typewright$export0: () => void;\nexport { typewright$export0 as ready };\n"
/// );
/// # std::result::Result::<(), typewright::error::build_error::BuildError>::Ok(())
/// ```
///
/// Reading an export the contract does not list does not compile:
///
/// ```compile_fail,E0277
/// struct Page;
///
/// struct Ready;
///
/// typewright::module_export! {
///   impl ModuleExport for Ready {
///     type Contract = Page;
///     type Signature = typewright::rust::fn0::Fn0<typewright::rust::ts_void::TsVoid>;
///     const NAME = "ready";
///   }
/// }
///
/// struct Unlisted;
///
/// typewright::module_export! {
///   impl ModuleExport for Unlisted {
///     type Contract = Page;
///     type Signature = typewright::rust::fn0::Fn0<typewright::rust::ts_void::TsVoid>;
///     const NAME = "unlisted";
///   }
/// }
///
/// typewright::module_contract! {
///   impl ModuleContract for Page {
///     exports = [Ready];
///   }
/// }
///
/// fn read<'s>(page: &typewright::rust::ex::Ex<'s, typewright::rust::namespace::Namespace<Page>>) {
///   let _ = page.export::<Unlisted>();
/// }
/// ```
#[macro_export]
macro_rules! module_contract {
  (
    impl ModuleContract for $contract:ty {
      exports = [$($export:ty),* $(,)?];
    }
  ) => {
    // Unlisted in diagnostics: an unsealed impl's error names the macro, not the types that used it.
    #[diagnostic::do_not_recommend]
    impl $crate::__private::module_contract_seal::ModuleContractSeal for $contract {}

    impl $crate::rust::module_contract::ModuleContract for $contract {
      fn exports() -> ::std::vec::Vec<$crate::rust::export_spec::ExportSpec> {
        ::std::vec![$($crate::rust::export_spec::ExportSpec::of::<$export>()),*]
      }
    }

    $(
      // Unlisted in diagnostics: an unlisted export's error names the macro, not the exports other contracts list.
      #[diagnostic::do_not_recommend]
      impl $crate::__private::listed::Listed<$contract> for $export {}
    )*

    const _: () = ::std::assert!(
      $crate::__private::distinct_names::distinct_names::<()>(&[
        $((<$export as $crate::rust::module_export::ModuleExport>::NAME, ())),*
      ]),
      "module_contract!: two listed exports have the same name"
    );

    // Higher-ranked, so a signature that is not `Ambient` leaves the impl out where the contract is used rather than
    // failing here.
    impl<__R: $crate::rust::reach::Reach> $crate::__private::ambient_exports::AmbientExports for $contract
    where
      for<'__a> $crate::module_contract!(@reach $($export),*): $crate::__private::ambient_list::AmbientList<Reach = __R>,
    {
      type Reach = __R;
    }
  };
  // The listed exports' signatures as an `AmbientList`: `(<A as ModuleExport>::Signature, (.., ()))`.
  (@reach) => { () };
  (@reach $head:ty $(, $tail:ty)*) => {
    (
      <$head as $crate::rust::module_export::ModuleExport>::Signature,
      $crate::module_contract!(@reach $($tail),*),
    )
  };
}
