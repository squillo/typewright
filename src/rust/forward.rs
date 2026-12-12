//! `ForwardFn<'s, T>`: a top-level function declared before its body, so arrows built earlier can call it (G20).
//!
//! A program whose functions call each other in a cycle (`dispatch` calls `ensurePort`, whose listener reaches
//! `reportInternalError`, which calls `dispatch`) cannot be written as `const f = arrow` in order: the first arrow
//! would read a name declared after it. `Block::forward::<FnN<..>>("name")` declares the name and gives a handle that
//! is the function's value, so an arrow built before the body can call it. `Block::define(handle, &arrow)` gives the
//! body and prints it, where it is called, as a hoisted declaration: `function name(params): R { body }`.
//!
//! The printed form is a function declaration, not `let name: T;` assigned once: this module's own choice, for three
//! reasons. A declaration is bound and initialized when the script's function body starts, before any of its statements
//! runs, so reading the name never throws a temporal-dead-zone `ReferenceError` and never calls `undefined`; it adds no
//! mutable binding (TypeScript refuses an assignment to a function, TS2630); and it needs no spelling of a function
//! type, which the `FnN` markers do not have. The body is the arrow's own: its parameters, its return annotation and
//! its statements; an expression body becomes `return value;`.
//!
//! What hoisting does not cover is the body's reads: a body that reads a `const` declared after the point where it is
//! first called would throw. So no top-level statement may run code while a forward function has no body. Between a
//! handle's `forward` and its `define`, every top-level statement must be a `const` holding an arrow, or another
//! `define`'s declaration, neither of which calls anything; anything else (a call, a listener's registration, a
//! `let`, an `if`) is refused when `define` runs, as `ForwardRunsEarly`. A call can then happen only after the
//! body's `define`, and by then every declaration the body reads, made before its `define`, has run. A top-level
//! statement written after `define` reaches the function through its handle and is unrestricted.
//!
//! Exactly once: `define` takes the handle by value and gives back the defined function as a `Var`, so a second
//! `define` of the same handle is a use of a moved value, a compile error (`tests/ui/typed/forward_defined_twice.rs`).
//! A handle never defined is refused when the script is built (`ForwardUndefined`). Both are at the script's top level
//! only (`ForwardNotTopLevel`), where a function declaration is a statement of the script's own function body.
//!
//! Revision History
//! - 2026-12-10T13:41:20Z @AI(typewright-v1 G20-G21 for the STC content script, on the owner's word "CODE EVERYTHING WE CAN!"): NEW. `ForwardFn`, its `Deref` to the function's value, and `Block::forward`; `define`, `function_of` and `runs_no_code` in `forward/`.

/// A top-level function declared before its body: its value, callable from arrows built before `Block::define`.
pub struct ForwardFn<'s, T: crate::rust::forward_signature::ForwardSignature> {
  function: crate::rust::var::Var<'s, T>,
  name: crate::domain::js_literal::js_ident::JsIdent,
  id: crate::rust::decl_id::DeclId,
  start: usize,
}

impl<'s, T: crate::rust::forward_signature::ForwardSignature> std::ops::Deref for ForwardFn<'s, T> {
  type Target = crate::rust::ex::Ex<'s, T>;

  fn deref(&self) -> &crate::rust::ex::Ex<'s, T> {
    &self.function
  }
}

impl<'s, 'b, R: crate::rust::ty::Ty, At: crate::rust::place::Place>
  crate::rust::block::Block<'s, 'b, R, At>
{
  /// Declares the top-level function `name` of type `T`, whose body `Block::define` gives later, and returns its
  /// handle. The handle is the function's value: an arrow built before the body may call it. Nothing is printed until
  /// `define`.
  ///
  /// ```
  /// type Count = typewright::rust::fn1::Fn1<
  ///   typewright::rust::ts_number::TsNumber,
  ///   typewright::rust::ts_number::TsNumber,
  /// >;
  /// let module = typewright::rust::script::Script::iife(
  ///   typewright::domain::artifact::script_kind::ScriptKind::Classic,
  ///   typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
  ///   |b| {
  ///     let down = b.forward::<Count>("down")?;
  ///     let body = b.arrow1("depth", |b, depth| {
  ///       let zero = b.number(0.0);
  ///       let next = down.call1(&depth.plus_number(&b.number(-1.0)));
  ///       std::result::Result::Ok(depth.strict_eq(&zero).choose(&zero, &next))
  ///     })?;
  ///     let down = b.define(down, &body)?;
  ///     b.constant("landed", &down.call1(&b.number(3.0)))?;
  ///     std::result::Result::Ok(())
  ///   },
  /// )?;
  /// let artifact = typewright::domain::compile_native::compile_native(&module);
  /// std::assert_eq!(
  ///   artifact.ts(),
  ///   "(function () {\n  function down(depth: number): number {\n    return depth === 0 ? 0 : down(depth + -1);\n  }\n  const landed = down(3);\n})();\n"
  /// );
  /// # std::result::Result::Ok::<(), typewright::error::build_error::BuildError>(())
  /// ```
  ///
  /// # Errors
  ///
  /// `ForwardNotTopLevel` inside a function or an `if`; the identifier check's refusal for a name that is not an
  /// ASCII identifier (a function declaration's name is one); `Redeclared` when the name is already visible.
  pub fn forward<T: crate::rust::forward_signature::ForwardSignature>(
    &mut self,
    name: &str,
  ) -> std::result::Result<ForwardFn<'s, T>, crate::error::build_error::BuildError> {
    if !self.scope.at_top_level() {
      return std::result::Result::Err(crate::error::build_error::BuildError::ForwardNotTopLevel {
        ident: std::string::String::from(name),
      });
    }
    let function = crate::domain::js_literal::js_ident::JsIdent::new(name)?;
    let (declared, id) = self.scope.declare(name)?;
    self
      .scope
      .open_forward(crate::rust::decl_ref::DeclRef::new(id, declared.clone()));
    std::result::Result::Ok(ForwardFn {
      function: crate::rust::var::Var::declared(declared, id),
      name: function,
      id,
      start: self.statements().len(),
    })
  }
}

// `Block::define`: the body of a forward function, printed as a hoisted declaration.
mod define;
// `function_of`: an arrow's parameters, annotation and body as a function declaration.
mod function_of;
// `runs_no_code`: whether a top-level statement can run no code when it is evaluated.
mod runs_no_code;

#[cfg(test)]
mod tests {
  type Number = crate::rust::ts_number::TsNumber;
  type Count = crate::rust::fn1::Fn1<Number, Number>;
  type Built = std::result::Result<
    crate::domain::ts_module::module::TsModule,
    crate::error::build_error::BuildError,
  >;

  /// A page script built by `build`.
  fn script<F>(build: F) -> Built
  where
    F: for<'s> FnOnce(
      &mut crate::rust::block::Block<
        's,
        '_,
        crate::rust::ts_void::TsVoid,
        crate::rust::in_page::InPage,
      >,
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
      crate::domain::compile_native::compile_native(&module)
        .ts()
        .to_owned()
    })
  }

  fn refusal(
    kind: fn(std::string::String) -> crate::error::build_error::BuildError,
    name: &str,
  ) -> std::result::Result<std::string::String, crate::error::build_error::BuildError> {
    std::result::Result::Err(kind(std::string::String::from(name)))
  }

  fn not_top_level(ident: std::string::String) -> crate::error::build_error::BuildError {
    crate::error::build_error::BuildError::ForwardNotTopLevel { ident }
  }

  fn runs_early(ident: std::string::String) -> crate::error::build_error::BuildError {
    crate::error::build_error::BuildError::ForwardRunsEarly { ident }
  }

  #[test]
  fn two_functions_that_call_each_other_print_as_declarations_where_each_is_defined()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: `even` calls `odd` before `odd` has a body, and `odd` calls the defined `even`; each prints as a
    // `function` declaration at its `define`, an expression body as `return value;`, and a call after both runs.
    // Justification: the handle must be callable before its body exists, and the declaration's hoisting is what makes
    // the earlier call sound; a body printed as `const` would be in its temporal dead zone when `even` ran first.
    let ts = printed(script(|b| {
      let even = b.forward::<Count>("even")?;
      let odd = b.forward::<Count>("odd")?;
      let even_body = b.arrow1("n", |b, n| {
        let zero = b.number(0.0);
        let one = b.number(1.0);
        std::result::Result::Ok(
          n.strict_eq(&zero)
            .choose(&one, &odd.call1(&n.plus_number(&b.number(-1.0)))),
        )
      })?;
      let even = b.define(even, &even_body)?;
      let odd_body = b.arrow1("n", |b, n| {
        let zero = b.number(0.0);
        std::result::Result::Ok(
          n.strict_eq(&zero)
            .choose(&zero, &even.call1(&n.plus_number(&b.number(-1.0)))),
        )
      })?;
      let odd = b.define(odd, &odd_body)?;
      b.constant("four", &even.call1(&b.number(4.0)))?;
      b.constant("three", &odd.call1(&b.number(3.0)))?;
      std::result::Result::Ok(())
    }))?;
    std::assert_eq!(
      ts,
      "(function () {\n  function even(n: number): number {\n    return n === 0 ? 1 : odd(n + -1);\n  }\n  function odd(n: number): number {\n    return n === 0 ? 0 : even(n + -1);\n  }\n  const four = even(4);\n  const three = odd(3);\n})();\n"
    );
    std::result::Result::Ok(())
  }

  #[test]
  fn every_arrow_kind_becomes_a_declaration_with_its_own_body_and_annotation()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: a void arrow, a value arrow with a statement, an async value arrow and an async arrow with a statement each
    // print as a declaration with the arrow's parameters, return annotation and body, `async` where the arrow was.
    // Justification: `define` converts the arrow the block built; losing `async` would return a number where the
    // signature promises a promise, and dropping the statements or the `return` would change what the body does.
    type Pending = crate::rust::promise::Promise<Number>;
    let ts = printed(script(|b| {
      let quiet = b.forward::<crate::rust::fn0::Fn0<crate::rust::ts_void::TsVoid>>("quiet")?;
      let body = b.void_arrow(|b| {
        b.constant("inside", &b.number(1.0))?;
        std::result::Result::Ok(())
      })?;
      b.define(quiet, &body)?;
      let twice = b.forward::<Count>("twice")?;
      let body = b.arrow1("n", |b, n| {
        let kept = b.constant("kept", &n.plus_number(n))?;
        std::result::Result::Ok((*kept).clone())
      })?;
      b.define(twice, &body)?;
      let later = b.forward::<crate::rust::fn0::Fn0<Pending>>("later")?;
      let body = b.async_arrow(|inner| std::result::Result::Ok(inner.body().number(7.0)))?;
      b.define(later, &body)?;
      let awaited = b.forward::<crate::rust::fn1::Fn1<Pending, Pending>>("awaited")?;
      let body = b.async_arrow1::<Pending, _, _>("job", |inner, job| {
        let value = inner.await_const("value", job)?;
        std::result::Result::Ok((*value).clone())
      })?;
      b.define(awaited, &body)?;
      std::result::Result::Ok(())
    }))?;
    std::assert_eq!(
      ts,
      "(function () {\n  function quiet(): void {\n    const inside = 1;\n  }\n  function twice(n: number): number {\n    const kept = n + n;\n    return kept;\n  }\n  async function later(): Promise< number> {\n    return 7;\n  }\n  async function awaited(job: Promise< number>): Promise< number> {\n    const value = await job;\n    return value;\n  }\n})();\n"
    );
    std::result::Result::Ok(())
  }

  #[test]
  fn a_handle_never_defined_is_refused_when_the_script_is_built() {
    // Test: a script that declares `lost` forward and never defines it is refused, naming it, even with no other
    // statement; one defined and one not names the one not defined.
    // Justification: a call of an undefined function is a `ReferenceError`; the declaration exists only once `define`
    // printed it.
    std::assert_eq!(
      printed(script(|b| {
        b.forward::<Count>("lost")?;
        std::result::Result::Ok(())
      })),
      refusal(
        |ident| crate::error::build_error::BuildError::ForwardUndefined { ident },
        "lost"
      )
    );
    std::assert_eq!(
      printed(script(|b| {
        let kept = b.forward::<Count>("kept")?;
        b.forward::<Count>("lost")?;
        let body = b.arrow1("n", |_, n| std::result::Result::Ok((**n).clone()))?;
        b.define(kept, &body)?;
        std::result::Result::Ok(())
      })),
      refusal(
        |ident| crate::error::build_error::BuildError::ForwardUndefined { ident },
        "lost"
      )
    );
  }

  #[test]
  fn a_forward_or_a_define_inside_a_function_or_an_if_is_refused() {
    // Test: `forward` inside an arrow's body or an `if` is refused, and so is a `define` inside an arrow's body of a
    // handle declared at the top level.
    // Justification: only the script's own function body holds the declaration where a call before its line still
    // finds it, and the window of statements `define` checks is the top level's.
    std::assert_eq!(
      printed(script(|b| {
        b.void_arrow(|inner| {
          inner.forward::<Count>("nested")?;
          std::result::Result::Ok(())
        })?;
        std::result::Result::Ok(())
      })),
      refusal(not_top_level, "nested")
    );
    std::assert_eq!(
      printed(script(|b| {
        let test = b.boolean(true);
        b.if_(&test, |inner| {
          inner.forward::<Count>("guarded")?;
          std::result::Result::Ok(())
        })
      })),
      refusal(not_top_level, "guarded")
    );
    std::assert_eq!(
      printed(script(|b| {
        let outer = b.forward::<Count>("outer")?;
        let body = b.arrow1("n", |_, n| std::result::Result::Ok((**n).clone()))?;
        b.void_arrow(move |inner| {
          inner.define(outer, &body)?;
          std::result::Result::Ok(())
        })?;
        std::result::Result::Ok(())
      })),
      refusal(not_top_level, "outer")
    );
  }

  #[test]
  fn a_body_that_is_not_an_arrow_is_refused() {
    // Test: defining a handle with a `const` that holds an arrow, which reads as a name, is refused, naming the
    // handle.
    // Justification: a declaration needs the parameters and the statements, which only an arrow literal carries; a
    // name would have to print as a call of another function.
    std::assert_eq!(
      printed(script(|b| {
        let named = b.forward::<Count>("named")?;
        let body = b.arrow1("n", |_, n| std::result::Result::Ok((**n).clone()))?;
        let held = b.constant("held", &body)?;
        b.define(named, &held)?;
        std::result::Result::Ok(())
      })),
      refusal(
        |ident| crate::error::build_error::BuildError::ForwardBody { ident },
        "named"
      )
    );
  }

  #[test]
  fn a_top_level_statement_that_could_run_code_before_the_body_exists_is_refused() {
    // Test: between `forward` and `define`, a call, an `if`, a `const` of a number and a `const` that calls an arrow
    // that calls the handle are each refused when `define` runs, naming the handle.
    // Justification: a call before the body's `define` could reach a body whose reads are not declared yet, and the
    // last case reaches the handle through another arrow, where no read of the handle shows in the statement.
    std::assert_eq!(
      printed(script(|b| {
        let early = b.forward::<Count>("early")?;
        b.run(&early.call1(&b.number(1.0)))?;
        let body = b.arrow1("n", |_, n| std::result::Result::Ok((**n).clone()))?;
        b.define(early, &body)?;
        std::result::Result::Ok(())
      })),
      refusal(runs_early, "early")
    );
    std::assert_eq!(
      printed(script(|b| {
        let early = b.forward::<Count>("early")?;
        let test = b.boolean(true);
        b.if_(&test, |_| std::result::Result::Ok(()))?;
        let body = b.arrow1("n", |_, n| std::result::Result::Ok((**n).clone()))?;
        b.define(early, &body)?;
        std::result::Result::Ok(())
      })),
      refusal(runs_early, "early")
    );
    std::assert_eq!(
      printed(script(|b| {
        let early = b.forward::<Count>("early")?;
        b.constant("limit", &b.number(3.0))?;
        let body = b.arrow1("n", |_, n| std::result::Result::Ok((**n).clone()))?;
        b.define(early, &body)?;
        std::result::Result::Ok(())
      })),
      refusal(runs_early, "early")
    );
    std::assert_eq!(
      printed(script(|b| {
        let early = b.forward::<Count>("early")?;
        let relay = b.arrow1("n", |_, n| std::result::Result::Ok(early.call1(n)))?;
        let relay = b.constant("relay", &relay)?;
        b.constant("ran", &relay.call1(&b.number(2.0)))?;
        let body = b.arrow1("n", |_, n| std::result::Result::Ok((**n).clone()))?;
        b.define(early, &body)?;
        std::result::Result::Ok(())
      })),
      refusal(runs_early, "early")
    );
  }

  #[test]
  fn arrows_and_other_definitions_may_stand_between_and_code_may_run_before_and_after()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: a call before `forward`, a `const` arrow of each kind and another handle's `define` between `forward` and
    // `define`, and a call after `define`, all build.
    // Justification: the refusal is the window's alone: an arrow or a declaration runs nothing when it is evaluated,
    // and before `forward` nothing can reach the function, while after `define` everything its body reads has run.
    let ts = printed(script(|b| {
      b.constant("before", &b.number(1.0))?;
      let main = b.forward::<Count>("main")?;
      let helper = b.forward::<Count>("helper")?;
      let relay = b.arrow1("n", |_, n| std::result::Result::Ok(main.call1(n)))?;
      b.constant("relay", &relay)?;
      let waiting = b.void_arrow(|_| std::result::Result::Ok(()))?;
      b.constant("waiting", &waiting)?;
      let later = b.async_arrow(|inner| std::result::Result::Ok(inner.body().number(2.0)))?;
      b.constant("later", &later)?;
      let blocked =
        b.async_arrow1::<crate::rust::promise::Promise<Number>, _, _>("job", |inner, job| {
          let value = inner.await_const("value", job)?;
          std::result::Result::Ok((*value).clone())
        })?;
      b.constant("blocked", &blocked)?;
      let body = b.arrow1("n", |_, n| std::result::Result::Ok(main.call1(n)))?;
      let helper = b.define(helper, &body)?;
      let body = b.arrow1("n", |_, n| std::result::Result::Ok((**n).clone()))?;
      let main = b.define(main, &body)?;
      b.constant("after", &helper.call1(&main.call1(&b.number(5.0))))?;
      std::result::Result::Ok(())
    }))?;
    std::assert!(ts.contains("  const after = helper(main(5));\n"), "{ts}");
    std::result::Result::Ok(())
  }

  #[test]
  fn a_forward_name_is_declared_once_and_checked_as_a_function_name() {
    // Test: a forward named as an existing constant is `Redeclared`, a constant named as a forward is too, and a name
    // that is no ASCII identifier is the identifier check's refusal.
    // Justification: the declaration and the handle print one name, which must name nothing else in the script.
    std::assert_eq!(
      printed(script(|b| {
        b.constant("taken", &b.number(1.0))?;
        b.forward::<Count>("taken")?;
        std::result::Result::Ok(())
      })),
      refusal(
        |ident| crate::error::build_error::BuildError::Redeclared { ident },
        "taken"
      )
    );
    std::assert_eq!(
      printed(script(|b| {
        let taken = b.forward::<Count>("taken")?;
        let body = b.arrow1("n", |_, n| std::result::Result::Ok((**n).clone()))?;
        b.define(taken, &body)?;
        b.constant("taken", &b.number(1.0))?;
        std::result::Result::Ok(())
      })),
      refusal(
        |ident| crate::error::build_error::BuildError::Redeclared { ident },
        "taken"
      )
    );
    std::assert!(std::matches!(
      printed(script(|b| {
        b.forward::<Count>("not a name")?;
        std::result::Result::Ok(())
      })),
      std::result::Result::Err(crate::error::build_error::BuildError::Ident(_))
    ));
  }
}
