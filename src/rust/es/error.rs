//! `Error`: the ES built-in `Error` (lib.es5.d.ts), the value `Block::throw_error` throws.
//!
//! It is spelled by its ES name, `Error` (`TsType::Named`), which every place's lib declares, so its reach is
//! `Everywhere` and a foreign global, a parameter or a constant of it is annotated `Error` in a worker as in a page.
//! `Block::new_error` constructs one from a string message, the overload `new (message?: string): Error` of
//! lib.es5.d.ts's `ErrorConstructor`; `message` reads it back. It extends nothing: lib.es5.d.ts gives `Error` no
//! ancestor. Only these are offered: `name` and `stack`, and the ES2022 `cause` and its `ErrorOptions`, are not
//! typed yet. dom-gen's ES agreement check proves the marker's spelling, reach, `message` and `new_error` against
//! the vendored lib.
//!
//! Revision History
//! - 2026-12-24T21:25:19Z @AI(typewright-v1 0.2.0 Phase D step (b), on the owner's ruling "Typed throw of an Error (Recommended)"): NEW. The marker, spelled `Error`, its `message` read and its `Everywhere` reach (on the owner's ruling "Hand-typed, lib-checked (Recommended)").

/// The ES built-in `Error`.
#[derive(Debug)]
pub enum Error {}

impl crate::rust::seal::Seal for Error {}

impl crate::rust::ty::Ty for Error {
  fn spelling()
  -> std::result::Result<crate::rust::spelling::Spelling, crate::error::build_error::BuildError> {
    std::result::Result::Ok(crate::rust::spelling::Spelling::plain(
      crate::domain::ts_module::types::TsType::Named(
        crate::domain::ts_module::type_name::TypeName::new(
          crate::domain::js_literal::js_ident::JsIdent::new("Error")?,
        )?,
      ),
    ))
  }
}

impl crate::rust::non_null::NonNull for Error {}

#[diagnostic::do_not_recommend]
impl crate::rust::ambient::Ambient for Error {
  type Reach = crate::rust::everywhere::Everywhere;
}

impl<'s> crate::rust::ex::Ex<'s, Error> {
  /// `self.message`: the error's message, a `string` (lib.es5.d.ts's `Error.message`). The value reads what `self`
  /// reads.
  ///
  /// # Errors
  ///
  /// None for this fixed name; the member-name check's refusal is passed through.
  pub fn message(
    &self,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::ts_string::TsString>,
    crate::error::build_error::BuildError,
  > {
    self.read_member("message")
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn an_error_is_spelled_error_and_its_message_reads_the_member()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: the marker spells `Error` as a named type, and `message` of an `Error` value reads `.message` from it; the
    // printed TypeScript and JavaScript are the same bytes, and the audit projection annotates the two constants
    // `Error` and `string`.
    // Justification: lib.es5.d.ts names the type `Error` and its member `message: string`; any other spelling would
    // annotate a value as a type tsc does not have, and another member would read what the type does not declare.
    std::assert_eq!(
      <super::Error as crate::rust::ty::Ty>::ts_type(),
      std::option::Option::Some(crate::domain::ts_module::types::TsType::Named(
        crate::domain::ts_module::type_name::TypeName::new(
          crate::domain::js_literal::js_ident::JsIdent::new("Error")?
        )?
      ))
    );
    let program = crate::rust::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
      |b: &mut crate::rust::block::Block<
        '_,
        '_,
        crate::rust::ts_void::TsVoid,
        crate::rust::in_page::InPage,
      >| {
        let reason = b.string("late");
        let failure = b.new_error(&reason)?;
        let failure = b.constant("failure", &failure)?;
        let said = failure.message()?;
        b.constant("said", &said)?;
        std::result::Result::Ok(())
      },
    )?;
    let printed = "(function () {\n  const failure = new Error('late');\n  const said = failure.message;\n})();\n";
    std::assert_eq!(program.ts(), printed);
    std::assert_eq!(program.js(), printed);
    std::assert_eq!(
      crate::domain::compile_native::compile_native(program.module()).audit_ts(),
      "(function () {\n  const failure: Error = new Error('late');\n  const said: string = failure.message;\n})();\n"
    );
    std::result::Result::Ok(())
  }
}
