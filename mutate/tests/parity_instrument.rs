//! The instrument's identity leaves out only modules the verdict path cannot reach.
//!
//! `INSTRUMENT_EXCLUDED` lists the orchestrator modules whose edits keep cached kills valid (Scott's ruling D3).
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
//! sources, so it is not part of the `mutate` gate's judge (SQUILLO_BOOK ch15 §320).
//!
//! Revision History
//! - 2026-10-28T00:40:00Z @AI(PRD-875-EXT P14 phase 3): NEW (a flat "no included module refers to an excluded one" search).
//! - 2026-10-28T15:50:00Z @AI(PRD-875-EXT P14 phase 4): computes REACHABILITY from the three entry points, over non-test code and exact `crate::name::` paths (the flat search could not hold once the core, which prints nothing, was separated from a shell of 47 modules that it must not refer to).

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
  let files = typewright_mutate::tree_files::tree_files(&root)?;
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
