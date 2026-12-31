//! LIVE: the real repository's receipt facts encode, decode and verify against themselves, and the counts are printed.
//!
//! The unit tests prove `receipt write` and `receipt verify` on fixture repositories; they cannot say whether the
//! receipt holds for THIS repository: its twenty gates, its real mutant lists, its corpora. This test measures the
//! live tree exactly as `receipt verify` does (`measure_receipt_facts`), builds the receipt those facts describe from
//! first principles (not through `receipt_build`: no ledger is read here), encodes it, decodes it, measures AGAIN, and
//! verifies the decoded receipt against the second measurement. It also cross-checks what it can from outside the
//! crate's own parser: each list's row count, note count and refusal count from the raw lines, its digest from
//! `sha256_hex` of the raw bytes, and the bash gate's tree from `tree_files` and `tree_hash`.
//!
//! It prints `mutate receipt: N gate(s), M row(s), S skipped`; `scripts/verify.sh` requires that line with
//! `, 0 skipped`. A gate is SKIPPED only when it reads data (the oracle) and the corpus directories the root crate's
//! tests write are absent (the precedent is `parity_keys.rs`, which measures a corpus only when it exists): a
//! skipped gate is counted and printed, never silent, and `verify.sh` refuses any skip. Every other failure FAILS.
//!
//! The second test, RLV2, reads the repository's `.gitignore` and requires that no line ignores the receipt's file
//! name: a receipt that `git add` cannot stage would make the push script commit a tree without its proof.
//!
//! The third test, RLV3, reads `GATES` and requires that no gate name and no list name is empty or holds a TAB, LF
//! or CR, and that no two gates share a name: the receipt writes them as TAB-separated plain lines, so a name that
//! carried one of those would make two different receipts the same bytes (or one receipt unreadable).
//!
//! Not part of the `mutate` gate's judge (it reads live files outside `mutate/` and runs `rustc -vV` and
//! `cargo -V`: the design book ch15 §320), like `parity_keys.rs`.
//!
//! Revision History
//! - 2026-11-06T19:45:27Z @AI(typewright-v1 P14 phase 5): NEW (RLV1, RLV2).
//! - 2026-11-06T20:14:52Z @AI(typewright-v1 P14 phase 5, orchestrator): RLV3 (the gate names and list names are fit for the receipt's line format; P1 section 3 promised a test over `GATES`).
//! - 2026-11-06T20:16:18Z @AI(typewright-v1 P14 phase 5, orchestrator): the live test was over the 50-line function limit; its encode, decode and verify half is now `round_trip_and_verify`. Every assertion is unchanged.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-07T14:43:25Z @AI(typewright-v1 REFUSED verdict, on the owner's ruling "REFUSED verdict (Recommended)"): the raw-list cross-check counts refusal declarations (`refuses ` notes) apart from the expected-survivor notes and requires them to be the refused rows, and the first-principles entry counts refused rows in `killed`, as `receipt_build` does: the printer list now declares three refusals. No other expectation changed.
//! - 2026-12-07T16:42:08Z @AI(typewright-v1 REFUSED record, on the owner's ruling "Add refusal record (Recommended)"): the first-principles receipt names one `refusal` line per declared refusal of the live tree (with a stand-in evidence, since no ledger is read), so it round-trips and verifies with the printer list's three refusals.
//! - 2026-12-14T07:56:45Z @AI(typewright-v1 0.2.0 Phase C P, on the owner's rulings "Sealed macros (Recommended)" and "New 20th gate (Recommended)"): the module doc counts the table's 20 gates, now the `backstop` gate is in it (it had said eighteen since before `dom-gen`); no code or expectation changed.
//! - 2026-12-31T05:32:47Z @AI(typewright-v1 0.2.0 no scratch trees, on the owner's rulings "Data in, port at the edge (Recommended)", "Read fixtures + gate (Recommended)" and "Tracked fixture in place (Recommended)"): the library calls take `DiskFiles`, the disk adapter; the unit tests it is set against use fixture repositories.

extern crate hexser as _;
extern crate sha2 as _;
extern crate thiserror as _;

type Failure = std::boxed::Box<dyn std::error::Error>;

/// The directories the oracle gate reads, relative to the repository: the root crate's tests write them. An
/// independent literal, on purpose (this test must not read the same constant as the code it checks).
const CORPUS_DIRECTORIES: [&str; 2] = [
  "target/tmp/typewright-corpus",
  "target/tmp/typewright-html-corpus",
];

/// The receipt's file name as this test knows it, independent of `receipt::FILE`.
const RECEIPT_FILE_NAME: &str = "mutation-receipt.txt";

fn repository() -> Result<std::path::PathBuf, Failure> {
  std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
    .parent()
    .map(std::path::Path::to_path_buf)
    .ok_or_else(|| Failure::from("mutate/ has no parent directory"))
}

/// The settings `receipt verify` resolves for this repository (the identity is the live orchestrator's).
fn live_settings(
  repository: &std::path::Path,
) -> Result<typewright_mutate::run_settings::RunSettings, Failure> {
  let options = typewright_mutate::options::Options {
    repository: repository.to_path_buf(),
    ..typewright_mutate::options::Options::default()
  };
  typewright_mutate::resolve_settings::resolve_settings(
    &typewright_mutate::disk_files::DiskFiles,
    &options,
    true,
  )
  .map_err(Failure::from)
}

/// Whether `gate` can be measured here: a gate that reads data needs the corpus directories to exist.
fn measurable(repository: &std::path::Path, gate: &typewright_mutate::gate::Gate) -> bool {
  gate.reads.is_empty()
    || CORPUS_DIRECTORIES
      .iter()
      .all(|directory| repository.join(directory).is_dir())
}

fn measure(
  settings: &typewright_mutate::run_settings::RunSettings,
  table: &[typewright_mutate::gate::Gate],
) -> Result<typewright_mutate::receipt_facts::Facts, Failure> {
  let (facts, _roots) = typewright_mutate::measure_receipt_facts::measure_receipt_facts(
    &typewright_mutate::disk_files::DiskFiles,
    settings,
    table,
  )?;
  Ok(facts)
}

/// The receipt entry one gate's facts describe, worked out here from the facts and nothing else.
fn entry_of(
  facts: &typewright_mutate::gate_facts::GateFacts,
) -> typewright_mutate::gate_entry::GateEntry {
  let count = |wanted: typewright_mutate::row_verdict::RowVerdict| {
    facts
      .rows
      .iter()
      .filter(|(_, _, verdict)| *verdict == wanted)
      .count()
  };
  typewright_mutate::gate_entry::GateEntry {
    name: facts.name.clone(),
    list: facts.list.clone(),
    list_digest: facts.list_digest.clone(),
    base: facts.base.clone(),
    rows: facts.rows.len(),
    killed: count(typewright_mutate::row_verdict::RowVerdict::Killed)
      + count(typewright_mutate::row_verdict::RowVerdict::Refused),
    expected: count(typewright_mutate::row_verdict::RowVerdict::Expected),
    judged_by: match &facts.tree {
      Some(tree) => typewright_mutate::judged_by::JudgedBy::Bash { tree: tree.clone() },
      None => typewright_mutate::judged_by::JudgedBy::Runner,
    },
    row_digest: typewright_mutate::row_digest::row_digest(&facts.rows),
  }
}

/// What the raw list says, counted without `parse_list`: its rows, the rows that carry a note other than a refusal
/// declaration, the rows whose note is one (it begins `refuses `), and the SHA-256 of its bytes.
fn raw_list(
  repository: &std::path::Path,
  list: &str,
) -> Result<(usize, usize, usize, String), Failure> {
  let bytes = std::fs::read(repository.join("scripts").join(list))
    .map_err(|error| Failure::from(format!("cannot read scripts/{list}: {error}")))?;
  let text = String::from_utf8(bytes.clone())
    .map_err(|_| Failure::from(format!("scripts/{list} is not UTF-8")))?;
  let rows: Vec<&str> = text
    .split('\n')
    .filter(|line| !line.trim().is_empty() && !line.starts_with('#'))
    .collect();
  let notes: Vec<&str> = rows
    .iter()
    .filter_map(|line| line.splitn(6, '\t').nth(5))
    .filter(|note| *note != "-")
    .collect();
  let refusals = notes
    .iter()
    .filter(|note| note.starts_with("refuses "))
    .count();
  Ok((
    rows.len(),
    notes.len() - refusals,
    refusals,
    typewright_mutate::digest::sha256_hex(&bytes),
  ))
}

/// One gate's facts agree with its raw list: the row count, the expected (noted) count and the list digest.
fn check_against_the_list(
  repository: &std::path::Path,
  gate: &typewright_mutate::gate_facts::GateFacts,
) -> Result<(), Failure> {
  let (rows, noted, refusals, digest) = raw_list(repository, &gate.list)?;
  let refused = gate
    .rows
    .iter()
    .filter(|(_, _, verdict)| *verdict == typewright_mutate::row_verdict::RowVerdict::Refused)
    .count();
  let expected = gate
    .rows
    .iter()
    .filter(|(_, _, verdict)| *verdict == typewright_mutate::row_verdict::RowVerdict::Expected)
    .count();
  std::assert!(!gate.rows.is_empty(), "{}: the list has no rows", gate.name);
  std::assert_eq!(gate.rows.len(), rows, "{}: rows", gate.name);
  std::assert_eq!(
    expected,
    noted,
    "{}: the rows with a note are the expected ones",
    gate.name
  );
  std::assert_eq!(
    refused,
    refusals,
    "{}: the rows with a refusal declaration are the refused ones",
    gate.name
  );
  std::assert_eq!(
    gate.list_digest.as_str(),
    digest.as_str(),
    "{}: list digest",
    gate.name
  );
  Ok(())
}

/// Only the bash gate carries a tree, and it is the hash of `mutate/`'s package layout.
fn check_the_bash_tree(
  repository: &std::path::Path,
  facts: &typewright_mutate::receipt_facts::Facts,
) -> Result<(), Failure> {
  let files = typewright_mutate::tree_files::tree_files(
    &typewright_mutate::disk_files::DiskFiles,
    &repository.join("mutate"),
  )?;
  let measured = typewright_mutate::tree_hash::tree_hash(&files);
  let with_tree: Vec<(&str, Option<&typewright_mutate::key::Key>)> = facts
    .gates
    .iter()
    .filter(|gate| gate.tree.is_some())
    .map(|gate| (gate.name.as_str(), gate.tree.as_ref()))
    .collect();
  std::assert_eq!(
    with_tree,
    [(
      typewright_mutate::select_gates::BASH_ONLY_GATE,
      Some(&measured)
    )]
  );
  Ok(())
}

/// The receipt `facts` describe encodes, decodes to itself and re-encodes to the same bytes; a second measurement
/// equals the first and verifies the decoded receipt with no problem; another instrument does not verify it.
fn round_trip_and_verify(
  settings: &typewright_mutate::run_settings::RunSettings,
  table: &[typewright_mutate::gate::Gate],
  facts: &typewright_mutate::receipt_facts::Facts,
) -> Result<typewright_mutate::receipt::Receipt, Failure> {
  let receipt = typewright_mutate::receipt::Receipt {
    instrument: facts.instrument.clone(),
    toolchain: facts.toolchain.clone(),
    gates: facts.gates.iter().map(entry_of).collect(),
    refusals: facts
      .gates
      .iter()
      .flat_map(|gate| {
        gate.refusals.iter().map(|(label, key, refusal)| {
          typewright_mutate::refusal_entry::RefusalEntry {
            gate: gate.name.clone(),
            label: label.clone(),
            key: key.clone(),
            refusal: refusal.clone(),
            // No ledger is read here, so the evidence is a stand-in: verify names evidence, it never recomputes it.
            evidence: typewright_mutate::key::Key::of(label.as_bytes()),
          }
        })
      })
      .collect(),
  };
  let text = typewright_mutate::receipt_encode::receipt_encode(&receipt, table)?;
  let decoded = typewright_mutate::receipt_decode::receipt_decode(text.as_bytes(), table)?;
  std::assert_eq!(decoded, receipt, "decode(encode(r)) is r");
  std::assert_eq!(
    typewright_mutate::receipt_encode::receipt_encode(&decoded, table)?,
    text,
    "encode(decode(t)) is t"
  );
  let again = measure(settings, table)?;
  std::assert_eq!(&again, facts, "measuring twice gives the same facts");
  let problems = typewright_mutate::receipt_verify::receipt_verify(&decoded, &again);
  std::assert!(
    problems.is_empty(),
    "{}",
    problems
      .iter()
      .map(ToString::to_string)
      .collect::<Vec<_>>()
      .join("\n")
  );
  let other = typewright_mutate::receipt_facts::Facts {
    instrument: typewright_mutate::key::Key::of(b"a different orchestrator"),
    ..again
  };
  std::assert!(
    !typewright_mutate::receipt_verify::receipt_verify(&decoded, &other).is_empty(),
    "a receipt must not verify against another instrument"
  );
  Ok(receipt)
}

#[test]
fn the_live_trees_facts_encode_decode_and_verify_against_themselves_and_the_counts_are_printed()
-> Result<(), Failure> {
  // Test: the live repository's facts (every gate whose data exists) give a receipt that encodes, decodes to the
  // same receipt and encodes again to the same bytes; a second measurement equals the first and verifies the
  // decoded receipt with no problem; a different instrument makes it fail; each list's rows, notes and digest and
  // the bash gate's tree agree with what this test works out from the raw files; the counts are printed.
  // Justification: the unit tests use fixture repositories. Only this one measures the real lists and roots, so
  // it is what stops a receipt that cannot describe this repository (a list the parser refuses, a root that cannot
  // be hashed, a receipt over the size limit) from being found for the first time by the push script.
  let repository = repository()?;
  let settings = live_settings(&repository)?;
  let table: Vec<typewright_mutate::gate::Gate> = typewright_mutate::gates::GATES
    .iter()
    .copied()
    .filter(|gate| measurable(&repository, gate))
    .collect();
  let skipped = typewright_mutate::gates::GATES.len() - table.len();
  let facts = measure(&settings, &table)?;
  std::assert_eq!(
    facts
      .gates
      .iter()
      .map(|gate| gate.name.as_str())
      .collect::<Vec<_>>(),
    table.iter().map(|gate| gate.name).collect::<Vec<_>>(),
    "one entry per measurable gate, in table order"
  );
  for gate in &facts.gates {
    check_against_the_list(&repository, gate)?;
  }
  check_the_bash_tree(&repository, &facts)?;
  let receipt = round_trip_and_verify(&settings, &table, &facts)?;
  let rows: usize = receipt.gates.iter().map(|gate| gate.rows).sum();
  println!(
    "mutate receipt: {} gate(s), {rows} row(s), {skipped} skipped",
    receipt.gates.len()
  );
  Ok(())
}

/// Whether the `.gitignore` line `line` would ignore a FILE named `name` at the repository root.
///
/// A simplified reading of gitignore, enough for a root-level file: a blank line, a comment and a negation ignore
/// nothing; a pattern ending in `/` is for directories only; a leading `/` or `**/` is dropped; a pattern with a
/// `/` left in it names a path below the root; the rest is a glob of `*` and `?`. A character class or an escape is
/// not evaluated and is reported as a match, so that a line this check cannot read is looked at by a person.
fn ignores(line: &str, name: &str) -> bool {
  let pattern = line.trim_end();
  let blank_comment_negation_or_directory = pattern.is_empty()
    || pattern.starts_with('#')
    || pattern.starts_with('!')
    || pattern.ends_with('/');
  if blank_comment_negation_or_directory {
    return false;
  }
  let pattern = pattern.strip_prefix('/').unwrap_or(pattern);
  let pattern = pattern.strip_prefix("**/").unwrap_or(pattern);
  if pattern.contains('[') || pattern.contains('\\') {
    return true;
  }
  if pattern.contains('/') {
    return false;
  }
  glob(
    &pattern.chars().collect::<Vec<_>>(),
    &name.chars().collect::<Vec<_>>(),
  )
}

/// `*` matches any run of characters and `?` any one; every other character matches itself.
fn glob(pattern: &[char], text: &[char]) -> bool {
  match pattern.split_first() {
    None => text.is_empty(),
    Some((first, rest)) => match *first {
      '*' => (0..=text.len()).any(|skip| glob(rest, &text[skip..])),
      '?' => !text.is_empty() && glob(rest, &text[1..]),
      other => text.first() == Some(&other) && glob(rest, &text[1..]),
    },
  }
}

#[test]
fn the_receipt_file_name_is_not_ignored_by_the_repositorys_gitignore() -> Result<(), Failure> {
  // Test: first the matcher is checked on hand-made lines (a pattern that would ignore the receipt does, one that
  // would not does not); then no line of the repository's `.gitignore` ignores `receipt::FILE`, or the independent
  // literal `mutation-receipt.txt`.
  // Justification: the receipt is committed. A pattern such as `*.txt` or `mutation-*` would make `git add` refuse
  // it (or the push script commit a tree without its proof), and nothing else would say why. The matcher's own
  // checks come first so that this test cannot pass because the matcher never matches anything.
  let name = RECEIPT_FILE_NAME;
  for line in [
    "*.txt",
    "mutation-receipt.txt",
    "/mutation-receipt.txt",
    "mutation-*",
    "mutation-receipt.tx?",
    "**/mutation-receipt.txt",
    "[m]utation-receipt.txt",
  ] {
    std::assert!(ignores(line, name), "the matcher misses `{line}`");
  }
  for line in [
    "target/",
    ".gate/",
    "wip/",
    "*.json",
    "mutation-receipt.json",
    "# mutation-receipt.txt",
    "!mutation-receipt.txt",
    "docs/mutation-receipt.txt",
    "mutation-receipt.txt/",
    "",
  ] {
    std::assert!(!ignores(line, name), "the matcher wrongly takes `{line}`");
  }
  let text = std::fs::read_to_string(repository()?.join(".gitignore"))
    .map_err(|error| Failure::from(format!("cannot read the repository's .gitignore: {error}")))?;
  for file in [typewright_mutate::receipt::FILE, RECEIPT_FILE_NAME] {
    std::assert!(
      !file.contains('/') && !file.is_empty(),
      "the receipt is a bare file name at the repository root, not `{file}`"
    );
    let hits: Vec<&str> = text.lines().filter(|line| ignores(line, file)).collect();
    std::assert!(
      hits.is_empty(),
      "`{file}` is ignored by .gitignore line(s): {hits:?}"
    );
  }
  Ok(())
}

#[test]
fn no_gate_or_list_name_holds_a_tab_or_line_break_none_is_empty_and_gate_names_are_unique() {
  // Test: for every gate in `GATES`, its name and its list name are non-empty and hold no TAB, LF or CR; no two
  // gates have the same name. The check is made on hand-made strings first, so it cannot pass by never looking.
  // Justification: the receipt is plain lines with TAB-separated fields (P1 section 3). Its injectivity (distinct
  // receipts are distinct bytes, and every accepted text is the encoding of what it decodes to) rests on no name
  // carrying a separator, and a duplicate gate name is refused by the decoder, so a table with one would make
  // every receipt unreadable. Nothing else in the crate asserts it of the table itself.
  let fit = |text: &str| !text.is_empty() && !text.contains(['\t', '\n', '\r']);
  for text in ["host-core", "mutants-host.tsv", "a b", "x"] {
    std::assert!(fit(text), "the check refuses `{text}`, which is fit");
  }
  for text in ["", "a\tb", "a\nb", "a\rb", "\t", "\n", "\r"] {
    std::assert!(!fit(text), "the check accepts {text:?}, which is not fit");
  }
  let mut seen: Vec<&str> = Vec::new();
  for gate in &typewright_mutate::gates::GATES {
    std::assert!(
      fit(gate.name),
      "gate name {:?} is not fit for a receipt line",
      gate.name
    );
    std::assert!(
      fit(gate.list),
      "gate `{}`: list name {:?} is not fit for a receipt line",
      gate.name,
      gate.list
    );
    std::assert!(
      !seen.contains(&gate.name),
      "gate name `{}` appears twice",
      gate.name
    );
    seen.push(gate.name);
  }
  std::assert_eq!(seen.len(), typewright_mutate::gates::GATES.len());
}
