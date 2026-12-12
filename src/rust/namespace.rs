//! `Namespace<C>`: the namespace of a dynamically imported module, checked against the consumer's contract `C`.
//!
//! Made only by `Ex<Unknown>::narrow`, which checks at run time that every export `C` lists is a function. It is
//! spelled as the object type of those exports (`{ name: (a: string) => string; … }`), and `export` reads one of
//! them as its function marker, so a call takes the declared parameter types and gives the declared result. An
//! `Unknown` has no export reads (pinned by `tests/ui`).
//!
//! Revision History
//! - 2026-12-05T09:37:26Z @AI(typewright-v1 16-module-contract, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-10T13:54:44Z @AI(typewright-v1 G20-G21 for the STC content script, on the owner's word "CODE EVERYTHING WE CAN!"): `NonNull`, appended last: a module namespace is an object, never `null`, so a state record's field may hold `Namespace<C> | null` until the import settles.

/// A module namespace checked against the contract `C`.
pub struct Namespace<C>(std::marker::PhantomData<fn() -> C>);

impl<C: crate::rust::module_contract::ModuleContract> crate::rust::seal::Seal for Namespace<C> {}

impl<C: crate::rust::module_contract::ModuleContract> crate::rust::ty::Ty for Namespace<C> {
  fn ts_type() -> std::option::Option<crate::domain::ts_module::types::TsType> {
    let mut members = std::vec::Vec::new();
    for spec in C::exports() {
      let name = crate::domain::ts_module::member_name::MemberName::new(spec.name()).ok()?;
      members.push(crate::domain::ts_module::type_member::TypeMember::required(
        name,
        spec.ty()?.clone(),
      ));
    }
    std::option::Option::Some(crate::domain::ts_module::types::TsType::object(members))
  }
}

impl<C: crate::rust::module_contract::ModuleContract> crate::rust::non_null::NonNull
  for Namespace<C>
{
}

impl<'s, C: crate::rust::module_contract::ModuleContract> crate::rust::ex::Ex<'s, Namespace<C>> {
  /// `self.name`, the export `X`, as its function marker: call it with `call0` to `call3`, which print
  /// `self.name(args)`.
  ///
  /// # Errors
  ///
  /// `UnknownKey` when `X` is not one of the exports `C` lists, so the run-time check did not cover it.
  pub fn export<X: crate::rust::module_export::ModuleExport<Contract = C>>(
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

#[cfg(test)]
mod tests {
  /// A contract of one export.
  struct One;

  impl crate::rust::module_contract::ModuleContract for One {
    fn exports() -> std::vec::Vec<crate::rust::export_spec::ExportSpec> {
      std::vec![crate::rust::export_spec::ExportSpec::of::<Listed>()]
    }
  }

  /// The listed export.
  struct Listed;

  impl crate::rust::module_export::ModuleExport for Listed {
    type Contract = One;
    type Signature = crate::rust::fn0::Fn0<crate::rust::ts_string::TsString>;
    const NAME: &'static str = "listed";
  }

  /// An export of the contract that the contract does not list.
  struct Unlisted;

  impl crate::rust::module_export::ModuleExport for Unlisted {
    type Contract = One;
    type Signature = crate::rust::fn0::Fn0<crate::rust::ts_string::TsString>;
    const NAME: &'static str = "unlisted";
  }

  #[test]
  fn an_export_the_contract_does_not_list_is_refused_and_a_listed_one_is_read() {
    // Test: on a namespace of `One`, `export::<Listed>` reads `ns.listed`, and `export::<Unlisted>` is `UnknownKey`.
    // Justification: the run-time check covers the listed exports only, so a read of any other would call a member
    // nobody checked was a function.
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
}
