//! The instrument's identity leaves out only modules the verdict path cannot reach.
//!
//! `INSTRUMENT_EXCLUDED` lists the orchestrator modules whose edits keep cached kills valid (the owner's ruling D3).
//! That is sound only while none of them is part of the code that decides what is served, run and recorded. This test
//! reads the real `mutate/src`, follows every `crate::name::` path in NON-TEST code from the three entry points that
//! produce or consume a cached fact (`run_gate`, `instrument_for`, `ambient_from_process`), and fails if:
//! - an excluded name has no `src/<name>.rs` (a stale entry excludes nothing and hides that it does);
//! - an excluded module is reachable from those entry points: the answer is then to take it OFF the list, which only
//!   ever makes the identity wider and the cache more cautious;
//! - what remains of `lib.rs` after normalisation still declares an excluded module.
//!
//! It is a text scan and says so: it follows `crate::name::` paths (this crate uses no `use`), cuts each file at its
//! first `#[cfg(test)]`, and over-reports. It cannot see a verdict reached by a path it does not parse. It reads live
//! sources, so it is not part of the `mutate` gate's judge (the design book ch15 §320).
//!
//! Revision History
//! - 2026-10-28T00:40:00Z @AI(typewright-v1 P14 phase 3): NEW (a flat "no included module refers to an excluded one" search).
//! - 2026-10-28T15:50:00Z @AI(typewright-v1 P14 phase 4): computes REACHABILITY from the three entry points, over non-test code and exact `crate::name::` paths (the flat search could not hold once the core, which prints nothing, was separated from a shell of 47 modules that it must not refer to).
//! - 2026-11-06T19:46:16Z @AI(typewright-v1 P14 phase 5): ADDED `editing_any_excluded_module_leaves_the_identity_unchanged_and_editing_an_included_one_changes_it` and `the_excluded_list_has_no_name_twice` at the end of the file (no existing line changed): the 26 receipt modules must be excluded, and editing ANY excluded module (so every receipt module) must leave the orchestrator identity as it was. This replaces the plan's "identity pinned before and after the phase" test, which cannot hold because the exclusion list and `lib.rs` are themselves hashed (the identity moves once, by design).
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-31T05:32:47Z @AI(typewright-v1 0.2.0 no scratch trees, on the owner's rulings "Data in, port at the edge (Recommended)", "Read fixtures + gate (Recommended)" and "Tracked fixture in place (Recommended)"): the library calls take `DiskFiles`, the disk adapter.

extern crate hexser as _;
extern crate sha2 as _;
extern crate thiserror as _;

type Failure = std::boxed::Box<dyn std::error::Error>;

/// The entry points that decide what is served, run and recorded, and produce the key's inputs.
const SEEDS: [&str; 3] = ["run_gate", "instrument_for", "ambient_from_process"];

/// The module names `text` refers to by `crate::name::`, in non-test code.
fn references(text: &str) -> std::collections::BTreeSet<String> {
  let code = text.split("\n#[cfg(test)]").next().unwrap_or(text);
  let mut found = std::collections::BTreeSet::new();
  let mut rest = code;
  while let Some(at) = rest.find("crate::") {
    rest = &rest[at + "crate::".len()..];
    let name: String = rest
      .chars()
      .take_while(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || *c == '_')
      .collect();
    if !name.is_empty() && rest[name.len()..].starts_with("::") {
      found.insert(name);
    }
  }
  found
}

#[test]
fn the_excluded_modules_exist_and_the_verdict_path_cannot_reach_them() -> Result<(), Failure> {
  // Test: every excluded name has a source file; the set of modules reachable from the three entry points
  // contains none of them; the normalised `lib.rs` declares none of them; and the identity of the live tree is the
  // same twice.
  // Justification: it is the guard D3 named. An excluded module that the verdict path reaches could change what a
  // verdict means without changing the identity.
  let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
  let files =
    typewright_mutate::tree_files::tree_files(&typewright_mutate::disk_files::DiskFiles, &root)?;
  let excluded = typewright_mutate::instrument_excluded::INSTRUMENT_EXCLUDED;
  let mut by_module: std::collections::BTreeMap<String, std::collections::BTreeSet<String>> =
    std::collections::BTreeMap::new();
  for (path, bytes) in files
    .iter()
    .filter(|(path, _)| path.starts_with("src/") && path.ends_with(".rs"))
  {
    let name = path
      .trim_start_matches("src/")
      .trim_end_matches(".rs")
      .to_string();
    let text = String::from_utf8(bytes.clone())
      .map_err(|_| Failure::from(format!("{path} is not UTF-8")))?;
    by_module.insert(name, references(&text));
  }
  let mut problems: Vec<String> = Vec::new();
  for name in excluded {
    if !by_module.contains_key(name) {
      problems.push(format!(
        "`{name}` is excluded but src/{name}.rs does not exist"
      ));
    }
  }
  let mut reachable: std::collections::BTreeSet<String> =
    SEEDS.iter().map(|seed| seed.to_string()).collect();
  let mut frontier: Vec<String> = reachable.iter().cloned().collect();
  while let Some(module) = frontier.pop() {
    for next in by_module.get(&module).into_iter().flatten() {
      if reachable.insert(next.clone()) {
        frontier.push(next.clone());
      }
    }
  }
  for seed in SEEDS {
    if !by_module.contains_key(seed) {
      problems.push(format!(
        "the entry point `{seed}` has no src/{seed}.rs: the guard is looking at nothing"
      ));
    }
  }
  for name in excluded {
    if reachable.contains(name) {
      problems.push(format!(
        "`{name}` is reachable from the verdict path: take it off INSTRUMENT_EXCLUDED"
      ));
    }
  }
  let lib = files
    .iter()
    .find(|(path, _)| path == "src/lib.rs")
    .map(|(_, bytes)| String::from_utf8_lossy(bytes).into_owned())
    .ok_or_else(|| Failure::from("no src/lib.rs"))?;
  let normalised = typewright_mutate::normalized_lib::normalized_lib(&lib, &excluded);
  for name in excluded {
    if normalised.contains(&format!("pub mod {name};")) {
      problems.push(format!(
        "the normalised lib.rs still declares the excluded module `{name}`"
      ));
    }
  }
  std::assert!(problems.is_empty(), "{}", problems.join("\n"));
  std::assert_eq!(
    typewright_mutate::instrument_identity::instrument_identity(&files, &excluded),
    typewright_mutate::instrument_identity::instrument_identity(&files, &excluded)
  );
  let included = by_module.len() - excluded.len();
  println!(
    "mutate instrument: {included} included source file(s) checked, {} module(s) excluded and unreachable from the verdict path ({} reachable)",
    excluded.len(),
    reachable.len()
  );
  Ok(())
}

#[test]
fn the_reference_scan_reads_exact_paths_in_non_test_code_only() {
  // Test: `crate::a::f()` and `crate::b_2::T` are found; `run_command::run_command` is NOT read as `command` (a
  // substring of another module's name); a reference after `#[cfg(test)]` is ignored; `crate::` followed by nothing
  // useful (`crate::x` with no second `::`) is ignored.
  // Justification: the first version of this check matched `command::` inside `run_command::`, which flagged the
  // core for referring to the shell. The scan's precision is what makes the guard usable at all.
  let found = references(
    "let _ = crate::a::f();\nlet t: crate::b_2::T = x;\nlet _ = crate::run_command::run_command();\nlet y = crate::x;\n\n#[cfg(test)]\nmod tests { fn t() { crate::hidden::f(); } }\n",
  );
  std::assert_eq!(
    found.iter().map(String::as_str).collect::<Vec<_>>(),
    ["a", "b_2", "run_command"]
  );
}

/// The modules phase 5 (the mutation receipt) added, by the independent list the contract fixes (P3 section 1):
/// all of them are verdict-neutral and must be excluded from the identity.
const RECEIPT_MODULES: [&str; 26] = [
  "bash_evidence",
  "bash_summary",
  "gate_entry",
  "gate_facts",
  "gate_facts_of",
  "judged_by",
  "measure_receipt_facts",
  "receipt",
  "receipt_build",
  "receipt_check",
  "receipt_decode",
  "receipt_encode",
  "receipt_exit",
  "receipt_facts",
  "receipt_gate_clear",
  "receipt_problem",
  "receipt_put",
  "receipt_read",
  "receipt_shape",
  "receipt_tree_moved",
  "receipt_verify",
  "receipt_verify_command",
  "receipt_write_command",
  "render_receipt_summary",
  "row_digest",
  "row_verdict",
];

/// Included modules the verdict path runs through: editing one must move the identity.
const INCLUDED_MODULES: [&str; 3] = ["key", "run_gate", "measure_gate"];

/// `files` with the bytes of `path` changed (a line appended); the file must be there.
fn with_edit(files: &[(String, Vec<u8>)], path: &str) -> Result<Vec<(String, Vec<u8>)>, Failure> {
  if !files.iter().any(|(name, _)| name == path) {
    return Err(Failure::from(format!("there is no {path} to edit")));
  }
  Ok(
    files
      .iter()
      .map(|(name, bytes)| {
        let mut edited = bytes.clone();
        if name == path {
          edited.extend_from_slice(b"\n// edited by the identity test\n");
        }
        (name.clone(), edited)
      })
      .collect(),
  )
}

#[test]
fn editing_any_excluded_module_leaves_the_identity_unchanged_and_editing_an_included_one_changes_it()
-> Result<(), Failure> {
  // Test: the 26 receipt modules are all on `INSTRUMENT_EXCLUDED`; for every excluded module (the receipt ones
  // included) appending a line to its `src/<name>.rs` leaves `instrument_identity` equal to what it was; for
  // `key`, `run_gate` and `measure_gate`, which are not excluded, the same edit changes it.
  // Justification: the receipt modules exist only to describe and check a measurement, so editing one must never
  // re-key the 17 runner gates and discard their cached kills (P1 F2/CD-1: the identity moves ONCE when the
  // exclusion list and `lib.rs` change, and never again for an edit to a receipt module). This replaces the plan's
  // "identity pinned before and after the phase", which cannot hold. The second half stops the first from passing
  // because the edit never reaches the hash: an included module's edit must be seen.
  let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
  let files =
    typewright_mutate::tree_files::tree_files(&typewright_mutate::disk_files::DiskFiles, &root)?;
  let excluded = typewright_mutate::instrument_excluded::INSTRUMENT_EXCLUDED;
  let before = typewright_mutate::instrument_identity::instrument_identity(&files, &excluded);
  let missing: Vec<&str> = RECEIPT_MODULES
    .iter()
    .copied()
    .filter(|name| !excluded.contains(name))
    .collect();
  std::assert!(
    missing.is_empty(),
    "receipt module(s) not on INSTRUMENT_EXCLUDED: {missing:?}"
  );
  let mut moved: Vec<&str> = Vec::new();
  for name in excluded {
    let edited = with_edit(&files, &format!("src/{name}.rs"))?;
    if typewright_mutate::instrument_identity::instrument_identity(&edited, &excluded) != before {
      moved.push(name);
    }
  }
  std::assert!(
    moved.is_empty(),
    "editing an excluded module moved the identity: {moved:?}"
  );
  for name in INCLUDED_MODULES {
    std::assert!(
      !excluded.contains(&name),
      "`{name}` decides a verdict and must stay included"
    );
    let edited = with_edit(&files, &format!("src/{name}.rs"))?;
    std::assert_ne!(
      typewright_mutate::instrument_identity::instrument_identity(&edited, &excluded),
      before,
      "editing `{name}` must change the identity"
    );
  }
  Ok(())
}

#[test]
fn the_excluded_list_has_no_name_twice() {
  // Test: no name appears twice in `INSTRUMENT_EXCLUDED`, and none is empty.
  // Justification: the list was 47 names and gains 26 in one edit by hand; a name written twice excludes nothing
  // more and hides that another was meant (a forgotten module would then show as one more included file, which is
  // the safe direction, but the list's length would no longer say how many modules it covers).
  let excluded = typewright_mutate::instrument_excluded::INSTRUMENT_EXCLUDED;
  let mut seen = std::collections::BTreeSet::new();
  let twice: Vec<&str> = excluded
    .iter()
    .copied()
    .filter(|name| !seen.insert(*name))
    .collect();
  std::assert!(
    twice.is_empty(),
    "named twice in INSTRUMENT_EXCLUDED: {twice:?}"
  );
  std::assert!(excluded.iter().all(|name| !name.is_empty()));
}
