//! PARITY with the shipped bash tool, over the real mutant lists: the Rust core must read the 17 lists and judge
//! every fragment exactly as `scripts/mutate-all.sh`'s awk pre-flight does, until that tool is retired.
//!
//! This is a differential test: the oracle is the OLD instrument running on the same files. It does two things.
//! (1) For every gate's list it compares the Rust row count with awk's. (2) For every row's fragment it compares,
//! for EVERY occurrence and not only the chosen one, the count and the placement (code, comment, test module)
//! with the shipped awk rules, and requires every row's chosen occurrence to be sound (the pre-flight accepts the
//! tree as it stands).
//!
//! It reads the LIVE source files, so it must never be a judge for a gate that edits them: while a mutation gate
//! runs, a file it edits holds a mutated copy, and this test would measure that (the design book ch15 §320, a torn
//! measurement). The `mutate` gate's judge is therefore `--lib` only; `verify.sh` runs this with everything else
//! on a still tree. It FAILS, never skips, when `awk` cannot run: a check that found no input must not pass.
//!
//! Revision History
//! - 2026-10-26T05:20:00Z @AI(typewright-v1 P14 phase 1): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-14T07:56:45Z @AI(typewright-v1 0.2.0 Phase C P, on the owner's rulings "Sealed macros (Recommended)" and "New 20th gate (Recommended)"): the comment counts the 20 gates of the table, now the `backstop` gate is in it (it had said 17 since before `dom-gen`); no code or expectation changed.
//! - 2026-12-31T05:32:47Z @AI(typewright-v1 0.2.0 no scratch trees, on the owner's rulings "Data in, port at the edge (Recommended)", "Read fixtures + gate (Recommended)" and "Tracked fixture in place (Recommended)"): the library calls take `DiskFiles`, the disk adapter.

// The library's dependency is used by the library; the house marker keeps `unused_crate_dependencies` quiet for
// this test target.
extern crate hexser as _;
extern crate sha2 as _;
extern crate thiserror as _;

type Failure = std::boxed::Box<dyn std::error::Error>;

/// The repository root: the parent of `mutate/`.
fn repository() -> Result<std::path::PathBuf, Failure> {
  let manifest = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
  manifest
    .parent()
    .map(std::path::Path::to_path_buf)
    .ok_or_else(|| Failure::from("mutate/ has no parent directory"))
}

/// awk's count of the rows of a list: the shipped pre-flight's own selector (`!/^#/ && NF >= 6`).
fn awk_row_count(list: &std::path::Path) -> Result<usize, Failure> {
  let output = std::process::Command::new("awk")
    .args(["-F", "\t", "!/^#/ && NF >= 6 { n++ } END { print n + 0 }"])
    .arg(list)
    .output()?;
  if !output.status.success() {
    return Err(Failure::from(format!("awk failed on {}", list.display())));
  }
  Ok(String::from_utf8(output.stdout)?.trim().parse::<usize>()?)
}

/// The shipped awk rules applied to EVERY occurrence of `old` in `file`: the first output line is the count and
/// each following line is `k:kind` with kind `code`, `comment` or `test`. The comment rule is "the line, with
/// leading blanks removed, starts with `//`"; the test-module rule is "below the first line starting with
/// `mod tests {`". Both are copied from `mutate-all.sh`'s pre-flight.
const AWK_REPORT: &str = r#"
BEGIN { o = ENVIRON["MUT_OLD"]; n = 0; ts = 0 }
/^mod tests \{/ && !ts { ts = NR }
{ line[NR] = $0; l = $0; while ((i = index(l, o)) > 0) { n++; hitline[n] = NR; l = substr(l, i + length(o)) } }
END {
  print n
  for (k = 1; k <= n; k++) {
    t = line[hitline[k]]; sub(/^[ \t]+/, "", t)
    if (substr(t, 1, 2) == "//") print k ":comment"
    else if (ts && hitline[k] > ts) print k ":test"
    else print k ":code"
  }
}
"#;

/// Runs the shipped awk rules and returns the count and the per-occurrence kinds.
fn awk_report(file: &std::path::Path, old: &str) -> Result<(usize, Vec<String>), Failure> {
  let output = std::process::Command::new("awk")
    .arg(AWK_REPORT)
    .arg(file)
    .env("MUT_OLD", old)
    .output()?;
  if !output.status.success() {
    return Err(Failure::from(format!("awk failed on {}", file.display())));
  }
  let text = String::from_utf8(output.stdout)?;
  let mut lines = text.lines();
  let count = lines.next().unwrap_or("0").trim().parse::<usize>()?;
  Ok((count, lines.map(String::from).collect()))
}

fn kind_name(kind: typewright_mutate::code_position::CodePosition) -> &'static str {
  match kind {
    typewright_mutate::code_position::CodePosition::Code => "code",
    typewright_mutate::code_position::CodePosition::Comment => "comment",
    typewright_mutate::code_position::CodePosition::TestModule => "test",
  }
}

#[test]
fn every_list_has_the_row_count_the_shipped_awk_tool_sees() -> Result<(), Failure> {
  // Test: for each of the 20 gates, the Rust parse of its list has as many rows as awk's `NF >= 6` selector,
  // and no list is empty.
  // Justification: if the two disagreed on how many mutants a list holds, one of them would silently skip some;
  // and a gate whose list parsed to nothing would pass having tested nothing.
  let root = repository()?;
  let mut total = 0;
  for gate in typewright_mutate::gates::GATES.iter() {
    let list = root.join("scripts").join(gate.list);
    let rows =
      typewright_mutate::read_list::read_list(&typewright_mutate::disk_files::DiskFiles, &list)?;
    std::assert_eq!(rows.len(), awk_row_count(&list)?, "{}", gate.name);
    std::assert!(!rows.is_empty(), "the {} list is empty", gate.name);
    total += rows.len();
  }
  std::assert!(total > 0);
  Ok(())
}

#[test]
fn every_occurrence_of_every_fragment_is_counted_and_placed_like_the_shipped_tool()
-> Result<(), Failure> {
  // Test: for every row of every list, the Rust occurrence count equals awk's, the per-occurrence placement
  // (code, comment, test module) equals awk's for each occurrence, and the row's own occurrence is sound.
  // Justification: the plan's phase 1 check. The 593 rows were written against the awk rules; any difference in
  // how the Rust core counts or classifies would move a mutant to a different place than the one its author
  // chose. Comparing EVERY occurrence, not only the chosen one, also exercises the comment and test-module
  // rules on the many fragments that occur in comments and tests, where the chosen one never does.
  let root = repository()?;
  let mut rows_checked = 0;
  let mut occurrences_checked = 0;
  let mut not_code = 0;
  for gate in typewright_mutate::gates::GATES.iter() {
    let rows = typewright_mutate::read_list::read_list(
      &typewright_mutate::disk_files::DiskFiles,
      &root.join("scripts").join(gate.list),
    )?;
    for row in rows {
      let file = root.join(&row.file);
      let text = std::fs::read_to_string(&file)?;
      let (awk_count, awk_kinds) = awk_report(&file, &row.old)?;
      std::assert_eq!(
        typewright_mutate::occurrence_count::occurrence_count(&text, &row.old),
        awk_count,
        "{}: the count of `{}` in {}",
        row.label,
        row.old,
        row.file
      );
      let rust_kinds: Vec<String> = typewright_mutate::occurrences::occurrences(&text, &row.old)
        .enumerate()
        .map(|(index, position)| {
          let kind = typewright_mutate::classify_occurrence::classify_occurrence(&text, &position);
          format!("{}:{}", index + 1, kind_name(kind))
        })
        .collect();
      std::assert_eq!(
        rust_kinds,
        awk_kinds,
        "{}: the placement of each occurrence in {}",
        row.label,
        row.file
      );
      std::assert_eq!(
        typewright_mutate::fragment_check::check_fragment(&text, &row.old, row.occurrence),
        typewright_mutate::fragment_check::FragmentCheck::Sound,
        "{}: the chosen occurrence {} is not sound",
        row.label,
        row.occurrence
      );
      not_code += rust_kinds
        .iter()
        .filter(|kind| !kind.ends_with(":code"))
        .count();
      rows_checked += 1;
      occurrences_checked += awk_count;
    }
  }
  std::assert!(rows_checked > 0 && occurrences_checked >= rows_checked);
  println!(
    "mutate parity: {rows_checked} row(s) and {occurrences_checked} occurrence(s) counted and placed like the shipped tool ({not_code} of them in a comment or the test module)"
  );
  Ok(())
}
