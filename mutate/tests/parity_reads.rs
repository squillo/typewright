//! PARITY of each gate's declared data reads (`Gate.reads`) with what its judged sources actually read.
//!
//! A tree hash over a judge's package files cannot see a corpus directory a test is handed through an environment
//! variable, so a gate that reads one must DECLARE it and the key hashes what the directory holds. This scans
//! every `.rs` file in every root a gate compiles (`data_reads`) and fails when:
//! - a source reads an environment variable that the gate does not declare (an UNDECLARED data input: its change
//!   would serve a stale kill);
//! - a source pulls a file in with an include macro whose path is not one of the root's hashed package files (an
//!   include of a file INSIDE the hashed layout, such as a recorded log under `tests/`, is already covered by the
//!   key and is allowed);
//! - a gate declares a variable that none of its sources reads (a misspelling or a stale declaration).
//!
//! The scan is a line scan with the limits `data_reads` states (it cannot see a name built at run time).
//! `--reverify` in phase 4 is the backstop for what a scan cannot see. It reads live sources, so it is not part of
//! the `mutate` gate's judge (the design book ch15 §320). Two files are skipped because they contain the patterns as
//! DATA: the scanner and this test. The `mutate` gate itself is skipped: this tool never runs it (the bash tool does,
//! the design book ch15 §78), so its verdicts are never cached and its sources' reads (the fixture crate's test switch,
//! the runner's own environment scan) are not data inputs of anything cached.
//!
//! Revision History
//! - 2026-10-28T00:40:00Z @AI(typewright-v1 P14 phase 3): NEW.
//! - 2026-10-28T01:15:00Z @AI(typewright-v1 P14 phase 3): an include is allowed when its path is one of the root's hashed files (the first run flagged the orchestrator's own recorded logs, which the key already covers).
//! - 2026-10-28T15:55:00Z @AI(typewright-v1 P14 phase 4): skips the `mutate` gate (never run by this tool, so never cached) and drops the allowance that existed only for its fixture's switch.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-14T07:56:45Z @AI(typewright-v1 0.2.0 Phase C P, on the owner's rulings "Sealed macros (Recommended)" and "New 20th gate (Recommended)"): the comment counts the 19 of the 20 gates this tool runs, now the `backstop` gate is in the table (it had said 17 of the 18 since before `dom-gen`); no code or expectation changed.
//! - 2026-12-31T05:32:47Z @AI(typewright-v1 0.2.0 no scratch trees, on the owner's rulings "Data in, port at the edge (Recommended)", "Read fixtures + gate (Recommended)" and "Tracked fixture in place (Recommended)"): the library calls take `DiskFiles`, the disk adapter.

extern crate hexser as _;
extern crate sha2 as _;
extern crate thiserror as _;

type Failure = std::boxed::Box<dyn std::error::Error>;

/// Files (root, relative path) that mention the read patterns as data, not as reads.
const OWN_FILES: [(&str, &str); 2] = [
  ("mutate", "src/data_reads.rs"),
  ("mutate", "tests/parity_reads.rs"),
];

#[test]
fn every_judged_source_reads_only_what_its_gate_declares() -> Result<(), Failure> {
  // Test: over every gate this tool runs (19 of the 20) and every `.rs` file in each root they compile, no undeclared environment read, no
  // include macro, and no declared variable that nothing reads.
  // Justification: this keeps `Gate.reads` honest as the sources change; a new undeclared corpus read fails here
  // instead of silently serving a stale kill.
  let repository = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
    .parent()
    .map(std::path::Path::to_path_buf)
    .ok_or_else(|| Failure::from("mutate/ has no parent directory"))?;
  let mut problems: Vec<String> = Vec::new();
  let mut sources_scanned = 0_usize;
  let mut reads_seen = 0_usize;
  let mut gates_scanned = 0_usize;
  for gate in typewright_mutate::gates::GATES
    .iter()
    .filter(|gate| gate.name != typewright_mutate::select_gates::BASH_ONLY_GATE)
  {
    gates_scanned += 1;
    let mut read_names: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
    for root in gate.compiles {
      let files = typewright_mutate::tree_files::tree_files(
        &typewright_mutate::disk_files::DiskFiles,
        &repository.join(root),
      )?;
      let hashed: std::collections::BTreeSet<String> =
        files.iter().map(|(path, _)| path.clone()).collect();
      for (path, bytes) in files {
        if !path.ends_with(".rs") || OWN_FILES.contains(&(root, path.as_str())) {
          continue;
        }
        let text = String::from_utf8(bytes)
          .map_err(|_| Failure::from(format!("{root}/{path} is not UTF-8")))?;
        sources_scanned += 1;
        for found in typewright_mutate::data_reads::data_reads(&text) {
          reads_seen += 1;
          match found {
            typewright_mutate::data_read::DataRead::Environment(name) => {
              read_names.insert(name.clone());
              if !gate.reads.contains(&name.as_str()) {
                problems.push(format!("gate {}: {root}/{path} reads the variable `{name}`, which the gate does not declare", gate.name));
              }
            }
            typewright_mutate::data_read::DataRead::Include {
              macro_name,
              path: literal,
            } => {
              // An include of a file inside the root's hashed package files is covered by the key already.
              let covered = typewright_mutate::include_target::include_target(&path, &literal)
                .is_some_and(|target| hashed.contains(&target));
              if !covered {
                problems.push(format!(
                  "gate {}: {root}/{path} uses `{macro_name}(\"{literal}\")`, which is not one of the root's hashed package files",
                  gate.name
                ));
              }
            }
          }
        }
      }
    }
    for declared in gate.reads {
      if !read_names.contains(*declared) {
        problems.push(format!(
          "gate {} declares `{declared}`, which none of its sources reads",
          gate.name
        ));
      }
    }
  }
  std::assert!(problems.is_empty(), "{}", problems.join("\n"));
  println!(
    "mutate reads: {sources_scanned} source file(s) scanned for {gates_scanned} gate(s), {reads_seen} environment read(s), all declared"
  );
  Ok(())
}
