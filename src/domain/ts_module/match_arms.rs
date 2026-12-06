//! The arms of a match. Construction closes every path to the next arm.
//!
//! Revision History
//! - 2026-11-28T20:39:28Z @AI(typewright-v1 iteration landing I4, on the owner's ruling "Replace with a match"): NEW.
//! - 2026-11-29T00:23:23Z @AI(typewright-v1 retiring Switch, on the owner's ruling "Retire it now (Recommended)"): the `Switch` arm of `reaches` is deleted (with row X728), and so are the three `Switch` checks of `loops_and_switches_consume_their_own_breaks`; its loop and nested-match checks stay.
//! - 2026-11-29T02:57:46Z @AI(typewright-v1 retiring Switch, on the owner's ruling "Retire it now (Recommended)"): a last test pins a nested match whose fallback finishes, the case only the deleted `Switch` checks covered (row X749 survived the VM judge without it).
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Ordered cases and an optional final fallback. Each body has its own scope.
#[derive(Debug, Clone, PartialEq)]
pub struct MatchArms<
  V: crate::domain::ts_module::vocabulary::Vocabulary = crate::domain::ts_module::page::Page,
> {
  cases: std::vec::Vec<crate::domain::ts_module::switch_case::SwitchCase<V>>,
  otherwise: std::option::Option<std::vec::Vec<crate::domain::ts_module::stmt::Stmt<V>>>,
}

impl<V: crate::domain::ts_module::vocabulary::Vocabulary> MatchArms<V> {
  /// Closes each arm with a break if control can reach the end of its body.
  pub fn new(
    mut cases: std::vec::Vec<crate::domain::ts_module::switch_case::SwitchCase<V>>,
    mut otherwise: std::option::Option<std::vec::Vec<crate::domain::ts_module::stmt::Stmt<V>>>,
  ) -> Self {
    for body in cases
      .iter_mut()
      .map(|case| &mut case.body)
      .chain(&mut otherwise)
    {
      if Self::reaches(body, true, false, false) {
        body.push(crate::domain::ts_module::stmt::Stmt::Break);
      } else if Self::reaches(body, true, false, true) {
        // Only an unmatched nested switch could reach a trailing break. TypeScript
        // can prove the cases exhaustive. Schedule the exit before running the body:
        // a return, throw or continue in finally still takes precedence over it.
        let arm = std::mem::take(body);
        body.push(crate::domain::ts_module::stmt::Stmt::Try {
          block: std::vec![crate::domain::ts_module::stmt::Stmt::Break],
          rest: crate::domain::ts_module::try_rest::TryRest::Finally(arm),
        });
      }
    }
    Self { cases, otherwise }
  }

  /// The tested arms, with the exit the printer writes.
  pub fn cases(&self) -> &[crate::domain::ts_module::switch_case::SwitchCase<V>] {
    &self.cases
  }

  /// The final fallback, with its exit, when present.
  pub fn otherwise(&self) -> std::option::Option<&[crate::domain::ts_module::stmt::Stmt<V>]> {
    self.otherwise.as_deref()
  }

  /// Whether a path through these statements reaches the requested exit. A break
  /// and the end of the sequence can lead to different places inside a loop or switch.
  fn reaches(
    body: &[crate::domain::ts_module::stmt::Stmt<V>],
    at_end: bool,
    on_break: bool,
    may_miss: bool,
  ) -> bool {
    body.iter().rfold(at_end, |next, stmt| match stmt {
      crate::domain::ts_module::stmt::Stmt::Return(_)
      | crate::domain::ts_module::stmt::Stmt::Throw(_)
      | crate::domain::ts_module::stmt::Stmt::Continue => false,
      crate::domain::ts_module::stmt::Stmt::Break => on_break,
      crate::domain::ts_module::stmt::Stmt::Block(inner) => {
        Self::reaches(inner, next, on_break, may_miss)
      }
      crate::domain::ts_module::stmt::Stmt::If {
        test,
        consequent,
        alternate,
      } => {
        let yes = || Self::reaches(consequent, next, on_break, may_miss);
        let no = || {
          Self::reaches(
            alternate.as_deref().unwrap_or_default(),
            next,
            on_break,
            may_miss,
          )
        };
        match test.bare() {
          crate::domain::ts_module::expr::Expr::Literal(
            crate::domain::ts_module::literal::Literal::Boolean(true),
          ) => yes(),
          crate::domain::ts_module::expr::Expr::Literal(
            crate::domain::ts_module::literal::Literal::Boolean(false),
          ) => no(),
          _ => yes() || no(),
        }
      }
      crate::domain::ts_module::stmt::Stmt::Try { block, rest } => {
        let finally = rest.finally().unwrap_or_default();
        let resumes = Self::reaches(finally, true, false, may_miss);
        (on_break && Self::reaches(finally, false, true, may_miss))
          || resumes
            && (Self::reaches(block, next, on_break, may_miss)
              || rest
                .catch()
                .is_some_and(|clause| Self::reaches(&clause.body, next, on_break, may_miss)))
      }
      crate::domain::ts_module::stmt::Stmt::While { test, body }
        if std::matches!(
          test.bare(),
          crate::domain::ts_module::expr::Expr::Literal(
            crate::domain::ts_module::literal::Literal::Boolean(true)
          )
        ) =>
      {
        next && Self::reaches(body, false, true, may_miss)
      }
      crate::domain::ts_module::stmt::Stmt::Match { arms, .. } => {
        next && Self::switch_completes(arms.cases(), arms.otherwise(), may_miss)
      }
      _ => next,
    })
  }

  /// Without a default, an unmatched value exits. Otherwise the final arm can
  /// finish normally, or a reachable break in any arm can leave the switch.
  fn switch_completes(
    cases: &[crate::domain::ts_module::switch_case::SwitchCase<V>],
    default: Option<&[crate::domain::ts_module::stmt::Stmt<V>]>,
    may_miss: bool,
  ) -> bool {
    let last = default.or_else(|| cases.last().map(|case| case.body.as_slice()));
    (may_miss && default.is_none())
      || last.is_none_or(|body| Self::reaches(body, true, true, may_miss))
      || cases
        .iter()
        .any(|case| Self::reaches(&case.body, false, true, may_miss))
  }
}

#[cfg(test)]
mod tests {
  type Stmt = crate::domain::ts_module::stmt::Stmt;
  type Expr = crate::domain::ts_module::expr::Expr;
  type Arms = super::MatchArms;

  /// Build a fallback arm and check whether construction appended a break.
  fn check(body: std::vec::Vec<Stmt>, needs_break: bool) {
    let mut expected = body.clone();
    if needs_break {
      expected.push(Stmt::Break);
    }
    let arms = Arms::new(std::vec![], Some(body));
    std::assert_eq!(arms.otherwise(), Some(expected.as_slice()));
  }

  #[test]
  fn a_break_is_added_only_on_a_path_past_the_body() {
    // Test: a trailing comment, a nested block, and one or both branches leaving.
    // Justification: comments and braces cannot turn an unconditional exit into fallthrough.
    let done = || Stmt::Return(None);
    let note = || Stmt::Comment(crate::domain::ts_module::comment::Comment::block("done"));
    check(
      std::vec![Stmt::Block(std::vec![done(), note()]), note()],
      false,
    );
    let branch = |test, yes, no| Stmt::If {
      test,
      consequent: yes,
      alternate: no,
    };
    let mode = || {
      Expr::ident(
        crate::domain::js_literal::js_ident::JsIdent::new("mode").expect("valid identifier"),
      )
    };
    check(
      std::vec![branch(
        mode(),
        std::vec![done()],
        Some(std::vec![Stmt::Continue])
      )],
      false,
    );
    check(std::vec![branch(mode(), std::vec![done()], None)], true);
    check(
      std::vec![branch(mode(), std::vec![], Some(std::vec![done()]))],
      true,
    );
    check(
      std::vec![branch(Expr::boolean(true), std::vec![done()], None)],
      false,
    );
    check(
      std::vec![branch(Expr::boolean(false), std::vec![done()], None)],
      true,
    );
  }

  #[test]
  fn loops_and_switches_consume_their_own_breaks() {
    // Test: only a reachable break ends an unconditional loop. A switch can also miss or finish its default.
    // Justification: an inner break reaches the next statement, while return or continue leaves the arm.
    let forever = |body| Stmt::While {
      test: Expr::boolean(true),
      body,
    };
    let done = || Stmt::Return(None);
    check(std::vec![forever(std::vec![])], false);
    check(std::vec![forever(std::vec![Stmt::Continue])], false);
    check(std::vec![forever(std::vec![done(), Stmt::Break])], false);
    check(std::vec![forever(std::vec![Stmt::Break])], true);
    let case = |body| crate::domain::ts_module::switch_case::SwitchCase {
      test: Expr::string("a"),
      body,
    };
    let nested = |body| Stmt::Match {
      subject: Expr::string("m"),
      arms: Arms::new(std::vec![case(body)], Some(std::vec![done()])),
    };
    check(std::vec![nested(std::vec![done()])], false);
    check(std::vec![nested(std::vec![])], true);
    check(std::vec![forever(std::vec![nested(std::vec![])])], false);
  }

  #[test]
  fn catch_and_finally_control_whether_the_arm_can_finish() {
    // Test: a catch can resume a thrown arm. A returning finally overrides even a loop break.
    // Justification: suppressing a reachable break falls through, and adding one after an exit is unreachable.
    type Rest = crate::domain::ts_module::try_rest::TryRest;
    let caught =
      |body| Rest::Catch(crate::domain::ts_module::try_rest::CatchClause { param: None, body });
    let guarded = |block, rest| Stmt::Try { block, rest };
    let fail = || Stmt::Throw(Expr::string("failed"));
    check(
      std::vec![guarded(std::vec![], Rest::Finally(std::vec![]))],
      true,
    );
    check(
      std::vec![guarded(std::vec![fail()], caught(std::vec![]))],
      true,
    );
    check(
      std::vec![guarded(std::vec![fail()], caught(std::vec![fail()]))],
      false,
    );
    check(
      std::vec![guarded(
        std::vec![Stmt::Return(None)],
        Rest::Finally(std::vec![])
      )],
      false,
    );
    check(
      std::vec![guarded(std::vec![], Rest::Finally(std::vec![fail()]))],
      false,
    );
    let forever = |body| Stmt::While {
      test: Expr::boolean(true),
      body,
    };
    check(
      std::vec![forever(std::vec![guarded(
        std::vec![Stmt::Break],
        Rest::Finally(std::vec![fail()])
      )])],
      false,
    );
    check(
      std::vec![forever(std::vec![guarded(
        std::vec![fail()],
        Rest::Finally(std::vec![Stmt::Break])
      )])],
      true,
    );
  }

  #[test]
  fn a_nested_switch_that_can_only_miss_runs_before_the_pending_exit() {
    // Test: schedule the outer break when the sole path past a nested choice is an unmatched value.
    // Justification: TypeScript may prove that path unreachable. JavaScript must still exit if the input misses.
    let nested = Stmt::Match {
      subject: Expr::string("value"),
      arms: Arms::new(
        std::vec![crate::domain::ts_module::switch_case::SwitchCase {
          test: Expr::string("value"),
          body: std::vec![Stmt::Return(None)],
        }],
        None,
      ),
    };
    let arms = Arms::new(
      std::vec![],
      Some(std::vec![Stmt::Block(std::vec![nested.clone()])]),
    );
    std::assert_eq!(
      arms.otherwise(),
      Some(
        [Stmt::Try {
          block: std::vec![Stmt::Break],
          rest: crate::domain::ts_module::try_rest::TryRest::Finally(std::vec![Stmt::Block(
            std::vec![nested]
          )]),
        }]
        .as_slice()
      )
    );
  }

  #[test]
  fn a_nested_match_whose_fallback_finishes_lets_its_arm_finish() {
    // Test: a nested match whose one case returns and whose fallback finishes can finish, so the outer arm gets
    // its break; a nested match with no cases and no fallback finishes too. With every arm leaving, it cannot.
    // Justification: the nested fallback gets its own break, which leaves only the nested match; a check that
    // looked only at the cases would let the outer arm fall into the next one.
    let done = || Stmt::Return(None);
    let case = |body| crate::domain::ts_module::switch_case::SwitchCase {
      test: Expr::string("a"),
      body,
    };
    let nested = |cases, fallback| Stmt::Match {
      subject: Expr::string("m"),
      arms: Arms::new(cases, fallback),
    };
    check(
      std::vec![nested(
        std::vec![case(std::vec![done()])],
        Some(std::vec![])
      )],
      true,
    );
    check(std::vec![nested(std::vec![], None)], true);
    check(
      std::vec![nested(
        std::vec![case(std::vec![done()])],
        Some(std::vec![done()])
      )],
      false,
    );
  }
}
