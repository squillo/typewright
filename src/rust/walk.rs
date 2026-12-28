//! `Block::walk`: visit each item of a list, `for (const item of list) { … }`.
//!
//! Revision History
//! - 2026-12-01T18:26:27Z @AI(typewright-v1 tour gap G9, on the owner's rulings "Typed list recursion (Recommended)" and "Arm ends the step (Recommended)"): NEW.
//! - 2026-12-03T20:33:56Z @AI(typewright-v1 G8, on the owner's ruling "Refuse an all-null array (Recommended)"): Check the numeric guard and array construction contract.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-24T17:58:30Z @AI(typewright-v1 0.2.0 Phase D door, on the owner's ruling "Opaque output (Recommended)"): a `Script` constructor returns a `Program`, so this file reads one (a test that still needs the body model reads it through the transitional `module()`).
//! - 2026-12-24T21:24:47Z @AI(typewright-v1 0.2.0 Phase D step (b), on the owner's ruling "Typed throw of an Error (Recommended)"): a body that ends in `Block::throw_error` is refused with `BuildError::AfterThrow` once it returns, since its step follows the throw (a throw in a walk body goes in an `if_`); the doc says so; a test, appended last, of a throw in a body, in an arm and in an `if_`. No printed byte of an existing program changes.

impl<'s, 'b, R: crate::rust::ty::Ty, At: crate::rust::place::Place>
  crate::rust::block::Block<'s, 'b, R, At>
{
  /// `for (const item of list) { body }`: visits each item of `list`, in order (the owner's ruling "Typed list recursion
  /// (Recommended)"). The list's marker must be `Iterable`: an array, a readonly array, and with `dom-core` a
  /// `NodeListOf` or an `HTMLCollectionOf`; a string, iterable in JavaScript, is not offered. The body gets each item
  /// as a `Var` of the list's `Item` type, bound by a `const` with no annotation (TypeScript allows none there) and
  /// named by `item`, which is checked as a parameter's name is (`BindingName`; `Redeclared` when the name is
  /// visible).
  ///
  /// The body is one step of a recursion over the list: a `WalkBody` that ends in a tail, `again()` (go on to the next
  /// item; it prints nothing at the end of the body) or `stop()` (prints `break;`), and whose `when` arms each end in
  /// their own. The body is higher-ranked over its walk's brand `'w`, so its tails are this walk's alone. It is not a
  /// function body: nothing in it prints `return`, since a `return;` there would leave the enclosing function, not
  /// the item. A body ends in its step, so a `throw` (`Block::throw_error`), which ends its block, is not its last
  /// statement: a body that throws at its own level is refused (`AfterThrow`), and a throw in a walk goes in an `if_`.
  ///
  /// The item and every constant the body declares are scoped to the body, so a read of one after the walk is
  /// `OutOfScope`. The list's reads must be in scope, checked before the body is built, and the body's reads from
  /// outside it are the statement's reads, as `if_`'s are, so they reach every frame around the walk. A walk does
  /// not leave the block, so every block offers it, a walk body among them.
  ///
  /// ```
  /// let program = typewright::rust::script::Script::iife(
  ///   typewright::rust::script_kind::ScriptKind::Classic,
  ///   typewright::rust::print_style::PrintStyle::SingleQuote,
  ///   |b| {
  ///     let draft = b.string("draft");
  ///     let done = b.string("done");
  ///     let states = b.array(&draft, &[&done])?;
  ///     let states = b.constant("states", &states)?;
  ///     b.walk(&states, "state", |b, state| {
  ///       b.when(&state.strict_eq(&done), |b| std::result::Result::Ok(b.stop()))?;
  ///       b.constant("open", state)?;
  ///       std::result::Result::Ok(b.again())
  ///     })
  ///   },
  /// )?;
  /// std::assert_eq!(
  ///   program.js(),
  ///   "(function () {\n  const states = ['draft', 'done'];\n  for (const state of states) {\n    if (state === 'done') {\n      break;\n    }\n    const open = state;\n  }\n})();\n"
  /// );
  /// # std::result::Result::Ok::<(), typewright::error::build_error::BuildError>(())
  /// ```
  pub fn walk<L, F>(
    &mut self,
    list: &crate::rust::ex::Ex<'s, L>,
    item: &(impl crate::rust::binding_name::BindingName + ?Sized),
    body: F,
  ) -> std::result::Result<(), crate::error::build_error::BuildError>
  where
    L: crate::rust::iterable::Iterable,
    F: for<'w> FnOnce(
      &mut crate::rust::walk_body::WalkBody<'s, '_, 'w, At>,
      &crate::rust::var::Var<'s, <L as crate::rust::iterable::Iterable>::Item>,
    ) -> std::result::Result<
      crate::rust::step::Step<'w>,
      crate::error::build_error::BuildError,
    >,
  {
    self.scope.check(list.refs())?;
    let ((name, stmts), free) = self.framed(|me| {
      let (name, id) = me.scope.declare(item)?;
      let handle = crate::rust::var::Var::declared(name.clone(), id);
      let mut inner =
        crate::rust::walk_body::WalkBody::open(me.child::<crate::rust::in_walk::InWalk>());
      let tail = body(&mut inner, &handle)?;
      inner.check_open()?;
      let mut stmts = inner.into_stmts();
      stmts.extend(tail.at_body_end());
      std::result::Result::Ok((name, stmts))
    })?;
    let mut refs = list.refs().to_vec();
    refs.extend(free);
    self.push(
      crate::domain::ts_module::stmt::Stmt::ForOf {
        item: name,
        iterable: list.expr().clone(),
        body: stmts,
      },
      &refs,
    )
  }
}

#[cfg(test)]
mod tests {
  type Block<'s, 'b> =
    crate::rust::block::Block<'s, 'b, crate::rust::ts_void::TsVoid, crate::rust::in_page::InPage>;

  /// The script `build` writes, in the classic IIFE.
  fn script<F>(
    build: F,
  ) -> std::result::Result<crate::rust::program::Program, crate::error::build_error::BuildError>
  where
    F: for<'s> FnOnce(
      &mut Block<'s, '_>,
    ) -> std::result::Result<(), crate::error::build_error::BuildError>,
  {
    crate::rust::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
      build,
    )
  }

  /// The script's JavaScript, after checking that its TypeScript is the same bytes (it holds no annotation).
  fn printed(module: &crate::domain::ts_module::module::TsModule) -> std::string::String {
    let artifact = crate::domain::compile_native::compile_native(module);
    std::assert_eq!(artifact.ts(), artifact.js());
    std::string::String::from(artifact.js())
  }

  /// A script whose `if` body declares `x`, builds an arrow whose body is `body` (given `x`), and declares the arrow
  /// again after the `if` closed: refused as `OutOfScope` naming `x` exactly when the arrow reads `x`.
  fn kept_arrow<F>(
    body: F,
  ) -> std::result::Result<crate::rust::program::Program, crate::error::build_error::BuildError>
  where
    F: for<'s, 'b> FnOnce(
      &mut Block<'s, 'b>,
      &crate::rust::var::Var<'s, crate::rust::ts_string::TsString>,
    ) -> std::result::Result<(), crate::error::build_error::BuildError>,
  {
    script(|b| {
      let yes = b.boolean(true);
      let mut escaped = std::option::Option::None;
      b.if_(&yes, |h| {
        let text = h.string("x");
        let x = h.constant("x", &text)?;
        escaped = std::option::Option::Some(
          h.void_arrow1::<crate::rust::ts_number::TsNumber, _>("n", |inner, _n| body(inner, &x))?,
        );
        std::result::Result::Ok(())
      })?;
      match escaped {
        std::option::Option::Some(arrow) => {
          b.constant("late", &arrow)?;
          std::result::Result::Ok(())
        }
        std::option::Option::None => std::result::Result::Ok(()),
      }
    })
  }

  fn out_of_scope(
    ident: &str,
  ) -> std::result::Result<crate::rust::program::Program, crate::error::build_error::BuildError> {
    std::result::Result::Err(crate::error::build_error::BuildError::OutOfScope {
      ident: std::string::String::from(ident),
    })
  }

  #[test]
  fn a_walk_prints_for_of_and_a_body_ends_in_nothing_or_break()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: a walk whose body ends in `again()` prints `for (const letter of letters) { … }` with nothing after the
    // body's statements; one whose body ends in `stop()` prints `break;` last; and the item's name is free again after
    // its walk, so the root declares `letter` afterwards.
    // Justification: the body's end is where the loop goes on anyway, so `again()` prints nothing there, and `stop()`
    // is the one tail that leaves the list; the item is scoped to the body, so it holds no name after it.
    let module = script(|b| {
      let a = b.string("a");
      let z = b.string("z");
      let letters = b.array(&a, &[&z])?;
      let letters = b.constant("letters", &letters)?;
      b.walk(&letters, "letter", |b, letter| {
        b.constant("seen", letter)?;
        std::result::Result::Ok(b.again())
      })?;
      b.walk(&letters, "first", |b, first| {
        b.constant("chosen", first)?;
        std::result::Result::Ok(b.stop())
      })?;
      b.constant("letter", &a)?;
      std::result::Result::Ok(())
    })?;
    std::assert_eq!(
      printed(module.module()),
      "(function () {\n  const letters = ['a', 'z'];\n  for (const letter of letters) {\n    const seen = letter;\n  }\n  for (const first of letters) {\n    const chosen = first;\n    break;\n  }\n  const letter = 'a';\n})();\n"
    );
    std::result::Result::Ok(())
  }

  #[test]
  fn an_arm_of_when_ends_in_continue_or_break_and_if_stays_usable()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: in a walk body, `when` whose arm ends in `again()` prints `if (test) { continue; }`, one whose arm declares
    // a constant and ends in `stop()` prints `if (test) { const last = letter; break; }`, with no `else`; an `if_` in
    // the same body prints a plain `if`; and the statements after them print in order.
    // Justification: an arm ends the visit in its own tail (the owner's ruling "Arm ends the step (Recommended)"), and
    // inside an arm `again()` must skip the rest of the body, which only `continue;` does; `if_` does not leave the
    // block, so a walk body keeps it.
    let module = script(|b| {
      let a = b.string("a");
      let m = b.string("m");
      let z = b.string("z");
      let letters = b.array(&a, &[&m, &z])?;
      let letters = b.constant("letters", &letters)?;
      b.walk(&letters, "letter", |b, letter| {
        b.when(&letter.strict_eq(&a), |b| {
          std::result::Result::Ok(b.again())
        })?;
        b.when(&letter.strict_eq(&z), |b| {
          b.constant("last", letter)?;
          std::result::Result::Ok(b.stop())
        })?;
        b.if_(&letter.strict_eq(&m), |inner| {
          inner.constant("middle", letter)?;
          std::result::Result::Ok(())
        })?;
        b.constant("other", letter)?;
        std::result::Result::Ok(b.again())
      })
    })?;
    std::assert_eq!(
      printed(module.module()),
      "(function () {\n  const letters = ['a', 'm', 'z'];\n  for (const letter of letters) {\n    if (letter === 'a') {\n      continue;\n    }\n    if (letter === 'z') {\n      const last = letter;\n      break;\n    }\n    if (letter === 'm') {\n      const middle = letter;\n    }\n    const other = letter;\n  }\n})();\n"
    );
    std::result::Result::Ok(())
  }

  #[test]
  fn when_nests_in_when_and_each_arm_ends_in_its_own_tail()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: an arm of `when` that holds another `when` prints the inner `if` with its `break;` inside the outer arm,
    // and the outer arm's own `continue;` after it.
    // Justification: an arm is a walk body of the same walk, so it offers `when` again and its tails are this walk's;
    // every path through the nested arms ends in exactly one tail.
    let module = script(|b| {
      let a = b.string("a");
      let z = b.string("z");
      let letters = b.array(&a, &[&z])?;
      let letters = b.constant("letters", &letters)?;
      b.walk(&letters, "letter", |b, letter| {
        b.when(&letter.strict_ne(&a), |b| {
          b.when(&letter.strict_eq(&z), |b| std::result::Result::Ok(b.stop()))?;
          std::result::Result::Ok(b.again())
        })?;
        std::result::Result::Ok(b.again())
      })
    })?;
    std::assert_eq!(
      printed(module.module()),
      "(function () {\n  const letters = ['a', 'z'];\n  for (const letter of letters) {\n    if (letter !== 'a') {\n      if (letter === 'z') {\n        break;\n      }\n      continue;\n    }\n  }\n})();\n"
    );
    std::result::Result::Ok(())
  }

  #[test]
  fn a_walk_nests_in_a_walk_and_each_tail_ends_its_own_loop()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: a walk over an array of arrays whose body walks each row prints the inner `for` inside the outer one; the
    // inner arm's `break;` is inside the inner loop and the outer body's `break;` after it.
    // Justification: a walk is a statement that does not leave the block, so a walk body offers it, and the inner
    // walk's item is the outer item's element type.
    let module = script(|b| {
      let a = b.string("a");
      let bee = b.string("b");
      let c = b.string("c");
      let first = b.array(&a, &[&bee])?;
      let second = b.array(&c, &[])?;
      let grid = b.array(&first, &[&second])?;
      let rows = b.constant("rows", &grid)?;
      b.walk(&rows, "row", |b, row| {
        b.walk(row, "cell", |b, cell| {
          b.when(&cell.strict_eq(&bee), |b| std::result::Result::Ok(b.stop()))?;
          std::result::Result::Ok(b.again())
        })?;
        std::result::Result::Ok(b.stop())
      })
    })?;
    std::assert_eq!(
      printed(module.module()),
      "(function () {\n  const rows = [['a', 'b'], ['c']];\n  for (const row of rows) {\n    for (const cell of row) {\n      if (cell === 'b') {\n        break;\n      }\n    }\n    break;\n  }\n})();\n"
    );
    std::result::Result::Ok(())
  }

  #[test]
  fn a_readonly_array_parameter_is_walked_inside_its_arrow()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: an arrow of one `readonly string[]` parameter whose body walks it prints the annotated parameter and the
    // loop in TypeScript, and both without the annotations in JavaScript.
    // Justification: a readonly array is iterable as an array is, and its items are its element type.
    let module = script(|b| {
      let visit = b.void_arrow1::<crate::rust::ts_readonly_array::TsReadonlyArray<
        crate::rust::ts_string::TsString,
      >, _>("names", |inner, names| {
        inner.walk(names, "name", |w, name| {
          w.constant("copy", name)?;
          std::result::Result::Ok(w.again())
        })
      })?;
      b.constant("visit", &visit)?;
      std::result::Result::Ok(())
    })?;
    let artifact = crate::domain::compile_native::compile_native(module.module());
    std::assert_eq!(
      artifact.ts(),
      "(function () {\n  const visit = (names: readonly string[]): void => {\n    for (const name of names) {\n      const copy = name;\n    }\n  };\n})();\n"
    );
    std::assert_eq!(
      artifact.js(),
      "(function () {\n  const visit = (names) => {\n    for (const name of names) {\n      const copy = name;\n    }\n  };\n})();\n"
    );
    std::result::Result::Ok(())
  }

  #[test]
  fn a_step_made_and_dropped_prints_nothing()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: `let _ = b.stop();` in a body and `let _ = arm.again();` in an arm, each followed by more, print neither
    // `break;` nor `continue;`: the only tails printed are the ones the arm and the body end in.
    // Justification: making a step pushes nothing; only the walk and `when` print the step they are given, so a
    // statement after a step that is not a tail is never dead code behind a `break;`.
    let module = script(|b| {
      let a = b.string("a");
      let z = b.string("z");
      let letters = b.array(&a, &[&z])?;
      let letters = b.constant("letters", &letters)?;
      b.walk(&letters, "letter", |b, letter| {
        let _ = b.stop();
        b.when(&letter.strict_eq(&z), |arm| {
          let _ = arm.again();
          arm.constant("last", letter)?;
          std::result::Result::Ok(arm.stop())
        })?;
        b.constant("after", letter)?;
        std::result::Result::Ok(b.again())
      })
    })?;
    std::assert_eq!(
      printed(module.module()),
      "(function () {\n  const letters = ['a', 'z'];\n  for (const letter of letters) {\n    if (letter === 'z') {\n      const last = letter;\n      break;\n    }\n    const after = letter;\n  }\n})();\n"
    );
    std::result::Result::Ok(())
  }

  #[test]
  fn the_item_and_a_body_constant_are_out_of_scope_after_the_walk() {
    // Test: the item's handle, kept and declared again after its walk, is refused as `OutOfScope` naming `letter`; a
    // constant the body declared, kept and run after the walk, is refused naming `copy`.
    // Justification: both are declared in the walk's frame, which closes with the walk, so neither can be read where
    // the name no longer exists.
    let kept_item = script(|b| {
      let a = b.string("a");
      let letters = b.array(&a, &[])?;
      let letters = b.constant("letters", &letters)?;
      let mut kept = std::option::Option::None;
      b.walk(&letters, "letter", |w, letter| {
        kept = std::option::Option::Some(letter.clone());
        std::result::Result::Ok(w.again())
      })?;
      match kept {
        std::option::Option::Some(letter) => {
          b.constant("late", &letter)?;
          std::result::Result::Ok(())
        }
        std::option::Option::None => std::result::Result::Ok(()),
      }
    });
    std::assert_eq!(kept_item, out_of_scope("letter"));
    let kept_constant = script(|b| {
      let a = b.string("a");
      let letters = b.array(&a, &[])?;
      let letters = b.constant("letters", &letters)?;
      let mut kept = std::option::Option::None;
      b.walk(&letters, "letter", |w, letter| {
        kept = std::option::Option::Some(w.constant("copy", letter)?);
        std::result::Result::Ok(w.again())
      })?;
      match kept {
        std::option::Option::Some(copy) => b.run(&copy),
        std::option::Option::None => std::result::Result::Ok(()),
      }
    });
    std::assert_eq!(kept_constant, out_of_scope("copy"));
  }

  #[test]
  fn the_reads_of_a_walk_reach_the_arrow_around_it() {
    // Test: an arrow kept past the `if` that declared `x` is refused as `OutOfScope` naming `x` when, inside it, a walk
    // reads `x` through its list, its body, an arm of `when`, the test of `when`, or a listener its body registers; an
    // arrow whose walk reads nothing of the `if` is accepted.
    // Justification: a walk's reads are its statement's reads, as `if_`'s and `void_arrow1`'s are, so every frame
    // around it sees them; an arrow that holds such a walk reads `x` as surely as one that reads it itself.
    let through_the_list = kept_arrow(|inner, x| {
      let list = inner.array(x, &[])?;
      inner.walk(&list, "item", |w, _item| std::result::Result::Ok(w.again()))
    });
    std::assert_eq!(through_the_list, out_of_scope("x"));
    let through_the_body = kept_arrow(|inner, x| {
      let one = inner.string("one");
      let list = inner.array(&one, &[])?;
      inner.walk(&list, "item", |w, _item| {
        w.run(x)?;
        std::result::Result::Ok(w.again())
      })
    });
    std::assert_eq!(through_the_body, out_of_scope("x"));
    let through_an_arm = kept_arrow(|inner, x| {
      let one = inner.string("one");
      let list = inner.array(&one, &[])?;
      inner.walk(&list, "item", |w, item| {
        w.when(&item.strict_eq(&one), |arm| {
          arm.run(x)?;
          std::result::Result::Ok(arm.stop())
        })?;
        std::result::Result::Ok(w.again())
      })
    });
    std::assert_eq!(through_an_arm, out_of_scope("x"));
    let through_a_test = kept_arrow(|inner, x| {
      let one = inner.string("one");
      let list = inner.array(&one, &[])?;
      inner.walk(&list, "item", |w, item| {
        w.when(&item.strict_eq(x), |arm| {
          std::result::Result::Ok(arm.stop())
        })?;
        std::result::Result::Ok(w.again())
      })
    });
    std::assert_eq!(through_a_test, out_of_scope("x"));
    let through_a_listener = kept_arrow(|inner, x| {
      let one = inner.string("one");
      let list = inner.array(&one, &[])?;
      inner.walk(&list, "item", |w, _item| {
        let document = w.document();
        w.add_event_listener(
          &document,
          crate::rust::click::Click,
          "ev",
          false,
          |listener, _ev| listener.run(x),
        )?;
        std::result::Result::Ok(w.again())
      })
    });
    std::assert_eq!(through_a_listener, out_of_scope("x"));
    let reading_nothing = kept_arrow(|inner, _x| {
      let one = inner.string("one");
      let list = inner.array(&one, &[])?;
      inner.walk(&list, "item", |w, item| {
        w.when(&item.strict_eq(&one), |arm| {
          std::result::Result::Ok(arm.stop())
        })?;
        std::result::Result::Ok(w.again())
      })
    });
    std::assert!(reading_nothing.is_ok(), "{reading_nothing:?}");
  }

  #[test]
  fn the_list_and_a_test_are_checked_before_the_body_is_built() {
    // Test: a walk over a list kept past the `if` that declared it, whose body would refuse a reserved word, is
    // refused as `OutOfScope` naming the list; a `when` whose test reads a value kept past its `if`, whose arm would
    // refuse a reserved word, is refused as `OutOfScope` naming the value.
    // Justification: as `if_` checks its test, the list and the test are checked before any body is built, so the
    // refusal names the read that is out of scope, not whatever the body would have refused.
    let kept_list = script(|b| {
      let yes = b.boolean(true);
      let mut kept = std::option::Option::None;
      b.if_(&yes, |h| {
        let a = h.string("a");
        let letters = h.array(&a, &[])?;
        kept = std::option::Option::Some(h.constant("letters", &letters)?);
        std::result::Result::Ok(())
      })?;
      match kept {
        std::option::Option::Some(letters) => b.walk(&letters, "letter", |w, letter| {
          w.constant("return", letter)?;
          std::result::Result::Ok(w.again())
        }),
        std::option::Option::None => std::result::Result::Ok(()),
      }
    });
    std::assert_eq!(kept_list, out_of_scope("letters"));
    let kept_test = script(|b| {
      let yes = b.boolean(true);
      let mut kept = std::option::Option::None;
      b.if_(&yes, |h| {
        let no = h.boolean(false);
        kept = std::option::Option::Some(h.constant("flag", &no)?);
        std::result::Result::Ok(())
      })?;
      let a = b.string("a");
      let letters = b.array(&a, &[])?;
      let letters = b.constant("letters", &letters)?;
      match kept {
        std::option::Option::Some(flag) => b.walk(&letters, "letter", |w, letter| {
          w.when(&flag, |arm| {
            arm.constant("return", letter)?;
            std::result::Result::Ok(arm.stop())
          })?;
          std::result::Result::Ok(w.again())
        }),
        std::option::Option::None => std::result::Result::Ok(()),
      }
    });
    std::assert_eq!(kept_test, out_of_scope("flag"));
  }

  #[test]
  fn an_item_name_is_checked_as_a_parameters_is_and_a_failed_body_closes_its_frame() {
    // Test: an item named as a visible declaration (`letters`) is `Redeclared`; an item named by a reserved word is
    // the identifier area's own refusal; after a body that refused, the item's name and the body's constant are free
    // again in the root.
    // Justification: the item is a binding like a parameter, checked by the same `BindingName` and scope rules, and
    // its frame closes even when its body refuses, so nothing it declared poisons a later declaration.
    let taken = script(|b| {
      let a = b.string("a");
      let letters = b.array(&a, &[])?;
      let letters = b.constant("letters", &letters)?;
      b.walk(&letters, "letters", |w, _item| {
        std::result::Result::Ok(w.again())
      })
    });
    std::assert_eq!(
      taken,
      std::result::Result::Err(crate::error::build_error::BuildError::Redeclared {
        ident: std::string::String::from("letters"),
      })
    );
    let reserved = script(|b| {
      let a = b.string("a");
      let letters = b.array(&a, &[])?;
      let letters = b.constant("letters", &letters)?;
      b.walk(&letters, "return", |w, _item| {
        std::result::Result::Ok(w.again())
      })
    });
    std::assert_eq!(
      reserved,
      std::result::Result::Err(crate::error::build_error::BuildError::Ident(
        crate::error::ident_error::IdentError::ReservedWord {
          ident: std::string::String::from("return"),
        }
      ))
    );
    let after_a_refusal = script(|b| {
      let a = b.string("a");
      let letters = b.array(&a, &[])?;
      let letters = b.constant("letters", &letters)?;
      let refused = b.walk(&letters, "letter", |w, letter| {
        w.constant("copy", letter)?;
        w.constant("copy", letter)?;
        std::result::Result::Ok(w.again())
      });
      std::assert!(refused.is_err(), "{refused:?}");
      b.constant("letter", &a)?;
      b.constant("copy", &a)?;
      std::result::Result::Ok(())
    });
    std::assert!(after_a_refusal.is_ok(), "{after_a_refusal:?}");
  }

  #[test]
  fn a_throw_ends_an_if_in_a_walk_and_a_body_or_arm_that_throws_is_refused()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: a throw in an `if_` of a walk body prints `if (letter === 'z') { throw new Error(letter); }` with the
    // body's step after the `if`; a body that throws at its own level is refused with `AfterThrow`, whether its step is
    // `again()` or `stop()`, and so is a `when` arm that throws.
    // Justification: a throw ends its block (the owner's ruling "Typed throw of an Error (Recommended)"), and a walk
    // body and a `when` arm each end in a step built after it, so nothing may follow the throw there; the `if_` is a
    // block of its own, which the throw ends.
    let module = script(|b| {
      let a = b.string("a");
      let z = b.string("z");
      let letters = b.array(&a, &[&z])?;
      let letters = b.constant("letters", &letters)?;
      b.walk(&letters, "letter", |b, letter| {
        b.if_(&letter.strict_eq(&z), |inner| inner.throw_error(letter))?;
        std::result::Result::Ok(b.again())
      })
    })?;
    std::assert_eq!(
      printed(module.module()),
      "(function () {\n  const letters = ['a', 'z'];\n  for (const letter of letters) {\n    if (letter === 'z') {\n      throw new Error(letter);\n    }\n  }\n})();\n"
    );
    for stop in [false, true] {
      let thrown = script(|b| {
        let a = b.string("a");
        let letters = b.array(&a, &[])?;
        let letters = b.constant("letters", &letters)?;
        b.walk(&letters, "letter", |b, letter| {
          b.throw_error(letter)?;
          std::result::Result::Ok(if stop { b.stop() } else { b.again() })
        })
      });
      std::assert_eq!(
        thrown.map(|program| std::string::String::from(program.js())),
        std::result::Result::Err(crate::error::build_error::BuildError::AfterThrow),
        "stop: {stop}"
      );
    }
    let in_an_arm = script(|b| {
      let a = b.string("a");
      let letters = b.array(&a, &[])?;
      let letters = b.constant("letters", &letters)?;
      b.walk(&letters, "letter", |b, letter| {
        b.when(&letter.strict_eq(&a), |arm| {
          arm.throw_error(letter)?;
          std::result::Result::Ok(arm.again())
        })?;
        std::result::Result::Ok(b.again())
      })
    });
    std::assert_eq!(
      in_an_arm.map(|program| std::string::String::from(program.js())),
      std::result::Result::Err(crate::error::build_error::BuildError::AfterThrow)
    );
    std::result::Result::Ok(())
  }
}
