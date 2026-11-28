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
//! - 2026-11-20T20:37:27Z @AI(PRD-875-EXT TW-7 step (a), on Scott's rulings "New dom-gen/ root", "Whole file, by area" and "Agreement check"): the `dom-gen` gate (19 gates), appended LAST so no existing index moves: lane B (its tests read the crate's `src/rust` and `DomInterface` table, which lane-B mutants edit), compiling `.` and `dom-gen` for that reason.
//! - 2026-11-21T01:28:29Z @AI(PRD-875-EXT TW-7 step (b), on Scott's rulings "Refuse every lib name" and "Two tables"): the `dom-gen` gate's judge also runs `fresh`, the freshness test of the generated lib tables (`mutate-all.sh` carries the same row).
//! - 2026-11-27T23:50:33Z @AI(PRD-875-EXT SPD-4, on Scott's ruling "Root tests into one binary"): the `digest`, `sink`, `syntax` and `printer` judges name the crate's one test binary, `suite`, and skip three of its modules; each judge runs every test it ran before, and more (`mutate-all.sh` carries the same rows).

/// The roots a harness-built judge compiles: the crate (the harness depends on it by path) and the harness.
const HARNESS: &[&str] = &[".", "harness"];

/// Every gate, in the order the bash tool runs them.
pub const GATES: [crate::gate::Gate; 19] = [
  // The crate's gates judge its one test binary, `suite` (`tests/suite/main.rs`), without three modules: `book_samples`
  // and `examples_tour` read the book, the README and the repository's top directory, which no key covers, and
  // `typed_compile_fail` runs trybuild, a build per case.
  crate::gate::Gate {
    name: "digest",
    list: "mutants-digest.tsv",
    root: ".",
    flags: &[
      "--test",
      "suite",
      "--",
      "--skip",
      "book_samples::",
      "--skip",
      "examples_tour::",
      "--skip",
      "typed_compile_fail::",
    ],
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
    flags: &[
      "--lib",
      "--test",
      "suite",
      "--",
      "--skip",
      "book_samples::",
      "--skip",
      "examples_tour::",
      "--skip",
      "typed_compile_fail::",
    ],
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
      "suite",
      "--",
      "--skip",
      "book_samples::",
      "--skip",
      "examples_tour::",
      "--skip",
      "typed_compile_fail::",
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
      "suite",
      "--",
      "--skip",
      "book_samples::",
      "--skip",
      "examples_tour::",
      "--skip",
      "typed_compile_fail::",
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
  // dom-gen (TW-7), added LAST. Its agreement test reads the crate's hand markers from `../src` (`src/rust` and
  // `DomInterface`), so the crate is part of its input tree and it runs in lane B, never beside a crate mutant. Its
  // vendored TypeScript sits outside the package layout under `vendor/`, but its `src/` pins each file's SHA-256, so
  // its tests accept only the bytes the key already covers.
  crate::gate::Gate {
    name: "dom-gen",
    list: "mutants-dom-gen.tsv",
    root: "dom-gen",
    flags: &[
      "--lib",
      "--test",
      "agreement",
      "--test",
      "model",
      "--test",
      "vendored",
      "--test",
      "fresh",
    ],
    lane: crate::lane::Lane::B,
    compiles: &[".", "dom-gen"],
    reads: &[],
  },
];

#[cfg(test)]
mod tests {
  #[test]
  fn the_table_has_nineteen_distinct_gates_with_distinct_lists() {
    // Test: 19 gates, no repeated name, no repeated list file, every list a `.tsv`.
    // Justification: `--only` selects by name and the ledger keys by gate; a repeated name or list would run
    // one gate twice and skip another without a word.
    let names: std::collections::HashSet<&str> = super::GATES.iter().map(|g| g.name).collect();
    let lists: std::collections::HashSet<&str> = super::GATES.iter().map(|g| g.list).collect();
    std::assert_eq!(names.len(), 19);
    std::assert_eq!(lists.len(), 19);
    std::assert!(super::GATES.iter().all(|g| g.list.ends_with(".tsv")));
  }

  #[test]
  fn only_the_oracle_is_in_lane_a_and_each_roots_judge_builds_what_it_depends_on() {
    // Test: the oracle is the one lane-A gate, compiles only `oracle` and is the one gate that declares data it reads
    // (the two corpus variables); every gate rooted at `harness` compiles `.` and `harness`; every gate rooted at `.`
    // compiles only `.`; the `dom-gen` gate compiles `.` and `dom-gen` (its tests read the crate's hand markers).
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
        "dom-gen" => std::assert_eq!(gate.compiles, &[".", "dom-gen"], "{}", gate.name),
        other => std::panic!("unknown root {other} for {}", gate.name),
      }
    }
  }
}
