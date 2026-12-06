//! `render_prune`: what `prune` prints: one line per record and a count.
//!
//! A dry run says `would remove`; with `--yes` it says `removed`. The count line always says how many of how many.
//!
//! Revision History
//! - 2026-10-28T13:00:00Z @AI(typewright-v1 P14 phase 4): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The lines for `plan` out of `total` records; `done` says the removals were carried out.
pub fn render_prune(
  plan: &[(crate::key::Key, crate::prune_reason::PruneReason)],
  total: usize,
  done: bool,
) -> std::vec::Vec<std::string::String> {
  let verb = if done { "removed" } else { "would remove" };
  plan
    .iter()
    .map(|(key, reason)| {
      let why = match reason {
        crate::prune_reason::PruneReason::Unreadable(text) => {
          std::format!("cannot be believed ({text})")
        }
        crate::prune_reason::PruneReason::Old { days } => std::format!("{days} day(s) old"),
      };
      std::format!("{verb} {}: {why}", key.as_str())
    })
    .chain(std::iter::once(if done {
      std::format!("== prune: {} of {total} record(s) removed", plan.len())
    } else {
      std::format!(
        "== prune: {} of {total} record(s) would be removed (a dry run; pass --yes to remove them)",
        plan.len()
      )
    }))
    .collect()
}

#[cfg(test)]
mod tests {
  fn plan() -> std::vec::Vec<(crate::key::Key, crate::prune_reason::PruneReason)> {
    std::vec![
      (
        crate::key::Key::of(b"a"),
        crate::prune_reason::PruneReason::Old { days: 31 }
      ),
      (
        crate::key::Key::of(b"b"),
        crate::prune_reason::PruneReason::Unreadable("the check does not match".to_string())
      ),
    ]
  }

  #[test]
  fn a_dry_run_says_would_remove_and_how_to_do_it() {
    // Test: two planned removals out of 5 give two `would remove` lines (age and reason worded) and a count line
    // saying it is a dry run.
    // Justification: nothing is deleted by default, and the output must say so.
    let key_a = crate::key::Key::of(b"a");
    let key_b = crate::key::Key::of(b"b");
    std::assert_eq!(
      super::render_prune(&plan(), 5, false),
      [
        std::format!("would remove {}: 31 day(s) old", key_a.as_str()),
        std::format!(
          "would remove {}: cannot be believed (the check does not match)",
          key_b.as_str()
        ),
        "== prune: 2 of 5 record(s) would be removed (a dry run; pass --yes to remove them)"
          .to_string(),
      ]
    );
  }

  #[test]
  fn a_real_run_says_removed_and_nothing_to_remove_is_just_the_count() {
    // Test: with `done` the verb is `removed` and the count line has no dry-run text; an empty plan is only the count line.
    // Justification: the two outputs a person reads after `--yes` and after a clean ledger.
    let done = super::render_prune(&plan(), 5, true);
    std::assert!(
      done[0].starts_with("removed ") && done[2] == "== prune: 2 of 5 record(s) removed",
      "{done:?}"
    );
    std::assert_eq!(
      super::render_prune(&[], 7, false),
      ["== prune: 0 of 7 record(s) would be removed (a dry run; pass --yes to remove them)"]
    );
  }
}
