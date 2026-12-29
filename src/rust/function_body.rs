//! `FunctionBody<'s, T>`: the body of a forward function that reads its own `arguments`, which only `forward` takes.
//!
//! `Gap::void_function` and its siblings build one (the owner's rulings "Typed, function bodies only (Recommended)" and
//! "Void, 0-5 params (Recommended)"). Its statements may read the `arguments` handle the builder gave them, and
//! `arguments` names the function's own arguments object only inside a `function`: in an arrow it would name an
//! enclosing function's, and at a script's top level nothing. So a function body is no `Lambda`. `Gap::constant`
//! cannot hold it as a `const` arrow, and no arrow builder returns it. The one thing that takes it is `forward`, through
//! `ForwardDefinition`, which prints it as `function name(params): void { body }`.
//!
//! Revision History
//! - 2026-12-29T04:19:53Z @AI(typewright-v1 0.2.0 own arguments, on the owner's rulings "Typed, function bodies only (Recommended)" and "Void, 0-5 params (Recommended)"): created.

/// The body of a forward function of type `T` whose statements may read its own `arguments`.
#[must_use = "a function body does nothing until a forward's closure returns it"]
pub struct FunctionBody<'s, T: crate::rust::ty::Ty> {
  lambda: crate::rust::lambda::Lambda<'s, T>,
}

impl<'s, T: crate::rust::ty::Ty> FunctionBody<'s, T> {
  /// The body `lambda` builds, printed only as a `function` declaration's; only the `Gap` builders call this.
  pub(crate) fn of(lambda: crate::rust::lambda::Lambda<'s, T>) -> FunctionBody<'s, T> {
    FunctionBody { lambda }
  }
}

// Not offered in the help of a refused body: a closure that returns no body is told to return an arrow, and a function
// body is asked for by its builder's name, so the bodies the compiler lists stay the ones a gap's arrows give.
#[diagnostic::do_not_recommend]
impl<'s, T: crate::rust::forward_signature::ForwardSignature>
  crate::rust::forward_definition::ForwardDefinition<'s, T> for FunctionBody<'s, T>
{
  type Defined = crate::rust::var::Var<'s, T>;

  fn defined(
    self,
    function: crate::rust::var::Var<'s, T>,
  ) -> (
    crate::rust::lambda::Lambda<'s, T>,
    crate::rust::var::Var<'s, T>,
  ) {
    (self.lambda, function)
  }
}

#[cfg(test)]
mod tests {
  type Number = crate::rust::ts_number::TsNumber;
  type Void = crate::rust::ts_void::TsVoid;
  type Built =
    std::result::Result<crate::rust::program::Program, crate::error::build_error::BuildError>;

  /// A page script built by `build`.
  fn script<F>(build: F) -> Built
  where
    F: for<'s> FnOnce(
      &mut crate::rust::block::Block<'s, '_, Void, crate::rust::in_page::InPage>,
    ) -> std::result::Result<(), crate::error::build_error::BuildError>,
  {
    crate::rust::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
      build,
    )
  }

  /// The TypeScript projection of `built`.
  fn printed(
    built: Built,
  ) -> std::result::Result<std::string::String, crate::error::build_error::BuildError> {
    built.map(|module| {
      crate::domain::compile_native::compile_native(module.module())
        .ts()
        .to_owned()
    })
  }

  /// `const seen = arguments;`, the statement each body of the arity test writes.
  fn keep<'s, At: crate::rust::place::Place>(
    body: &mut crate::rust::block::Block<'s, '_, Void, At>,
    arguments: &crate::rust::var::Var<'s, crate::rust::es::i_arguments::IArguments>,
  ) -> std::result::Result<(), crate::error::build_error::BuildError> {
    body.constant("seen", arguments).map(std::mem::drop)
  }

  #[test]
  fn each_function_body_builder_prints_a_function_declaration_that_reads_its_own_arguments()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: a forward function of each arity, zero to five parameters, built by `void_function` to `void_function5`,
    // prints as `function name(params): void { … }` whose statement reads `arguments`, its parameters in order.
    // Justification: `arguments` names a function's own arguments object only in a `function`'s body; each builder
    // must hand its body a handle printed by that name and give a body that `forward` prints as a declaration.
    let ts = printed(script(|b| {
      b.forward::<crate::rust::fn0::Fn0<Void>, _>("none", |gap, _| {
        gap.void_function(|body, arguments| keep(body, arguments))
      })?;
      b.forward::<crate::rust::fn1::Fn1<Number, Void>, _>("one", |gap, _| {
        gap.void_function1("a", |body, _, arguments| keep(body, arguments))
      })?;
      b.forward::<crate::rust::fn2::Fn2<Number, Number, Void>, _>("two", |gap, _| {
        gap.void_function2(["a", "b"], |body, _, _, arguments| keep(body, arguments))
      })?;
      b.forward::<crate::rust::fn3::Fn3<Number, Number, Number, Void>, _>("three", |gap, _| {
        gap.void_function3(["a", "b", "c"], |body, _, _, _, arguments| {
          keep(body, arguments)
        })
      })?;
      b.forward::<crate::rust::fn4::Fn4<Number, Number, Number, Number, Void>, _>(
        "four",
        |gap, _| {
          gap.void_function4(["a", "b", "c", "d"], |body, _, _, _, _, arguments| {
            keep(body, arguments)
          })
        },
      )?;
      b.forward::<crate::rust::fn5::Fn5<Number, Number, Number, Number, Number, Void>, _>(
        "five",
        |gap, _| {
          gap.void_function5(
            ["a", "b", "c", "d", "e"],
            |body, _, _, _, _, _, arguments| keep(body, arguments),
          )
        },
      )?;
      std::result::Result::Ok(())
    }))?;
    std::assert_eq!(
      ts,
      "(function () {\n  function none(): void {\n    const seen = arguments;\n  }\n  function one(a: number): void {\n    const seen = arguments;\n  }\n  function two(a: number, b: number): void {\n    const seen = arguments;\n  }\n  function three(a: number, b: number, c: number): void {\n    const seen = arguments;\n  }\n  function four(a: number, b: number, c: number, d: number): void {\n    const seen = arguments;\n  }\n  function five(a: number, b: number, c: number, d: number, e: number): void {\n    const seen = arguments;\n  }\n})();\n"
    );
    std::result::Result::Ok(())
  }

  #[test]
  fn an_arguments_handle_read_after_its_function_body_has_closed_is_refused() {
    // Test: the `arguments` handle a function body is given, kept past the body and read by a `const` at the script's
    // top level, is refused as `OutOfScope`, naming `arguments`.
    // Justification: at the top level `arguments` names no function's arguments object; the handle is declared in
    // the function's own frame so that a read anywhere else is refused, as a parameter's is.
    let built = printed(script(|b| {
      let mut kept = std::option::Option::None;
      b.forward::<crate::rust::fn0::Fn0<Void>, _>("hold", |gap, _| {
        gap.void_function(|_, arguments| {
          kept = std::option::Option::Some((**arguments).clone());
          std::result::Result::Ok(())
        })
      })?;
      if let std::option::Option::Some(late) = kept {
        b.constant("late", &late)?;
      }
      std::result::Result::Ok(())
    }));
    std::assert_eq!(
      built,
      std::result::Result::Err(crate::error::build_error::BuildError::OutOfScope {
        ident: std::string::String::from("arguments"),
      })
    );
  }
}
