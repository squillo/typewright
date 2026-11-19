//! `GATES`: the table of mutation gates. THE ONE HOME of what the bash tool kept as a string in `mutate-all.sh`.
//!
//! The first six columns are `mutate-all.sh`'s `GATES` table verbatim (name, list, root, judge flags, lane); a
//! parity test (`tests/parity_gates.rs`) compares them with the bash tool's own `--list` output, so the two
//! cannot drift while both exist. The seventh, `compiles`, is new: the roots the judge builds.
//!
//! Revision History
//! - 2026-10-26T05:05:00Z @AI(PRD-875-EXT P14 phase 1): NEW.
//! - 2026-10-26T05:50:00Z @AI(PRD-875-EXT P14 phase 1): the `mutate` gate (18 gates); its judge omits `parity_lists` on purpose, see `scripts/mutate-all.sh`.
//! - 2026-10-26T10:30:00Z @AI(PRD-875-EXT P14 phase 2): the `mutate` gate's judge also runs `fixture_verdicts`.
//! - 2026-10-28T00:10:00Z @AI(PRD-875-EXT P14 phase 3): the `reads` column; only the oracle has one (its two corpora, which its tests find through `TYPEWRIGHT_CORPUS` and `TYPEWRIGHT_HTML_CORPUS`).
//! - 2026-10-28T16:20:00Z @AI(PRD-875-EXT P14 phase 4): the `mutate` gate's judge also runs `runner_fixture`, `runner_lanes` and `cli` (the runner's end-to-end tests; `mutate-all.sh` carries the same table, and `parity_gates` compares them).
//! - 2026-11-19T15:56:14Z @AI(PRD-875-EXT, the Rust front end, on Scott's ruling "Trace its serde impl"): the `printer` gate's judge builds with `--all-features`, so the `serde-trace` front end's library tests judge its mutants (the `syntax` gate does the same).

/// The roots a harness-built judge compiles: the crate (the harness depends on it by path) and the harness.
const HARNESS: &[&str] = &[".", "harness"];

/// Every gate, in the order the bash tool runs them.
pub const GATES: [crate::gate::Gate; 18] = [
  crate::gate::Gate {
    name: "digest",
    list: "mutants-digest.tsv",
    root: ".",
    flags: &["--test", "printer_digest"],
    lane: crate::lane::Lane::B,
    compiles: &["."],
    reads: &[],
  },
  crate::gate::Gate {
    name: "host-core",
    list: "mutants-host-core.tsv",
    root: ".",
    flags: &["--lib"],
    lane: crate::lane::Lane::B,
    compiles: &["."],
    reads: &[],
  },
  crate::gate::Gate {
    name: "sink",
    list: "mutants-sink.tsv",
    root: ".",
    flags: &["--lib", "--test", "html_sink", "--test", "printer_digest"],
    lane: crate::lane::Lane::B,
    compiles: &["."],
    reads: &[],
  },
  crate::gate::Gate {
    name: "syntax",
    list: "mutants-syntax.tsv",
    root: ".",
    flags: &[
      "--all-features",
      "--lib",
      "--test",
      "printer_roundtrip",
      "--test",
      "typed_modules",
    ],
    lane: crate::lane::Lane::B,
    compiles: &["."],
    reads: &[],
  },
  crate::gate::Gate {
    name: "printer",
    list: "mutants-printer.tsv",
    root: ".",
    flags: &[
      "--all-features",
      "--lib",
      "--test",
      "erasure_projection",
      "--test",
      "typed_modules",
      "--test",
      "typed_script",
      "--test",
      "typed_primary_gate",
      "--test",
      "typed_listeners",
      "--test",
      "printer_digest",
      "--test",
      "encoder_properties",
      "--test",
      "html_sink",
      "--test",
      "printer_roundtrip",
    ],
    lane: crate::lane::Lane::B,
    compiles: &["."],
    reads: &[],
  },
  crate::gate::Gate {
    name: "typed",
    list: "mutants.tsv",
    root: "harness",
    flags: &["--lib", "--test", "suite"],
    lane: crate::lane::Lane::B,
    compiles: HARNESS,
    reads: &[],
  },
  crate::gate::Gate {
    name: "harness",
    list: "mutants-harness.tsv",
    root: "harness",
    flags: &["--lib", "--test", "suite"],
    lane: crate::lane::Lane::B,
    compiles: HARNESS,
    reads: &[],
  },
  crate::gate::Gate {
    name: "host",
    list: "mutants-host.tsv",
    root: "harness",
    flags: &["--lib", "--test", "suite"],
    lane: crate::lane::Lane::B,
    compiles: HARNESS,
    reads: &[],
  },
  crate::gate::Gate {
    name: "timers",
    list: "mutants-timers.tsv",
    root: "harness",
    flags: &["--lib", "--test", "suite"],
    lane: crate::lane::Lane::B,
    compiles: HARNESS,
    reads: &[],
  },
  crate::gate::Gate {
    name: "window",
    list: "mutants-window.tsv",
    root: "harness",
    flags: &["--lib", "--test", "suite"],
    lane: crate::lane::Lane::B,
    compiles: HARNESS,
    reads: &[],
  },
  crate::gate::Gate {
    name: "attributes",
    list: "mutants-attributes.tsv",
    root: "harness",
    flags: &["--lib", "--test", "suite"],
    lane: crate::lane::Lane::B,
    compiles: HARNESS,
    reads: &[],
  },
  crate::gate::Gate {
    name: "sink-host",
    list: "mutants-sink-host.tsv",
    root: "harness",
    flags: &["--lib", "--test", "suite"],
    lane: crate::lane::Lane::B,
    compiles: HARNESS,
    reads: &[],
  },
  crate::gate::Gate {
    name: "selectors",
    list: "mutants-selectors.tsv",
    root: "harness",
    flags: &["--lib", "--test", "suite"],
    lane: crate::lane::Lane::B,
    compiles: HARNESS,
    reads: &[],
  },
  crate::gate::Gate {
    name: "nodelist",
    list: "mutants-nodelist.tsv",
    root: "harness",
    flags: &["--lib", "--test", "suite"],
    lane: crate::lane::Lane::B,
    compiles: HARNESS,
    reads: &[],
  },
  crate::gate::Gate {
    name: "tree",
    list: "mutants-tree.tsv",
    root: "harness",
    flags: &["--lib", "--test", "suite"],
    lane: crate::lane::Lane::B,
    compiles: HARNESS,
    reads: &[],
  },
  crate::gate::Gate {
    name: "fetch",
    list: "mutants-fetch.tsv",
    root: "harness",
    flags: &["--lib", "--test", "suite"],
    lane: crate::lane::Lane::B,
    compiles: HARNESS,
    reads: &[],
  },
  crate::gate::Gate {
    name: "mutate",
    list: "mutants-mutate.tsv",
    root: "mutate",
    flags: &[
      "--lib",
      "--test",
      "parity_gates",
      "--test",
      "fixture_verdicts",
      "--test",
      "runner_fixture",
      "--test",
      "runner_lanes",
      "--test",
      "cli",
    ],
    lane: crate::lane::Lane::B,
    compiles: &["mutate"],
    reads: &[],
  },
  crate::gate::Gate {
    name: "oracle",
    list: "mutants-oracle.tsv",
    root: "oracle",
    flags: &[],
    lane: crate::lane::Lane::A,
    compiles: &["oracle"],
    reads: &["TYPEWRIGHT_CORPUS", "TYPEWRIGHT_HTML_CORPUS"],
  },
];

#[cfg(test)]
mod tests {
  #[test]
  fn the_table_has_eighteen_distinct_gates_with_distinct_lists() {
    // Test: 18 gates, no repeated name, no repeated list file, every list a `.tsv`.
    // Justification: `--only` selects by name and the ledger keys by gate; a repeated name or list would run
    // one gate twice and skip another without a word.
    let names: std::collections::HashSet<&str> = super::GATES.iter().map(|g| g.name).collect();
    let lists: std::collections::HashSet<&str> = super::GATES.iter().map(|g| g.list).collect();
    std::assert_eq!(names.len(), 18);
    std::assert_eq!(lists.len(), 18);
    std::assert!(super::GATES.iter().all(|g| g.list.ends_with(".tsv")));
  }

  #[test]
  fn only_the_oracle_is_in_lane_a_and_each_roots_judge_builds_what_it_depends_on() {
    // Test: the oracle is the one lane-A gate, compiles only `oracle` and is the one gate that declares data it reads
    // (the two corpus variables); every gate rooted at `harness` compiles `.` and `harness`; every gate rooted at `.`
    // compiles only `.`.
    // Justification: `compiles` is the gate's input tree and a cache key will cover exactly it. Too narrow serves
    // a stale verdict (the harness builds the crate by path, so a crate change must invalidate harness gates);
    // too wide only costs re-runs. Lane A is only safe for a gate with its own tree.
    for gate in super::GATES.iter() {
      let lane_a = gate.lane == crate::lane::Lane::A;
      std::assert_eq!(lane_a, gate.name == "oracle", "{}", gate.name);
      let reads: &[&str] = if gate.name == "oracle" {
        &["TYPEWRIGHT_CORPUS", "TYPEWRIGHT_HTML_CORPUS"]
      } else {
        &[]
      };
      std::assert_eq!(gate.reads, reads, "{}", gate.name);
      match gate.root {
        "harness" => std::assert_eq!(gate.compiles, &[".", "harness"], "{}", gate.name),
        "oracle" => std::assert_eq!(gate.compiles, &["oracle"], "{}", gate.name),
        "mutate" => std::assert_eq!(gate.compiles, &["mutate"], "{}", gate.name),
        "." => std::assert_eq!(gate.compiles, &["."], "{}", gate.name),
        other => std::panic!("unknown root {other} for {}", gate.name),
      }
    }
  }
}
