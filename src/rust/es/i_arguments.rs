//! `IArguments`: the ES built-in `IArguments` (lib.es5.d.ts), what a `function`'s own `arguments` holds.
//!
//! It is spelled by its ES name, `IArguments` (`TsType::Named`), which every place's lib declares, so its reach is
//! `Everywhere`. A value of it is made only by `Gap::void_function` and its siblings, which hand a `function` body its
//! own `arguments` (the owner's rulings "Typed, function bodies only (Recommended)" and "Void, 0-5 params
//! (Recommended)"): an arrow has no `arguments` of its own and a script's top level has none, so neither is offered
//! one. It extends nothing: lib.es5.d.ts gives `IArguments` no ancestor. No member is offered yet: `length`, the
//! index signature and `callee` (which strict mode refuses to read) wait until something asks for one. dom-gen's ES
//! agreement check proves the marker's spelling and reach against the vendored lib.
//!
//! Revision History
//! - 2026-12-29T04:19:53Z @AI(typewright-v1 0.2.0 own arguments, on the owner's rulings "Typed, function bodies only (Recommended)" and "Void, 0-5 params (Recommended)"): created.

/// The ES built-in `IArguments`.
#[derive(Debug)]
pub enum IArguments {}

impl crate::rust::seal::Seal for IArguments {}

impl crate::rust::ty::Ty for IArguments {
  fn spelling()
  -> std::result::Result<crate::rust::spelling::Spelling, crate::error::build_error::BuildError> {
    std::result::Result::Ok(crate::rust::spelling::Spelling::plain(
      crate::domain::ts_module::types::TsType::Named(
        crate::domain::ts_module::type_name::TypeName::new(
          crate::domain::js_literal::js_ident::JsIdent::new("IArguments")?,
        )?,
      ),
    ))
  }
}

// Not offered in the help of a refused bound: a value of it is made only by a function body's builder, never named by
// an author, so the non-null types the compiler lists stay the ones an author can write.
#[diagnostic::do_not_recommend]
impl crate::rust::non_null::NonNull for IArguments {}

#[diagnostic::do_not_recommend]
impl crate::rust::ambient::Ambient for IArguments {
  type Reach = crate::rust::everywhere::Everywhere;
}

#[cfg(test)]
mod tests {
  #[test]
  fn an_arguments_object_is_spelled_iarguments()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: the marker spells `IArguments` as a named type.
    // Justification: lib.es5.d.ts names the type of a function's `arguments` `IArguments`; any other spelling would
    // annotate a value as a type tsc does not have.
    std::assert_eq!(
      <super::IArguments as crate::rust::ty::Ty>::ts_type(),
      std::option::Option::Some(crate::domain::ts_module::types::TsType::Named(
        crate::domain::ts_module::type_name::TypeName::new(
          crate::domain::js_literal::js_ident::JsIdent::new("IArguments")?
        )?
      ))
    );
    std::result::Result::Ok(())
  }
}
