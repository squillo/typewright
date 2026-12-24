//! `Namespace<C>`: the namespace of a dynamically imported module, checked against the consumer's contract `C`.
//!
//! Made only by `Ex<Unknown>::narrow`, which checks at run time that every export `C` lists is a function. It is
//! spelled as the object type of those exports (`{ name: (a: string) => string; … }`), and `export` reads one of
//! them as its function marker, so a call takes the declared parameter types and gives the declared result. An
//! `Unknown` has no export reads (pinned by `tests/ui`). `module_export!` refuses at `cargo check` a name that is not a
//! member name and a signature that names a decoded record's interface, so every contract the macros declare is
//! spelled; one whose export's seal was bypassed through `__private` is refused by `spelling`, the backstop of that
//! bypass (`ExportSpec::member`).
//!
//! Revision History
//! - 2026-12-05T09:37:26Z @AI(typewright-v1 16-module-contract, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-10T13:54:44Z @AI(typewright-v1 G20-G21 for the STC content script, on the owner's word "CODE EVERYTHING WE CAN!"): `NonNull`, appended last: a module namespace is an object, never `null`, so a state record's field may hold `Namespace<C> | null` until the import settles.
//! - 2026-12-14T15:03:06Z @AI(typewright-v1 0.2.0 Phase C B, on the owner's rulings "Sealed macros (Recommended)" and "Exhaustive closure (Recommended)"): `export` also asks `__private::listed::Listed<C>`, which `module_contract!` implements for each export it lists, so a read of an unlisted export fails `cargo check` (`tests/ui/typed/module_export_unlisted.rs`); its run-time membership check stays, unchanged, as the backstop of a mark written by hand through `__private`, and its documentation says so. The tests' contract and exports are declared with the macros; `Unlisted`'s mark is written by hand, as only that bypass could, so the backstop's test keeps its assertions and expected values.
//! - 2026-12-22T05:24:24Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Spell all (Recommended)"): `spelling`, the object type of the exports, or the backstop's refusal of an export whose seal was bypassed (`ExportSpec::member`: the name's identifier refusal, or `Data` for a signature naming a decoded record), so `narrow` refuses such a contract by that refusal in place of `Unannotatable`; `ts_type` is made from it; the doc says so.
//! - 2026-12-22T16:46:54Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Make it total (Recommended)"): `ts_type` removed: it is made from `spelling`, as every marker's is.
//! - 2026-12-23T16:27:40Z @AI(typewright-v1 0.2.0 Phase C C+D, on the owner's ruling "Carry via macros (Recommended)"): `Ambient`, appended last: a namespace is one with the reach `module_contract!` writes from its exports' signatures (`__private::ambient_exports::AmbientExports`).

/// A module namespace checked against the contract `C`.
pub struct Namespace<C>(std::marker::PhantomData<fn() -> C>);

impl<C: crate::rust::module_contract::ModuleContract> crate::rust::seal::Seal for Namespace<C> {}

impl<C: crate::rust::module_contract::ModuleContract> crate::rust::ty::Ty for Namespace<C> {
  fn spelling()
  -> std::result::Result<crate::rust::spelling::Spelling, crate::error::build_error::BuildError> {
    let mut members = std::vec::Vec::new();
    for spec in C::exports() {
      let (name, ty) = spec.member()?;
      members.push(crate::domain::ts_module::type_member::TypeMember::required(
        name, ty,
      ));
    }
    std::result::Result::Ok(crate::rust::spelling::Spelling::plain(
      crate::domain::ts_module::types::TsType::object(members),
    ))
  }
}

impl<C: crate::rust::module_contract::ModuleContract> crate::rust::non_null::NonNull
  for Namespace<C>
{
}

impl<'s, C: crate::rust::module_contract::ModuleContract> crate::rust::ex::Ex<'s, Namespace<C>> {
  /// `self.name`, the export `X`, as its function marker: call it with `call0` to `call3`, which print
  /// `self.name(args)`. `X` must be an export `C`'s `module_contract!` lists (`Listed<C>`), so reading any other
  /// export, one the run-time check did not cover, fails `cargo check`.
  ///
  /// # Errors
  ///
  /// `UnknownKey` when `X` is not one of the exports `C` lists. Only a `Listed` mark written by hand, through the
  /// hidden `__private` module, reaches it: this is that bypass's backstop, refused before anything is printed.
  pub fn export<
    X: crate::rust::module_export::ModuleExport<Contract = C> + crate::__private::listed::Listed<C>,
  >(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, X::Signature>,
    crate::error::build_error::BuildError,
  > {
    if !C::exports().iter().any(|spec| spec.name() == X::NAME) {
      return std::result::Result::Err(crate::error::build_error::BuildError::UnknownKey {
        key: std::string::String::from(X::NAME),
      });
    }
    self.read_member(X::NAME)
  }
}

#[diagnostic::do_not_recommend]
impl<C: crate::__private::ambient_exports::AmbientExports> crate::rust::ambient::Ambient
  for Namespace<C>
{
  type Reach = <C as crate::__private::ambient_exports::AmbientExports>::Reach;
}

#[cfg(test)]
mod tests {
  /// A contract of one export.
  struct One;

  crate::module_contract! {
    impl ModuleContract for One {
      exports = [Listed];
    }
  }

  /// The listed export.
  struct Listed;

  crate::module_export! {
    impl ModuleExport for Listed {
      type Contract = One;
      type Signature = crate::rust::fn0::Fn0<crate::rust::ts_string::TsString>;
      const NAME = "listed";
    }
  }

  /// An export of the contract that the contract does not list. Its `Listed` mark is written by hand (last in this
  /// module), as a program could only through `__private`: what lets its read compile and reach the backstop.
  struct Unlisted;

  crate::module_export! {
    impl ModuleExport for Unlisted {
      type Contract = One;
      type Signature = crate::rust::fn0::Fn0<crate::rust::ts_string::TsString>;
      const NAME = "unlisted";
    }
  }

  #[test]
  fn an_export_the_contract_does_not_list_is_refused_and_a_listed_one_is_read() {
    // Test: on a namespace of `One`, `export::<Listed>` reads `ns.listed`, and `export::<Unlisted>` is `UnknownKey`.
    // Justification: the run-time check covers the listed exports only, so a read of any other would call a member
    // nobody checked was a function. Without a mark written by hand that read does not compile
    // (`tests/ui/typed/module_export_unlisted.rs`); this is the backstop of the mark bypassed through `__private`.
    let ns = crate::rust::ex::Ex::<super::Namespace<One>>::from_parts(
      crate::domain::ts_module::expr::Expr::ident(
        crate::domain::js_literal::js_ident::JsIdent::fixed("ns"),
      ),
      std::vec::Vec::new(),
    );
    std::assert!(std::matches!(
      ns.export::<Listed>().map(|read| read.expr().clone()),
      std::result::Result::Ok(crate::domain::ts_module::expr::Expr::Reference(
        crate::domain::ts_module::reference::Reference::Member { .. }
      ))
    ));
    std::assert!(std::matches!(
      ns.export::<Unlisted>(),
      std::result::Result::Err(crate::error::build_error::BuildError::UnknownKey { key }) if key == "unlisted"
    ));
  }

  // `Unlisted`'s mark, written by hand as only a bypass through `__private` could: what lets it reach the backstop.
  impl crate::__private::listed::Listed<One> for Unlisted {}
}
