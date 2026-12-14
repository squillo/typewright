//! `select_gates`: which gates a run covers, from the names given.
//!
//! No name means every gate this tool runs. A name that is not a gate is an ERROR naming the valid ones: the shipped
//! tool filtered its table by the names and, with a typo, selected nothing, ran nothing and printed
//! `ALL MUTATION GATES OK`. The `mutate` gate (the orchestrator's own code) is NOT run by the orchestrator: an
//! instrument must not share the failure domain of its subject (the design book ch15 §78), so the bash tool stays its
//! judge until the owner retires it. It is left out of a bare run and REFUSED if named.
//!
//! The result keeps the table's order, whatever order the names came in: gates run in the table's order, as they do
//! in the shipped tool.
//!
//! Revision History
//! - 2026-10-28T09:00:00Z @AI(typewright-v1 P14 phase 4): NEW.
//! - 2026-11-20T20:37:27Z @AI(typewright-v1 TW-7 step (a), on the owner's rulings "New dom-gen/ root", "Whole file, by area" and "Agreement check"): the bare-run test expects 18 of the 19 gates, `dom-gen` (appended to the table) last.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-14T07:56:45Z @AI(typewright-v1 0.2.0 Phase C P, on the owner's rulings "Sealed macros (Recommended)" and "New 20th gate (Recommended)"): the bare-run test expects 19 of the 20 gates, `backstop` (appended to the table) last: two expectations changed under the ruling.

/// The gate this tool never runs.
pub const BASH_ONLY_GATE: &str = "mutate";

/// The gates of `all` named in `only` (all but `mutate` if `only` is empty), in table order.
pub fn select_gates(
  only: &[std::string::String],
  all: &[crate::gate::Gate],
) -> std::result::Result<std::vec::Vec<crate::gate::Gate>, std::string::String> {
  let names: std::vec::Vec<&str> = all.iter().map(|gate| gate.name).collect();
  if let std::option::Option::Some(unknown) =
    only.iter().find(|name| !names.contains(&name.as_str()))
  {
    return std::result::Result::Err(std::format!(
      "`{unknown}` is not a gate; the gates are: {}",
      names.join(", ")
    ));
  }
  if only.iter().any(|name| name == BASH_ONLY_GATE) {
    return std::result::Result::Err(std::format!(
      "the `{BASH_ONLY_GATE}` gate judges this tool's own code, so it is run by the bash tool (`scripts/mutate-all.sh --only {BASH_ONLY_GATE}`), not by this one (the design book ch15 §78)"
    ));
  }
  std::result::Result::Ok(
    all
      .iter()
      .filter(|gate| gate.name != BASH_ONLY_GATE)
      .filter(|gate| only.is_empty() || only.iter().any(|name| name == gate.name))
      .copied()
      .collect(),
  )
}

#[cfg(test)]
mod tests {
  fn names(
    selected: std::result::Result<std::vec::Vec<crate::gate::Gate>, std::string::String>,
  ) -> std::vec::Vec<&'static str> {
    selected
      .unwrap_or_else(|reason| std::panic!("{reason}"))
      .iter()
      .map(|gate| gate.name)
      .collect()
  }

  fn only(list: &[&str]) -> std::vec::Vec<std::string::String> {
    list.iter().map(|name| name.to_string()).collect()
  }

  #[test]
  fn no_name_selects_every_gate_but_the_one_this_tool_never_runs() {
    // Test: with no names, 19 of the 20 gates come back in table order, `digest` first and `backstop` last, and
    // `mutate` is not among them.
    // Justification: a bare run is the whole suite minus the instrument's own gate (§78).
    let all = names(super::select_gates(&[], &crate::gates::GATES));
    std::assert_eq!(all.len(), 19);
    std::assert_eq!(all.first(), std::option::Option::Some(&"digest"));
    std::assert_eq!(all.last(), std::option::Option::Some(&"backstop"));
    std::assert!(!all.contains(&"mutate"));
  }

  #[test]
  fn named_gates_come_back_in_table_order_whatever_order_they_were_named_in() {
    // Test: `window,host-core,window` selects `host-core` then `window` (the table lists host-core first), once
    // each; a single name selects just that gate, including the lane-A `oracle`.
    // Justification: gates run in the table's order, and a name given twice is not a second run.
    std::assert_eq!(
      names(super::select_gates(
        &only(&["window", "host-core", "window"]),
        &crate::gates::GATES
      )),
      ["host-core", "window"]
    );
    std::assert_eq!(
      names(super::select_gates(
        &only(&["oracle"]),
        &crate::gates::GATES
      )),
      ["oracle"]
    );
  }

  #[test]
  fn a_name_that_is_not_a_gate_is_an_error_listing_the_real_ones_and_never_an_empty_selection() {
    // Test: `nosuchgate` is refused, naming it and listing every gate (`digest` and `oracle` among them); a typo
    // beside a valid name still refuses (`window,windw`).
    // Justification: this is the measured false green. `mutate-all.sh --only nosuchgate` ran nothing and printed
    // ALL MUTATION GATES OK.
    for given in [&["nosuchgate"][..], &["window", "windw"][..]] {
      match super::select_gates(&only(given), &crate::gates::GATES) {
        std::result::Result::Err(reason) => {
          std::assert!(reason.contains("is not a gate"), "{reason}");
          std::assert!(
            reason.contains("digest") && reason.contains("oracle"),
            "{reason}"
          );
        }
        std::result::Result::Ok(selected) => {
          std::panic!("accepted {given:?} as {} gate(s)", selected.len())
        }
      }
    }
  }

  #[test]
  fn the_orchestrators_own_gate_is_refused_when_named_with_the_reason() {
    // Test: naming `mutate`, alone or beside another gate, is refused with a message that says the bash tool runs
    // it and cites §78.
    // Justification: the instrument must not judge itself with itself.
    for given in [&["mutate"][..], &["window", "mutate"][..]] {
      match super::select_gates(&only(given), &crate::gates::GATES) {
        std::result::Result::Err(reason) => {
          std::assert!(
            reason.contains("bash tool") && reason.contains("§78"),
            "{reason}"
          );
        }
        std::result::Result::Ok(_) => std::panic!("`mutate` was accepted in {given:?}"),
      }
    }
  }
}
