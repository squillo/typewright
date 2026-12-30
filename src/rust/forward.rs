//! `Block::forward`: a function declared before its body, so arrows built before the body can call it (G20).
//!
//! A program whose functions call each other in a cycle (`dispatch` calls `ensurePort`, whose listener reaches
//! `reportInternalError`, which calls `dispatch`) cannot be written as `const f = arrow` in order: the first arrow
//! would read a name declared after it. `Block::forward::<FnN<..>, _>("name", |gap, handle| body)` declares the name
//! and hands the closure its handle, the function's value, so an arrow the closure builds can call it; the closure
//! returns the body, and the function prints, where `forward` returns, as a hoisted declaration:
//! `function name(params): R { body }`. `Gap::forward` declares another function inside the gap, defined first.
//!
//! The printed form is a function declaration, not `let name: T;` assigned once: this module's own choice, for three
//! reasons. A declaration is bound and initialized when its block starts, before any of the block's statements runs, so
//! reading the name never throws a temporal-dead-zone `ReferenceError` and never calls `undefined`; it adds no mutable
//! binding (TypeScript refuses an assignment to a function, TS2630); and it needs no annotation of the function's
//! type, which a `let` would. The body is the arrow's own: its parameters, its return annotation and its statements;
//! an expression body becomes `return value;`.
//!
//! What hoisting does not cover is the body's reads: a body that reads a `const` declared after the point where it is
//! first called would throw. So no statement may run code while a forward function has no body, and the types say so:
//! between the declaration and the body, statements are written only through the `Gap` the closure is given, which
//! builds arrows, `const`s of arrows and other forward functions, none of which calls anything. A call can happen
//! only after `forward` returns, and by then every declaration the body reads, made before the body, has run.
//!
//! Exactly once is the types' too: the body is the closure's return value, a `Lambda` that only a gap's arrow builders
//! make or a `FunctionBody` that only its function body builders make, so a function never given a body, given one
//! twice or given one that is no arrow does not compile. Any block has `forward`, not only the script's top level: the
//! gap and the declaration print in the block that called it, and
//! a function declaration is block-scoped there (ES2015 and later, the projections' target), so the function is
//! callable after `forward` returns and, as any declaration of that block, not after the block ends (`OutOfScope`).
//! A classic script runs in sloppy mode, where a declaration in a block also gets a `var` binding in the enclosing
//! function (Annex B.3.3), assigned when the block runs; a module is strict and has none. That binding is inside the
//! script's own function, so it is no global, and the only read that could see it is one after the block, which is
//! refused; so the two modes run alike (`harness/tests/suite/vectors.rs`, the nested-forward vectors).
//!
//! A body built by `Gap::void_function` or a sibling may read the function's own `arguments`. Inside a `function`,
//! `arguments` always names that function's own, so a function declared inside another, whose body reads the outer
//! function's `arguments` (in its statements or in an arrow of them), is refused, `OuterArguments`: the read would
//! print as one of its own. An arrow of the outer body that reads it is not refused, since an arrow has no `arguments`
//! of its own, and neither is a `const` of an arrow in the inner function's gap, which prints in the outer body.
//!
//! Revision History
//! - 2026-12-10T13:41:20Z @AI(typewright-v1 G20-G21 for the STC content script, on the owner's word "CODE EVERYTHING WE CAN!"): NEW. `ForwardFn`, its `Deref` to the function's value, and `Block::forward`; `define`, `function_of` and `runs_no_code` in `forward/`.
//! - 2026-12-14T07:24:47Z @AI(typewright-v1 0.2.0 Phase C E, on the owner's ruling "Yes, all of Phase C (Recommended)"): `ForwardFn`, `Block::define` and `forward/` (`define`, `function_of`, `runs_no_code`) removed; `Block::forward` takes the body in the same call: its closure gets a `Gap` and the handle and returns the body, a `Lambda`, so a function never defined (`ForwardUndefined`), a body that is no arrow (`ForwardBody`) and code run before the body exists (`ForwardRunsEarly`) do not compile (tests/ui/typed/forward_*); and since a function declared in a nested block is block-scoped and called only after its declaration, `forward` is any block's, so `ForwardNotTopLevel` has nothing left to refuse; the module is private; the tests build through the closure; the refusal tests of the first three are ui pins now, the fourth's a test that a nested forward prints in its block.
//! - 2026-12-14T13:10:19Z @AI(typewright-v1 0.2.0 Phase C E, on the owner's ruling "Allow it, prove at run (Recommended)"): the module docs say why a forward in a nested block is safe in a sloppy classic script; a test, appended last, that a read of it after its block is `OutOfScope`.
//! - 2026-12-22T05:24:24Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Spell all (Recommended)"): the doc no longer says the `FnN` markers have no spelling: they are spelled `(a: A, …) => R`; a declaration needs no annotation of that type, which a `let` would. No code changed.
//! - 2026-12-24T17:58:30Z @AI(typewright-v1 0.2.0 Phase D door, on the owner's ruling "Opaque output (Recommended)"): a `Script` constructor returns a `Program`, so this file reads one (a test that still needs the body model reads it through the transitional `module()`).
//! - 2026-12-29T04:19:53Z @AI(typewright-v1 0.2.0 own arguments, on the owner's rulings "Typed, function bodies only (Recommended)" and "Void, 0-5 params (Recommended)"): `forward` refuses a body that reads an outer function's `arguments` (`OuterArguments`), and its documentation names `FunctionBody`; a test, appended last.
//! - 2026-12-30T02:15:50Z @AI(typewright-v1 0.2.0 Phase D step (b), on the owner's ruling "0 and 3-5 (Recommended)"): a test, appended last, of a gap's value arrows of no parameters and of three to five printed as declarations. No code changed.

impl<'s, 'b, R: crate::rust::ty::Ty, At: crate::rust::place::Place>
  crate::rust::block::Block<'s, 'b, R, At>
{
  /// Declares the function `name` of type `T` in this block and gives `body` a gap and the function's handle. The
  /// handle is the function's value, so an arrow the closure builds may call it; the closure returns the function's
  /// body, an arrow the gap built (a `Lambda`). Then the gap's statements print, and the body as a hoisted declaration,
  /// `function name(params): R { body }`, and `forward` returns the defined function.
  ///
  /// The body is the closure's to return, so a function declared and never given its body does not compile, and nor
  /// does a body that is no arrow (`Lambda` is made only by the gap's arrow builders). The gap builds no statement
  /// that runs code, so nothing can call the function before its body exists. Functions that call each other nest:
  /// `Gap::forward` declares the next one inside, and the innermost is defined, and printed, first. A closure that
  /// returns `(body, extra)` makes `forward` return `(function, extra)`, how a nested function is handed out.
  ///
  /// ```
  /// type Count = typewright::rust::fn1::Fn1<
  ///   typewright::rust::ts_number::TsNumber,
  ///   typewright::rust::ts_number::TsNumber,
  /// >;
  /// let program = typewright::rust::script::Script::iife(
  ///   typewright::rust::script_kind::ScriptKind::Classic,
  ///   typewright::rust::print_style::PrintStyle::SingleQuote,
  ///   |b| {
  ///     let down = b.forward::<Count, _>("down", |gap, down| {
  ///       gap.arrow1("depth", |b, depth| {
  ///         let zero = b.number(0.0);
  ///         let next = down.call1(&depth.plus_number(&b.number(-1.0)));
  ///         std::result::Result::Ok(depth.strict_eq(&zero).choose(&zero, &next))
  ///       })
  ///     })?;
  ///     b.constant("landed", &down.call1(&b.number(3.0)))?;
  ///     std::result::Result::Ok(())
  ///   },
  /// )?;
  /// std::assert_eq!(
  ///   program.ts(),
  ///   "(function () {\n  function down(depth: number): number {\n    return depth === 0 ? 0 : down(depth + -1);\n  }\n  const landed = down(3);\n})();\n"
  /// );
  /// # std::result::Result::Ok::<(), typewright::error::build_error::BuildError>(())
  /// ```
  ///
  /// # Errors
  ///
  /// The identifier check's refusal for a name that is not an ASCII identifier (a function declaration's name is
  /// one); `Redeclared` when the name is already visible; `OutOfScope` when the body reads a declaration whose scope
  /// has closed; `OuterArguments` when the body reads the `arguments` of a function this one is declared in;
  /// and what the closure refuses.
  pub fn forward<T, B>(
    &mut self,
    name: &str,
    body: impl FnOnce(
      &mut crate::rust::gap::Gap<'s, '_, At>,
      &crate::rust::var::Var<'s, T>,
    ) -> std::result::Result<B, crate::error::build_error::BuildError>,
  ) -> std::result::Result<B::Defined, crate::error::build_error::BuildError>
  where
    T: crate::rust::forward_signature::ForwardSignature,
    B: crate::rust::forward_definition::ForwardDefinition<'s, T>,
  {
    let function = crate::domain::js_literal::js_ident::JsIdent::new(name)?;
    let (declared, id) = self.scope.declare(name)?;
    let handle = crate::rust::var::Var::declared(declared, id);
    let mut gap = crate::rust::gap::Gap::open(self.child::<crate::rust::ts_void::TsVoid>());
    let built = body(&mut gap, &handle)?;
    for stmt in gap.into_stmts() {
      self.push(stmt, &[])?;
    }
    let (lambda, defined) = built.defined(handle);
    let refs = lambda.refs().to_vec();
    if refs.iter().any(|used| used.name().as_str() == "arguments") {
      return std::result::Result::Err(crate::error::build_error::BuildError::OuterArguments);
    }
    self.push(
      crate::domain::ts_module::stmt::Stmt::Function(lambda.declaration(function)),
      &refs,
    )?;
    std::result::Result::Ok(defined)
  }
}

#[cfg(test)]
mod tests {
  type Number = crate::rust::ts_number::TsNumber;
  type Count = crate::rust::fn1::Fn1<Number, Number>;
  type Built =
    std::result::Result<crate::rust::program::Program, crate::error::build_error::BuildError>;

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
      crate::domain::compile_native::compile_native(module.module())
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

  #[test]
  fn two_functions_that_call_each_other_print_as_declarations_where_each_is_defined()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: `even`, nested in `odd`'s gap, calls `odd` before `odd` has a body, and `odd` calls the defined `even`,
    // which its closure hands out; each prints as a `function` declaration where it is defined, the inner one first,
    // an expression body as `return value;`, and a call after both runs.
    // Justification: the handle must be callable before its body exists, and the declaration's hoisting is what makes
    // the earlier call sound; a body printed as `const` would be in its temporal dead zone when `even` ran first.
    let ts = printed(script(|b| {
      let (odd, even) = b.forward::<Count, _>("odd", |gap, odd| {
        let even = gap.forward::<Count, _>("even", |gap, _| {
          gap.arrow1("n", |b, n| {
            let zero = b.number(0.0);
            let one = b.number(1.0);
            std::result::Result::Ok(
              n.strict_eq(&zero)
                .choose(&one, &odd.call1(&n.plus_number(&b.number(-1.0)))),
            )
          })
        })?;
        let body = gap.arrow1("n", |b, n| {
          let zero = b.number(0.0);
          std::result::Result::Ok(
            n.strict_eq(&zero)
              .choose(&zero, &even.call1(&n.plus_number(&b.number(-1.0)))),
          )
        })?;
        std::result::Result::Ok((body, even))
      })?;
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
    // Justification: `forward` converts the arrow the gap built; losing `async` would return a number where the
    // signature promises a promise, and dropping the statements or the `return` would change what the body does.
    type Pending = crate::rust::promise::Promise<Number>;
    let ts = printed(script(|b| {
      b.forward::<crate::rust::fn0::Fn0<crate::rust::ts_void::TsVoid>, _>("quiet", |gap, _| {
        gap.void_arrow(|b| {
          b.constant("inside", &b.number(1.0))?;
          std::result::Result::Ok(())
        })
      })?;
      b.forward::<Count, _>("twice", |gap, _| {
        gap.arrow1("n", |b, n| {
          let kept = b.constant("kept", &n.plus_number(n))?;
          std::result::Result::Ok((*kept).clone())
        })
      })?;
      b.forward::<crate::rust::fn0::Fn0<Pending>, _>("later", |gap, _| {
        gap.async_arrow(|inner| std::result::Result::Ok(inner.body().number(7.0)))
      })?;
      b.forward::<crate::rust::fn1::Fn1<Pending, Pending>, _>("awaited", |gap, _| {
        gap.async_arrow1::<Pending, _, _>("job", |inner, job| {
          let value = inner.await_const("value", job)?;
          std::result::Result::Ok((*value).clone())
        })
      })?;
      std::result::Result::Ok(())
    }))?;
    std::assert_eq!(
      ts,
      "(function () {\n  function quiet(): void {\n    const inside = 1;\n  }\n  function twice(n: number): number {\n    const kept = n + n;\n    return kept;\n  }\n  async function later(): Promise< number> {\n    return 7;\n  }\n  async function awaited(job: Promise< number>): Promise< number> {\n    const value = await job;\n    return value;\n  }\n})();\n"
    );
    std::result::Result::Ok(())
  }

  #[test]
  fn arrows_and_other_definitions_may_stand_between_and_code_may_run_before_and_after()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: a call before `forward`; in the gaps, a `const` arrow of each kind and another function's `forward`; a call
    // after `forward`, of the outer function and of the inner one it handed out. The gaps' statements print, in order,
    // before the declaration of the function whose gap wrote them, and the inner declaration before the outer one.
    // Justification: an arrow or a declaration runs nothing when it is evaluated, before `forward` nothing can reach the
    // function, and after it everything its body reads has run; a gap's statements dropped, or printed after the
    // declaration, would change the program.
    let ts = printed(script(|b| {
      b.constant("before", &b.number(1.0))?;
      let (main, helper) = b.forward::<Count, _>("main", |gap, main| {
        let helper = gap.forward::<Count, _>("helper", |gap, _| {
          let relay = gap.arrow1("n", |_, n| std::result::Result::Ok(main.call1(n)))?;
          gap.constant("relay", &relay)?;
          let waiting = gap.void_arrow(|_| std::result::Result::Ok(()))?;
          gap.constant("waiting", &waiting)?;
          let later = gap.async_arrow(|inner| std::result::Result::Ok(inner.body().number(2.0)))?;
          gap.constant("later", &later)?;
          let blocked = gap.async_arrow1::<crate::rust::promise::Promise<Number>, _, _>(
            "job",
            |inner, job| {
              let value = inner.await_const("value", job)?;
              std::result::Result::Ok((*value).clone())
            },
          )?;
          gap.constant("blocked", &blocked)?;
          gap.arrow1("n", |_, n| std::result::Result::Ok(main.call1(n)))
        })?;
        let body = gap.arrow1("n", |_, n| std::result::Result::Ok((**n).clone()))?;
        std::result::Result::Ok((body, helper))
      })?;
      b.constant("after", &helper.call1(&main.call1(&b.number(5.0))))?;
      std::result::Result::Ok(())
    }))?;
    std::assert_eq!(
      ts,
      "(function () {\n  const before = 1;\n  const relay = (n: number): number => main(n);\n  const waiting = (): void => {};\n  const later = async (): Promise< number> => 2;\n  const blocked = async (job: Promise< number>): Promise< number> => {\n    const value = await job;\n    return value;\n  };\n  function helper(n: number): number {\n    return main(n);\n  }\n  function main(n: number): number {\n    return n;\n  }\n  const after = helper(main(5));\n})();\n"
    );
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
        b.forward::<Count, _>("taken", |gap, _| {
          gap.arrow1("n", |_, n| std::result::Result::Ok((**n).clone()))
        })?;
        std::result::Result::Ok(())
      })),
      refusal(
        |ident| crate::error::build_error::BuildError::Redeclared { ident },
        "taken"
      )
    );
    std::assert_eq!(
      printed(script(|b| {
        b.forward::<Count, _>("taken", |gap, _| {
          gap.arrow1("n", |_, n| std::result::Result::Ok((**n).clone()))
        })?;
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
        b.forward::<Count, _>("not a name", |gap, _| {
          gap.arrow1("n", |_, n| std::result::Result::Ok((**n).clone()))
        })?;
        std::result::Result::Ok(())
      })),
      std::result::Result::Err(crate::error::build_error::BuildError::Ident(_))
    ));
  }

  #[test]
  fn every_other_arrow_kind_of_a_gap_becomes_a_declaration()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: a gap's void arrows of one to five parameters, its value arrow of two and its async effect each print as a
    // declaration with the arrow's parameters, in order, its annotation and its body, `async` for the effect.
    // Justification: each gap builder is the block builder of the same kind, keeping the parts its declaration needs;
    // a parameter dropped or reordered, or an effect that is not `async`, would change the function's signature.
    type Text = crate::rust::ts_string::TsString;
    type Void = crate::rust::ts_void::TsVoid;
    let ts = printed(script(|b| {
      b.forward::<crate::rust::fn1::Fn1<Number, Void>, _>("one", |gap, _| {
        gap.void_arrow1::<Number, _>("a", |_, _| std::result::Result::Ok(()))
      })?;
      b.forward::<crate::rust::fn2::Fn2<Number, Text, Void>, _>("two", |gap, _| {
        gap.void_arrow2::<Number, Text, _>(["a", "b"], |_, _, _| std::result::Result::Ok(()))
      })?;
      b.forward::<crate::rust::fn3::Fn3<Number, Text, Number, Void>, _>("three", |gap, _| {
        gap.void_arrow3::<Number, Text, Number, _>(["a", "b", "c"], |_, _, _, _| {
          std::result::Result::Ok(())
        })
      })?;
      b.forward::<crate::rust::fn4::Fn4<Number, Text, Number, Text, Void>, _>("four", |gap, _| {
        gap.void_arrow4::<Number, Text, Number, Text, _>(["a", "b", "c", "d"], |_, _, _, _, _| {
          std::result::Result::Ok(())
        })
      })?;
      b.forward::<crate::rust::fn5::Fn5<Number, Text, Number, Text, Number, Void>, _>(
        "five",
        |gap, _| {
          gap.void_arrow5::<Number, Text, Number, Text, Number, _>(
            ["a", "b", "c", "d", "e"],
            |_, _, _, _, _, _| std::result::Result::Ok(()),
          )
        },
      )?;
      b.forward::<crate::rust::fn2::Fn2<Number, Text, Text>, _>("pair", |gap, _| {
        gap.arrow2::<Number, Text, Text, _>(["a", "b"], |_, _, text| {
          std::result::Result::Ok((**text).clone())
        })
      })?;
      b.forward::<crate::rust::fn0::Fn0<crate::rust::promise::Promise<Void>>, _>(
        "settle",
        |gap, _| {
          gap.async_void_arrow(|inner| {
            let block = inner.body();
            let one = block.number(1.0);
            block.constant("inside", &one)?;
            std::result::Result::Ok(())
          })
        },
      )?;
      std::result::Result::Ok(())
    }))?;
    std::assert_eq!(
      ts,
      "(function () {\n  function one(a: number): void {}\n  function two(a: number, b: string): void {}\n  function three(a: number, b: string, c: number): void {}\n  function four(a: number, b: string, c: number, d: string): void {}\n  function five(a: number, b: string, c: number, d: string, e: number): void {}\n  function pair(a: number, b: string): string {\n    return b;\n  }\n  async function settle(): Promise< void> {\n    const inside = 1;\n  }\n})();\n"
    );
    std::result::Result::Ok(())
  }

  #[test]
  fn a_forward_inside_an_if_or_a_function_prints_its_declaration_in_that_block()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: a forward inside an `if` and one inside an arrow's body print the gap's `const` and the declaration in that
    // block, after what the block wrote before them, and a call later in the block reaches the function; a forward of
    // the same name in a sibling block is no redeclaration.
    // Justification: a function declaration is block-scoped (ES2015 and later), hoisted to its block's start and called
    // there only after `forward` returns, when everything its body reads has run; printed anywhere else, or with its
    // gap after it, the call could reach a body whose reads do not exist yet.
    let ts = printed(script(|b| {
      let yes = b.boolean(true);
      b.if_(&yes, |b| {
        b.constant("first", &b.number(1.0))?;
        let down = b.forward::<Count, _>("down", |gap, down| {
          let step = gap.arrow1("n", |b, n| {
            std::result::Result::Ok(n.plus_number(&b.number(-1.0)))
          })?;
          let step = gap.constant("step", &step)?;
          gap.arrow1("n", |b, n| {
            let zero = b.number(0.0);
            std::result::Result::Ok(
              n.strict_eq(&zero)
                .choose(&zero, &down.call1(&step.call1(n))),
            )
          })
        })?;
        b.constant("landed", &down.call1(&b.number(2.0)))?;
        std::result::Result::Ok(())
      })?;
      let outer = b.void_arrow(|b| {
        let down = b.forward::<Count, _>("down", |gap, _| {
          gap.arrow1("n", |_, n| std::result::Result::Ok((**n).clone()))
        })?;
        b.constant("kept", &down.call1(&b.number(1.0)))?;
        std::result::Result::Ok(())
      })?;
      b.constant("outer", &outer)?;
      std::result::Result::Ok(())
    }))?;
    std::assert_eq!(
      ts,
      "(function () {\n  if (true) {\n    const first = 1;\n    const step = (n: number): number => n + -1;\n    function down(n: number): number {\n      return n === 0 ? 0 : down(step(n));\n    }\n    const landed = down(2);\n  }\n  const outer = (): void => {\n    function down(n: number): number {\n      return n;\n    }\n    const kept = down(1);\n  };\n})();\n"
    );
    std::result::Result::Ok(())
  }

  #[test]
  fn an_arrow_holding_a_forward_whose_body_reads_a_closed_scope_is_refused_where_it_is_used() {
    // Test: a forward inside a void arrow's body, whose body reads a `const` of an `if`, makes the arrow read it too, so
    // holding the arrow after the `if` has closed is `OutOfScope`, naming the `const`.
    // Justification: the declaration's reads are the enclosing arrow's reads; dropped, the arrow would be held where
    // the `const` no longer exists and throw a `ReferenceError` when it is called.
    std::assert_eq!(
      printed(script(|b| {
        let yes = b.boolean(true);
        let mut escaped = std::option::Option::None;
        b.if_(&yes, |h| {
          let inner = h.constant("inner", &h.number(1.0))?;
          escaped = std::option::Option::Some(h.void_arrow(|body| {
            body.forward::<Count, _>("late", |gap, _| {
              gap.arrow1("n", |_, _| std::result::Result::Ok((*inner).clone()))
            })?;
            std::result::Result::Ok(())
          })?);
          std::result::Result::Ok(())
        })?;
        match escaped {
          std::option::Option::Some(arrow) => {
            b.constant("held", &arrow)?;
            std::result::Result::Ok(())
          }
          std::option::Option::None => std::result::Result::Ok(()),
        }
      })),
      refusal(
        |ident| crate::error::build_error::BuildError::OutOfScope { ident },
        "inner"
      )
    );
  }

  #[test]
  fn a_forward_read_after_the_block_it_stands_in_has_closed_is_refused() {
    // Test: a forward declared in an `if` and called after the `if` is `OutOfScope`, naming the function.
    // Justification: in a classic script, sloppy mode gives a function declared in a block a `var` binding in the
    // enclosing function too (Annex B.3.3), which a module's strict mode does not; a read after the block is the only
    // place the two could differ, so the build refuses it, and the extra binding is never read.
    std::assert_eq!(
      printed(script(|b| {
        let yes = b.boolean(true);
        let mut kept = std::option::Option::None;
        b.if_(&yes, |h| {
          kept = std::option::Option::Some(h.forward::<Count, _>("down", |gap, _| {
            gap.arrow1("n", |_, n| std::result::Result::Ok((**n).clone()))
          })?);
          std::result::Result::Ok(())
        })?;
        match kept {
          std::option::Option::Some(down) => {
            b.constant("late", &down.call1(&b.number(1.0)))?;
            std::result::Result::Ok(())
          }
          std::option::Option::None => std::result::Result::Ok(()),
        }
      })),
      refusal(
        |ident| crate::error::build_error::BuildError::OutOfScope { ident },
        "down"
      )
    );
  }

  #[test]
  fn a_function_inside_another_that_reads_the_outer_arguments_is_refused_and_an_arrow_that_does_is_not()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: in `outer`'s function body, a function `inner` declared by `forward`, whose body reads `count` and the
    // outer `arguments`, is refused as `OuterArguments`, and so is one whose body reads it only in an arrow of its
    // statements; while a `const` arrow of the outer body that reads it, and a nested function reading its own
    // `arguments`, print.
    // Justification: inside `inner`, `arguments` names `inner`'s own arguments object, so the read would print as
    // one of its own and give the wrong values; an arrow has no `arguments` of its own, so in `outer`'s body it reads
    // `outer`'s.
    type Void = crate::rust::ts_void::TsVoid;
    type Effect = crate::rust::fn0::Fn0<Void>;
    let direct = printed(script(|b| {
      b.forward::<Effect, _>("outer", |gap, _| {
        gap.void_function(|body, arguments| {
          let count = body.constant("count", &body.number(1.0))?;
          body.forward::<Effect, _>("inner", |gap, _| {
            gap.void_arrow(|inner| {
              inner.constant("total", &count)?;
              inner.constant("seen", arguments)?;
              std::result::Result::Ok(())
            })
          })?;
          std::result::Result::Ok(())
        })
      })?;
      std::result::Result::Ok(())
    }));
    std::assert_eq!(
      direct,
      std::result::Result::Err(crate::error::build_error::BuildError::OuterArguments)
    );
    let in_an_arrow = printed(script(|b| {
      b.forward::<Effect, _>("outer", |gap, _| {
        gap.void_function(|body, arguments| {
          body.forward::<Effect, _>("inner", |gap, _| {
            gap.void_arrow(|inner| {
              let later = inner.void_arrow(|arrow| {
                arrow.constant("seen", arguments)?;
                std::result::Result::Ok(())
              })?;
              inner.constant("later", &later)?;
              std::result::Result::Ok(())
            })
          })?;
          std::result::Result::Ok(())
        })
      })?;
      std::result::Result::Ok(())
    }));
    std::assert_eq!(
      in_an_arrow,
      std::result::Result::Err(crate::error::build_error::BuildError::OuterArguments)
    );
    let accepted = printed(script(|b| {
      b.forward::<Effect, _>("outer", |gap, _| {
        gap.void_function(|body, arguments| {
          let later = body.void_arrow(|arrow| {
            arrow.constant("seen", arguments)?;
            std::result::Result::Ok(())
          })?;
          body.constant("later", &later)?;
          body.forward::<Effect, _>("inner", |gap, _| {
            gap.void_function(|inner, own| {
              inner.constant("mine", own)?;
              std::result::Result::Ok(())
            })
          })?;
          std::result::Result::Ok(())
        })
      })?;
      std::result::Result::Ok(())
    }))?;
    std::assert_eq!(
      accepted,
      "(function () {\n  function outer(): void {\n    const later = (): void => {\n      const seen = arguments;\n    };\n    function inner(): void {\n      const mine = arguments;\n    }\n  }\n})();\n"
    );
    std::result::Result::Ok(())
  }

  #[test]
  fn a_gaps_value_arrows_of_no_parameters_and_of_three_to_five_become_declarations()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: a gap's value arrows of no parameters and of three to five each print as a declaration with the arrow's
    // parameters, in order, annotated, the type of its value, and a body that returns it.
    // Justification: each gap builder is the block builder of the same name, keeping the parts its declaration needs
    // (the owner's ruling "0 and 3-5 (Recommended)"); a parameter dropped or reordered, or a value not returned, would
    // change the function's signature or its result.
    type Text = crate::rust::ts_string::TsString;
    let ts = printed(script(|b| {
      b.forward::<crate::rust::fn0::Fn0<Number>, _>("zero", |gap, _| {
        gap.arrow::<Number, _>(|inner| std::result::Result::Ok(inner.number(1.0)))
      })?;
      b.forward::<crate::rust::fn3::Fn3<Number, Text, Number, Text>, _>("three", |gap, _| {
        gap.arrow3::<Number, Text, Number, Text, _>(["a", "b", "c"], |_, _, b, _| {
          std::result::Result::Ok((**b).clone())
        })
      })?;
      b.forward::<crate::rust::fn4::Fn4<Number, Text, Number, Text, Number>, _>(
        "four",
        |gap, _| {
          gap.arrow4::<Number, Text, Number, Text, Number, _>(
            ["a", "b", "c", "d"],
            |_, _, _, c, _| std::result::Result::Ok((**c).clone()),
          )
        },
      )?;
      b.forward::<crate::rust::fn5::Fn5<Number, Text, Number, Text, Number, Text>, _>(
        "five",
        |gap, _| {
          gap.arrow5::<Number, Text, Number, Text, Number, Text, _>(
            ["a", "b", "c", "d", "e"],
            |_, _, _, _, d, _| std::result::Result::Ok((**d).clone()),
          )
        },
      )?;
      std::result::Result::Ok(())
    }))?;
    std::assert_eq!(
      ts,
      "(function () {\n  function zero(): number {\n    return 1;\n  }\n  function three(a: number, b: string, c: number): string {\n    return b;\n  }\n  function four(a: number, b: string, c: number, d: string): number {\n    return c;\n  }\n  function five(a: number, b: string, c: number, d: string, e: number): string {\n    return d;\n  }\n})();\n"
    );
    std::result::Result::Ok(())
  }
}
