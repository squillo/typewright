//! `render_event`: a `GateEvent` as the lines the drivers and people read.
//!
//! Every shape here is one the shipped `mutate.sh` printed (or, for the ledger events, the shape the plan fixed); the
//! M1 driver counts lines by their first word, so `render_row` and `render_summary` keep theirs unchanged and the
//! other lines are new words that no count reads. This is the only module that knows how a gate's story is worded.
//!
//! Revision History
//! - 2026-10-28T15:00:00Z @AI(typewright-v1 P14 phase 4): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The lines for `event` (one for most; several for a summary or a red baseline).
pub fn render_event(event: &crate::gate_event::GateEvent) -> std::vec::Vec<std::string::String> {
  match event {
    crate::gate_event::GateEvent::Header { list, root } => {
      std::vec![std::format!("mutation gate: {list}, tests run in {root}/")]
    }
    crate::gate_event::GateEvent::Ledger { served, run, unreadable } => std::vec![
      crate::hit_rate::HitRate { served: *served, run: *run, unreadable: *unreadable }.render()
    ],
    crate::gate_event::GateEvent::Unreadable { label, reason } => std::vec![std::format!(
      "ledger: the record for {label} cannot be believed ({reason}); it will run"
    )],
    crate::gate_event::GateEvent::BaselineSkipped => {
      std::vec![std::string::String::from("baseline: not needed (every kill is served from the ledger)")]
    }
    crate::gate_event::GateEvent::BaselinePassed => {
      std::vec![std::string::String::from("baseline: the unmutated tree passes its judge")]
    }
    crate::gate_event::GateEvent::BaselineRed(tail) => std::iter::once(std::string::String::from(
      "BASELINE RED: the unmutated tests already fail, so every verdict would be meaningless; nothing was mutated",
    ))
    .chain(tail.iter().cloned())
    .collect(),
    crate::gate_event::GateEvent::Row { label, outcome } => {
      std::vec![crate::render_row::render_row(label, outcome)]
    }
    crate::gate_event::GateEvent::Summary(outcomes) => crate::render_summary::render_summary(outcomes),
    crate::gate_event::GateEvent::TreeChanged(roots) => std::vec![std::format!(
      "TREE CHANGED: {} changed while the gate ran, so this measurement is torn and nothing more is recorded (the design book ch15 §320)",
      roots.join(", ")
    )],
    crate::gate_event::GateEvent::ReverifyFailed { label, ran } => std::vec![std::format!(
      "REVERIFY FAILED: {label} was served from the ledger as killed but ran as {ran:?}; its record is removed"
    )],
    crate::gate_event::GateEvent::RecordFailed { label, reason } => {
      std::vec![std::format!("ledger: could not record {label}: {reason}")]
    }
  }
}

#[cfg(test)]
mod tests {
  type Event = crate::gate_event::GateEvent;

  fn text(value: &str) -> std::string::String {
    value.to_string()
  }

  #[test]
  fn each_simple_event_is_one_line_in_its_documented_words() {
    // Test: header, ledger counts, an unreadable record, the two baseline notes, a record failure, a tree change
    // (two roots) and a failed re-verification each render as the one line the end-to-end test and the drivers read.
    // Justification: these are the strings the rest of the system matches on; the wording lives here and nowhere else.
    std::assert_eq!(
      super::render_event(&Event::Header {
        list: text("mutants-window.tsv"),
        root: text("harness")
      }),
      ["mutation gate: mutants-window.tsv, tests run in harness/"]
    );
    std::assert_eq!(
      super::render_event(&Event::Ledger {
        served: 3,
        run: 1,
        unreadable: 0
      }),
      ["ledger: 3 served, 1 run (75%), 0 unreadable"]
    );
    std::assert_eq!(
      super::render_event(&Event::Unreadable {
        label: text("K1"),
        reason: text("the check does not match")
      }),
      ["ledger: the record for K1 cannot be believed (the check does not match); it will run"]
    );
    std::assert_eq!(
      super::render_event(&Event::BaselineSkipped),
      ["baseline: not needed (every kill is served from the ledger)"]
    );
    std::assert_eq!(
      super::render_event(&Event::BaselinePassed),
      ["baseline: the unmutated tree passes its judge"]
    );
    std::assert_eq!(
      super::render_event(&Event::RecordFailed {
        label: text("K1"),
        reason: text("disk full")
      }),
      ["ledger: could not record K1: disk full"]
    );
    std::assert_eq!(
      super::render_event(&Event::TreeChanged(std::vec![text("."), text("harness")])),
      [
        "TREE CHANGED: ., harness changed while the gate ran, so this measurement is torn and nothing more is recorded (the design book ch15 §320)"
      ]
    );
    std::assert_eq!(
      super::render_event(&Event::ReverifyFailed {
        label: text("S1"),
        ran: crate::verdict::Verdict::Survived
      }),
      [
        "REVERIFY FAILED: S1 was served from the ledger as killed but ran as Survived; its record is removed"
      ]
    );
  }

  #[test]
  fn a_red_baseline_is_its_headline_then_the_log_tail_and_a_row_and_a_summary_use_their_renderers()
  {
    // Test: a red baseline renders `BASELINE RED: ...` followed by each tail line in order (a line starting the
    // way the M1 driver greps); a row renders as `render_row` does; a summary as `render_summary` does.
    // Justification: the events that carry other renderers' output must not reword it.
    let red = super::render_event(&Event::BaselineRed(std::vec![
      text("error: x"),
      text("test failed")
    ]));
    std::assert!(
      red[0].starts_with("BASELINE RED: the unmutated tests already fail"),
      "{red:?}"
    );
    std::assert_eq!(&red[1..], ["error: x", "test failed"]);
    let outcome = crate::row_outcome::RowOutcome::Served(std::vec![text("t")]);
    std::assert_eq!(
      super::render_event(&Event::Row {
        label: text("K1"),
        outcome: outcome.clone()
      }),
      [crate::render_row::render_row("K1", &outcome)]
    );
    let outcomes = std::vec![(text("K1"), outcome)];
    std::assert_eq!(
      super::render_event(&Event::Summary(outcomes.clone())),
      crate::render_summary::render_summary(&outcomes)
    );
  }
}
