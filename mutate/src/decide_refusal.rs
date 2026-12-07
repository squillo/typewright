//! `decide_refusal`: what a judge run means for a mutant whose row DECLARES a refusal. A PURE function.
//!
//! A refusal is a type-level guarantee: the row says the Rust compiler rejects this mutant, with this error, in this
//! file. So, in order:
//! 1. the build failed (`DidNotCompile`) AND the log holds the declared code with its primary span in the declared
//!    file: `Refused`, counted with the kills, carrying the evidence (`Refusal::evidence`) its refusal record keeps;
//! 2. the build failed any other way: `RefusalUnmet`, an INVALID line (it tested nothing, and the guarantee the row
//!    names was not what stopped it);
//! 3. the mutant COMPILED and the tests killed it, or passed: `RefusalUnmet`, a STALE REFUSAL, also INVALID, so the
//!    gate fails. This is stricter than a stale EXPECTED note on a kill (reported, not failed) on purpose: that note
//!    claimed a weakness and the kill is good news, while a refusal claims a guarantee, and a mutant that compiles is
//!    proof the guarantee is gone, whatever a test then does. The row must be rewritten (its note dropped, so the
//!    kill counts as a kill, or the guarantee restored);
//! 4. a crash stays `Crashed`: it was not measured (a time-out may have stopped the build itself).
//!
//! It builds no presentation text beyond the reason: a stale refusal's killing tests are carried as names, and
//! `render_row` prints them, so this verdict-path module never reaches a presentation module (`INSTRUMENT_EXCLUDED`).
//!
//! Revision History
//! - 2026-12-07T13:16:20Z @AI(typewright-v1 REFUSED verdict, on the owner's ruling "REFUSED verdict (Recommended)"): NEW.
//! - 2026-12-07T17:26:00Z @AI(typewright-v1 REFUSED record, on the owner's ruling "Add refusal record (Recommended)"): a refusal carries its evidence (`Refusal::evidence`, the digest of the matched compiler line pair) for the refusal record.

/// The verdict for a mutant whose judge run was classified as `judged`, with build log `log`, whose row declares
/// `refusal`.
pub fn decide_refusal(
  judged: crate::judged::Judged,
  refusal: &crate::refusal::Refusal,
  log: &str,
) -> crate::verdict::Verdict {
  let declared = refusal.text();
  match judged {
    crate::judged::Judged::DidNotCompile => match refusal.evidence(log) {
      std::option::Option::Some(evidence) => crate::verdict::Verdict::Refused {
        code: refusal.code.clone(),
        file: refusal.file.clone(),
        evidence,
      },
      std::option::Option::None => crate::verdict::Verdict::RefusalUnmet {
        reason: std::format!(
          "did not compile, but not with {} at {} as `{declared}` says (it tested nothing)",
          refusal.code,
          refusal.file
        ),
        tests: std::vec::Vec::new(),
      },
    },
    crate::judged::Judged::Failed { tests } => crate::verdict::Verdict::RefusalUnmet {
      reason: std::format!("compiled, so `{declared}` is a stale refusal; the tests killed it"),
      tests,
    },
    crate::judged::Judged::Passed => crate::verdict::Verdict::RefusalUnmet {
      reason: std::format!("compiled, so `{declared}` is a stale refusal; the tests passed"),
      tests: std::vec::Vec::new(),
    },
    crate::judged::Judged::Crashed { reason } => crate::verdict::Verdict::Crashed { reason },
  }
}

#[cfg(test)]
mod tests {
  type Judged = crate::judged::Judged;
  type Verdict = crate::verdict::Verdict;

  fn refusal() -> crate::refusal::Refusal {
    crate::refusal::Refusal {
      code: "E0599".to_string(),
      file: "src/a.rs".to_string(),
    }
  }

  const MATCHING: &str = "error[E0599]: no method named `x`\n  --> src/a.rs:3:9\n";

  #[test]
  fn a_build_that_fails_with_the_declared_code_in_the_declared_file_is_refused() {
    // Test: DidNotCompile with a log holding `error[E0599]` whose primary span is `src/a.rs` is Refused with that
    // code and file, carrying the digest of the matched line pair (the whole two-line log here) as its evidence.
    // Justification: this is the one way a compile failure counts as a kill.
    std::assert_eq!(
      super::decide_refusal(Judged::DidNotCompile, &refusal(), MATCHING),
      Verdict::Refused {
        code: "E0599".to_string(),
        file: "src/a.rs".to_string(),
        evidence: crate::key::Key::of(MATCHING.as_bytes())
      }
    );
  }

  #[test]
  fn a_build_that_fails_any_other_way_stays_invalid() {
    // Test: DidNotCompile with another code, another file, or no diagnostic at all is RefusalUnmet saying it did not
    // compile with the declared error.
    // Justification: a mutant that broke the build somewhere the row did not name proves nothing about the guarantee.
    for log in [
      "error[E0308]: mismatched types\n  --> src/a.rs:3:9\n",
      "error[E0599]: no method named `x`\n  --> src/b.rs:3:9\n",
      "error: could not compile `x`\n",
    ] {
      std::assert_eq!(
        super::decide_refusal(Judged::DidNotCompile, &refusal(), log),
        Verdict::RefusalUnmet {
          reason: "did not compile, but not with E0599 at src/a.rs as `refuses E0599 src/a.rs` says (it tested nothing)".to_string(),
          tests: std::vec::Vec::new()
        },
        "{log}"
      );
    }
  }

  #[test]
  fn a_declared_refusal_that_compiles_is_a_stale_refusal_whether_killed_or_not() {
    // Test: Failed (naming its tests) and Passed are each RefusalUnmet calling the declaration stale; the kill's
    // tests are named. A matching diagnostic in the log of a run that compiled changes nothing.
    // Justification: the strict rule. A compiled mutant means the guarantee is gone; a test kill must not hide that.
    std::assert_eq!(
      super::decide_refusal(
        Judged::Failed {
          tests: std::vec!["a::t".to_string()]
        },
        &refusal(),
        MATCHING
      ),
      Verdict::RefusalUnmet {
        reason: "compiled, so `refuses E0599 src/a.rs` is a stale refusal; the tests killed it"
          .to_string(),
        tests: std::vec!["a::t".to_string()]
      }
    );
    std::assert_eq!(
      super::decide_refusal(Judged::Passed, &refusal(), MATCHING),
      Verdict::RefusalUnmet {
        reason: "compiled, so `refuses E0599 src/a.rs` is a stale refusal; the tests passed"
          .to_string(),
        tests: std::vec::Vec::new()
      }
    );
  }

  #[test]
  fn a_crash_is_never_a_refusal() {
    // Test: Crashed stays Crashed with its reason, even with a matching diagnostic in the log.
    // Justification: an unmeasured run must not be counted with the kills.
    std::assert_eq!(
      super::decide_refusal(
        Judged::Crashed {
          reason: "r".to_string()
        },
        &refusal(),
        MATCHING
      ),
      Verdict::Crashed {
        reason: "r".to_string()
      }
    );
  }
}
