//! `GATES`: the table of mutation gates. THE ONE HOME of what the bash tool kept as a string in `mutate-all.sh`.
//!
//! The first six columns are `mutate-all.sh`'s `GATES` table verbatim (name, list, root, judge flags, lane); a
//! parity test (`tests/parity_gates.rs`) compares them with the bash tool's own `--list` output, so the two
//! cannot drift while both exist. The seventh, `compiles`, is new: the roots the judge builds.
//! `first` is the runner's own too: a judge's first stage (`staged_judge`). The bash tool has no stages, so it judges
//! every gate in one, and `--list` does not show it.
//!
//! Revision History
//! - 2026-10-26T05:05:00Z @AI(typewright-v1 P14 phase 1): NEW.
//! - 2026-10-26T05:50:00Z @AI(typewright-v1 P14 phase 1): the `mutate` gate (18 gates); its judge omits `parity_lists` on purpose, see `scripts/mutate-all.sh`.
//! - 2026-10-26T10:30:00Z @AI(typewright-v1 P14 phase 2): the `mutate` gate's judge also runs `fixture_verdicts`.
//! - 2026-10-28T00:10:00Z @AI(typewright-v1 P14 phase 3): the `reads` column; only the oracle has one (its two corpora, which its tests find through `TYPEWRIGHT_CORPUS` and `TYPEWRIGHT_HTML_CORPUS`).
//! - 2026-10-28T16:20:00Z @AI(typewright-v1 P14 phase 4): the `mutate` gate's judge also runs `runner_fixture`, `runner_lanes` and `cli` (the runner's end-to-end tests; `mutate-all.sh` carries the same table, and `parity_gates` compares them).
//! - 2026-11-19T15:56:14Z @AI(typewright-v1, the Rust front end, on the owner's ruling "Trace its serde impl"): the `printer` gate's judge builds with `--all-features`, so the `serde-trace` front end's library tests judge its mutants (the `syntax` gate does the same).
//! - 2026-11-20T20:37:27Z @AI(typewright-v1 TW-7 step (a), on the owner's rulings "New dom-gen/ root", "Whole file, by area" and "Agreement check"): the `dom-gen` gate (19 gates), appended LAST so no existing index moves: lane B (its tests read the crate's `src/rust` and `DomInterface` table, which lane-B mutants edit), compiling `.` and `dom-gen` for that reason.
//! - 2026-11-21T01:28:29Z @AI(typewright-v1 TW-7 step (b), on the owner's rulings "Refuse every lib name" and "Two tables"): the `dom-gen` gate's judge also runs `fresh`, the freshness test of the generated lib tables (`mutate-all.sh` carries the same row).
//! - 2026-11-27T23:50:33Z @AI(typewright-v1 SPD-4, on the owner's ruling "Root tests into one binary"): the `digest`, `sink`, `syntax` and `printer` judges name the crate's one test binary, `suite`, and skip three of its modules; each judge runs every test it ran before, and more (`mutate-all.sh` carries the same rows).
//! - 2026-11-28T01:06:53Z @AI(typewright-v1 gate speed SPD-2, on the owner's ruling "dom-gen to lane A"): the `dom-gen` gate is lane A, compiles only `dom-gen` and reads `TYPEWRIGHT_ROOT`, the runner's private snapshot of the crate files its tests read (`DOM_GEN_ROOT`, in its own file, `dom_gen_root.rs`); `mutate-all.sh` carries the lane letter. The lane test, renamed, expects the oracle and `dom-gen` in lane A and `dom-gen` to read `TYPEWRIGHT_ROOT` and compile `dom-gen` alone: three expectations changed under the ruling.
//! - 2026-11-28T01:24:59Z @AI(typewright-v1 SPD-3, on the owner's ruling "Two-stage judge"): the `first` column, appended last. sink, syntax, printer, sink-host, selectors, nodelist, fetch and dom-gen judge each row with their judge's flags less its `--test` pairs first (its library tests, under its features and test arguments; a library test was the first killer of most of their rows); the others, and `mutate` (judged by the bash tool), have none.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-14T07:56:45Z @AI(typewright-v1 0.2.0 Phase C P, on the owner's rulings "Sealed macros (Recommended)" and "New 20th gate (Recommended)"): the `backstop` gate (20 gates), appended LAST so no existing index moves: list `mutants-backstop.tsv`, root `.`, judge `--all-features --test suite -- typed_backstop::` (the trybuild cases that build a program bypassing the sealed macros), lane B (its rows edit the crate's `src/rust`, which every lane-B gate builds), compiling `.`, no first stage. The digest, sink, syntax and printer judges, and their first stages, skip `typed_backstop::` as they skip `typed_compile_fail::` (`mutate-all.sh` carries the same rows). The count test, renamed, expects 20 gates: two expectations changed under the ruling.

/// The roots a harness-built judge compiles: the crate (the harness depends on it by path) and the harness.
const HARNESS: &[&str] = &[".", "harness"];

/// Every gate, in the order the bash tool runs them.
pub const GATES: [crate::gate::Gate; 20] = [
  // The crate's gates judge its one test binary, `suite` (`tests/suite/main.rs`), without four modules: `book_samples`
  // and `examples_tour` read the book, the README and the repository's top directory, which no key covers, and
  // `typed_compile_fail` and `typed_backstop` run trybuild, a build per case. `typed_backstop` is the `backstop`
  // gate's whole judge (last in the table).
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
      "--skip",
      "typed_backstop::",
    ],
    lane: crate::lane::Lane::B,
    compiles: &["."],
    reads: &[],
    first: &[],
  },
  crate::gate::Gate {
    name: "host-core",
    list: "mutants-host-core.tsv",
    root: ".",
    flags: &["--lib"],
    lane: crate::lane::Lane::B,
    compiles: &["."],
    reads: &[],
    first: &[],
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
      "--skip",
      "typed_backstop::",
    ],
    lane: crate::lane::Lane::B,
    compiles: &["."],
    reads: &[],
    first: &[
      "--lib",
      "--",
      "--skip",
      "book_samples::",
      "--skip",
      "examples_tour::",
      "--skip",
      "typed_compile_fail::",
      "--skip",
      "typed_backstop::",
    ],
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
      "--skip",
      "typed_backstop::",
    ],
    lane: crate::lane::Lane::B,
    compiles: &["."],
    reads: &[],
    first: &[
      "--all-features",
      "--lib",
      "--",
      "--skip",
      "book_samples::",
      "--skip",
      "examples_tour::",
      "--skip",
      "typed_compile_fail::",
      "--skip",
      "typed_backstop::",
    ],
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
      "--skip",
      "typed_backstop::",
    ],
    lane: crate::lane::Lane::B,
    compiles: &["."],
    reads: &[],
    first: &[
      "--all-features",
      "--lib",
      "--",
      "--skip",
      "book_samples::",
      "--skip",
      "examples_tour::",
      "--skip",
      "typed_compile_fail::",
      "--skip",
      "typed_backstop::",
    ],
  },
  crate::gate::Gate {
    name: "typed",
    list: "mutants.tsv",
    root: "harness",
    flags: &["--lib", "--test", "suite"],
    lane: crate::lane::Lane::B,
    compiles: HARNESS,
    reads: &[],
    first: &[],
  },
  crate::gate::Gate {
    name: "harness",
    list: "mutants-harness.tsv",
    root: "harness",
    flags: &["--lib", "--test", "suite"],
    lane: crate::lane::Lane::B,
    compiles: HARNESS,
    reads: &[],
    first: &[],
  },
  crate::gate::Gate {
    name: "host",
    list: "mutants-host.tsv",
    root: "harness",
    flags: &["--lib", "--test", "suite"],
    lane: crate::lane::Lane::B,
    compiles: HARNESS,
    reads: &[],
    first: &[],
  },
  crate::gate::Gate {
    name: "timers",
    list: "mutants-timers.tsv",
    root: "harness",
    flags: &["--lib", "--test", "suite"],
    lane: crate::lane::Lane::B,
    compiles: HARNESS,
    reads: &[],
    first: &[],
  },
  crate::gate::Gate {
    name: "window",
    list: "mutants-window.tsv",
    root: "harness",
    flags: &["--lib", "--test", "suite"],
    lane: crate::lane::Lane::B,
    compiles: HARNESS,
    reads: &[],
    first: &[],
  },
  crate::gate::Gate {
    name: "attributes",
    list: "mutants-attributes.tsv",
    root: "harness",
    flags: &["--lib", "--test", "suite"],
    lane: crate::lane::Lane::B,
    compiles: HARNESS,
    reads: &[],
    first: &[],
  },
  crate::gate::Gate {
    name: "sink-host",
    list: "mutants-sink-host.tsv",
    root: "harness",
    flags: &["--lib", "--test", "suite"],
    lane: crate::lane::Lane::B,
    compiles: HARNESS,
    reads: &[],
    first: &["--lib"],
  },
  crate::gate::Gate {
    name: "selectors",
    list: "mutants-selectors.tsv",
    root: "harness",
    flags: &["--lib", "--test", "suite"],
    lane: crate::lane::Lane::B,
    compiles: HARNESS,
    reads: &[],
    first: &["--lib"],
  },
  crate::gate::Gate {
    name: "nodelist",
    list: "mutants-nodelist.tsv",
    root: "harness",
    flags: &["--lib", "--test", "suite"],
    lane: crate::lane::Lane::B,
    compiles: HARNESS,
    reads: &[],
    first: &["--lib"],
  },
  crate::gate::Gate {
    name: "tree",
    list: "mutants-tree.tsv",
    root: "harness",
    flags: &["--lib", "--test", "suite"],
    lane: crate::lane::Lane::B,
    compiles: HARNESS,
    reads: &[],
    first: &[],
  },
  crate::gate::Gate {
    name: "fetch",
    list: "mutants-fetch.tsv",
    root: "harness",
    flags: &["--lib", "--test", "suite"],
    lane: crate::lane::Lane::B,
    compiles: HARNESS,
    reads: &[],
    first: &["--lib"],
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
    first: &[],
  },
  crate::gate::Gate {
    name: "oracle",
    list: "mutants-oracle.tsv",
    root: "oracle",
    flags: &[],
    lane: crate::lane::Lane::A,
    compiles: &["oracle"],
    reads: &["TYPEWRIGHT_CORPUS", "TYPEWRIGHT_HTML_CORPUS"],
    first: &[],
  },
  // dom-gen (TW-7), added LAST. Its tests read the crate (the hand markers under `src/rust`, `DomInterface`, the
  // generated files, `Cargo.toml` and `.rustfmt.toml`) through `TYPEWRIGHT_ROOT`, which the runner points at a private
  // snapshot of exactly `DOM_GEN_ROOT`'s paths taken from the unmutated tree, so no lane-B mutant reaches them and the
  // gate runs in lane A, beside lane B (the owner's ruling "dom-gen to lane A"). Its vendored TypeScript sits outside the
  // package layout under `vendor/`, but its `src/` pins each file's SHA-256, and the snapshot holds the copy it
  // generates from, so the key covers those bytes too.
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
    lane: crate::lane::Lane::A,
    compiles: &["dom-gen"],
    reads: &["TYPEWRIGHT_ROOT"],
    first: &["--lib"],
  },
  // backstop (0.2.0 Phase C), added LAST so no existing index moves (the owner's ruling "New 20th gate
  // (Recommended)"). Its judge is `typed_backstop` alone: the trybuild cases that BUILD a program whose seal bypassed
  // `script_url!`, `hook_contract!` or `hook_entry!`, which only the asserts after monomorphization in `load_script`,
  // `export_hooks` and `HookWrites::set` refuse, at `cargo build`. A build per case costs minutes, so the crate's other
  // gates skip the module and only the rows it alone kills pay for it. Lane B: its rows edit the crate's `src/rust`,
  // which every other lane-B gate builds. No first stage: no library test can see these rows.
  crate::gate::Gate {
    name: "backstop",
    list: "mutants-backstop.tsv",
    root: ".",
    flags: &[
      "--all-features",
      "--test",
      "suite",
      "--",
      "typed_backstop::",
    ],
    lane: crate::lane::Lane::B,
    compiles: &["."],
    reads: &[],
    first: &[],
  },
];

#[cfg(test)]
mod tests {
  #[test]
  fn the_table_has_twenty_distinct_gates_with_distinct_lists() {
    // Test: 20 gates, no repeated name, no repeated list file, every list a `.tsv`.
    // Justification: `--only` selects by name and the ledger keys by gate; a repeated name or list would run
    // one gate twice and skip another without a word.
    let names: std::collections::HashSet<&str> = super::GATES.iter().map(|g| g.name).collect();
    let lists: std::collections::HashSet<&str> = super::GATES.iter().map(|g| g.list).collect();
    std::assert_eq!(names.len(), 20);
    std::assert_eq!(lists.len(), 20);
    std::assert!(super::GATES.iter().all(|g| g.list.ends_with(".tsv")));
  }

  #[test]
  fn the_oracle_and_dom_gen_are_in_lane_a_and_each_roots_judge_builds_what_it_depends_on() {
    // Test: the oracle and `dom-gen` are the two lane-A gates and the two that declare data they read (the oracle the
    // two corpus variables, `dom-gen` `TYPEWRIGHT_ROOT`, its snapshot of the crate); the oracle compiles only `oracle`
    // and `dom-gen` only `dom-gen`; every gate rooted at `harness` compiles `.` and `harness`; every gate rooted at `.`
    // compiles only `.`.
    // Justification: `compiles` is the gate's input tree and a cache key will cover exactly it. Too narrow serves
    // a stale verdict (the harness builds the crate by path, so a crate change must invalidate harness gates);
    // too wide only costs re-runs. Lane A is only safe for a gate with its own tree that reads only private snapshots.
    for gate in super::GATES.iter() {
      let lane_a = gate.lane == crate::lane::Lane::A;
      std::assert_eq!(
        lane_a,
        gate.name == "oracle" || gate.name == "dom-gen",
        "{}",
        gate.name
      );
      let reads: &[&str] = match gate.name {
        "oracle" => &["TYPEWRIGHT_CORPUS", "TYPEWRIGHT_HTML_CORPUS"],
        "dom-gen" => &["TYPEWRIGHT_ROOT"],
        _ => &[],
      };
      std::assert_eq!(gate.reads, reads, "{}", gate.name);
      match gate.root {
        "harness" => std::assert_eq!(gate.compiles, &[".", "harness"], "{}", gate.name),
        "oracle" => std::assert_eq!(gate.compiles, &["oracle"], "{}", gate.name),
        "mutate" => std::assert_eq!(gate.compiles, &["mutate"], "{}", gate.name),
        "." => std::assert_eq!(gate.compiles, &["."], "{}", gate.name),
        "dom-gen" => std::assert_eq!(gate.compiles, &["dom-gen"], "{}", gate.name),
        other => std::panic!("unknown root {other} for {}", gate.name),
      }
    }
  }

  #[test]
  fn a_first_stage_is_its_judges_own_library_tests_under_the_judges_features() {
    // Test: every gate with a first stage has, as that stage, exactly its judge's flags with each `--test NAME` pair
    // taken out; the stage holds `--lib`, is shorter than the judge, and the judge has no `--no-fail-fast`. The gates
    // with one are sink, syntax, printer, sink-host, selectors, nodelist, fetch and dom-gen, in table order.
    // Justification: the two-stage judge gives the one-stage verdict, killers included, only because the first stage is
    // the library-test binary the full judge builds the same way, runs first and stops after when it fails. A stage
    // with other features or another target could fail where the full judge passes, and the baseline, which runs only
    // the full judge, would not see it.
    for gate in super::GATES.iter().filter(|gate| !gate.first.is_empty()) {
      let mut library: std::vec::Vec<&str> = std::vec::Vec::new();
      let mut flags = gate.flags.iter();
      while let std::option::Option::Some(flag) = flags.next() {
        if *flag == "--test" {
          let _ = flags.next();
        } else {
          library.push(*flag);
        }
      }
      std::assert_eq!(gate.first, library.as_slice(), "{}", gate.name);
      std::assert!(gate.first.contains(&"--lib"), "{}", gate.name);
      std::assert!(gate.first.len() < gate.flags.len(), "{}", gate.name);
      std::assert!(!gate.flags.contains(&"--no-fail-fast"), "{}", gate.name);
    }
    let staged: std::vec::Vec<&str> = super::GATES
      .iter()
      .filter(|gate| !gate.first.is_empty())
      .map(|gate| gate.name)
      .collect();
    std::assert_eq!(
      staged,
      [
        "sink",
        "syntax",
        "printer",
        "sink-host",
        "selectors",
        "nodelist",
        "fetch",
        "dom-gen"
      ]
    );
  }
}
