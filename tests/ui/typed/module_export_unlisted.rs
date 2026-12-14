//! A narrowed namespace reads only an export its contract lists: `export` of an export of the contract that its
//! `module_contract!` does not list does not compile, since the contract's run-time check did not cover it.
//!
//! Revision History
//! - 2026-12-14T15:08:27Z @AI(typewright-v1 0.2.0 Phase C B, on the owner's rulings "Sealed macros (Recommended)" and "Exhaustive closure (Recommended)"): NEW. Replaces the run-time `BuildError::UnknownKey` of `Namespace::export`, which stays as the backstop of a mark written by hand through `__private`.

struct Page;

typewright::module_contract! {
  impl ModuleContract for Page {
    exports = [Ready];
  }
}

struct Ready;

typewright::module_export! {
  impl ModuleExport for Ready {
    type Contract = Page;
    type Signature = typewright::rust::fn0::Fn0<typewright::rust::ts_void::TsVoid>;
    const NAME = "ready";
  }
}

struct Unlisted;

typewright::module_export! {
  impl ModuleExport for Unlisted {
    type Contract = Page;
    type Signature = typewright::rust::fn0::Fn0<typewright::rust::ts_void::TsVoid>;
    const NAME = "unlisted";
  }
}

fn read<'s>(page: &typewright::rust::ex::Ex<'s, typewright::rust::namespace::Namespace<Page>>) {
  let _ = page.export::<Ready>();
  let _ = page.export::<Unlisted>();
}

fn main() {}
