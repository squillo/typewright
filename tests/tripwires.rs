//! The tripwires (TW-10 E5, the ENV-BIFURCATION plan's §10.2 M1 to M3): what must never have been written.
//!
//! The typed layer refuses a DOM read where a script has no DOM, and the audit refuses it where Rust cannot say it.
//! These three refuse what neither guard sees, because it is not a program at all: a dependency that reaches the
//! file system or the web, a host member spelled for Node, a Node or file-system capability, and a table row that
//! spells a name instead of citing its const. Each is a Rust test that reads the resolver's own output or the
//! crate's own source; no shell tooling is added. Each has a must-fail arm: the same check, fed one wrong input,
//! reds, so a check that could never fail proves nothing.
//!
//! Revision History
//! - 2026-11-20T15:11:24Z @AI(PRD-875-EXT TW-10 E5, the tripwires): NEW. M1 (the forbidden closure), M2 (no Node or file-system spelling or capability) and M3 (the table cites its consts); M4 is the presence cell in `hex_graph.rs`.

// The crate's other dependencies are not exercised here; the house marker keeps
// `unused_crate_dependencies` (workspace `warn`) quiet for this test target.
extern crate hexser as _;
extern crate proptest as _;
extern crate serde_json as _;
extern crate squillo_neutrality_guard as _;
extern crate thiserror as _;
extern crate trybuild as _;
extern crate unicode_ident as _;
extern crate unicode_normalization as _;
// Present only when the optional parse-only `syntax` feature is on (an `--all-features` leg).
#[cfg(feature = "syntax")]
extern crate boa_ast as _;
#[cfg(feature = "syntax")]
extern crate boa_interner as _;
#[cfg(feature = "syntax")]
extern crate boa_parser as _;
// Present only when the optional `serde-trace` feature is on (an `--all-features` leg).
#[cfg(feature = "serde-trace")]
extern crate serde as _;
#[cfg(feature = "serde-trace")]
extern crate serde_reflection as _;

/// The crates the core's default build may never reach (M1). The web bindings are forbidden by the charter. The
/// rest were measured from this crate's `Cargo.lock` on 2026-11-20: every crate it holds that reaches the file system
/// (`glob`, `tempfile`), a process (`wait-timeout`, `rusty-fork`), the operating system (`libc`, `rustix`,
/// `linux-raw-sys`, `errno`, `windows-sys`, `windows-link`, `winapi-util`, `r-efi`), its entropy (`getrandom`) or its
/// terminal (`termcolor`). Each arrives only through a dev or an optional dependency.
const FORBIDDEN: [&str; 17] = [
  "web-sys",
  "js-sys",
  "wasm-bindgen",
  "glob",
  "tempfile",
  "wait-timeout",
  "rusty-fork",
  "libc",
  "rustix",
  "linux-raw-sys",
  "errno",
  "windows-sys",
  "windows-link",
  "winapi-util",
  "r-efi",
  "getrandom",
  "termcolor",
];

/// The spellings of Node's module system, its globals and its file-system and process calls (M2): no host member
/// may be one.
const NODE_SPELLINGS: [&str; 24] = [
  "require",
  "module",
  "exports",
  "process",
  "Buffer",
  "__dirname",
  "__filename",
  "global",
  "fs",
  "path",
  "os",
  "child_process",
  "readFile",
  "readFileSync",
  "writeFile",
  "writeFileSync",
  "existsSync",
  "mkdirSync",
  "spawn",
  "exec",
  "execSync",
  "setImmediate",
  "Deno",
  "Bun",
];

/// The names a Node or file-system capability would have (M2), lowercased with no separators.
const NODE_CAPABILITIES: [&str; 6] = ["fs", "filesystem", "node", "nodejs", "process", "os"];

/// The names of the crate's non-optional `[dependencies]`, in the order the manifest lists them.
fn default_dependencies(manifest: &str) -> std::vec::Vec<&str> {
  manifest
    .lines()
    .skip_while(|line| *line != "[dependencies]")
    .skip(1)
    .take_while(|line| !line.starts_with('['))
    .filter(|line| !line.trim().is_empty() && !line.starts_with('#'))
    .filter(|line| !line.contains("optional = true"))
    .filter_map(|line| line.split_once(" = ").map(|(name, _)| name.trim()))
    .collect()
}

/// Every package `lock` resolves, by name, with the names of the packages it depends on.
fn lock_edges(lock: &str) -> std::collections::BTreeMap<&str, std::collections::BTreeSet<&str>> {
  let mut edges: std::collections::BTreeMap<&str, std::collections::BTreeSet<&str>> =
    std::collections::BTreeMap::new();
  for package in lock.split("[[package]]\n").skip(1) {
    let name = package
      .lines()
      .find_map(|line| line.strip_prefix("name = \""))
      .and_then(|rest| rest.strip_suffix('"'));
    let std::option::Option::Some(name) = name else {
      continue;
    };
    let depends = package
      .lines()
      .skip_while(|line| *line != "dependencies = [")
      .skip(1)
      .take_while(|line| *line != "]")
      .filter_map(|line| line.trim().strip_prefix('"'))
      .filter_map(|entry| entry.split([' ', '"']).next());
    edges.entry(name).or_default().extend(depends);
  }
  edges
}

/// Every package reachable in `lock` from `roots`, the roots included. A name the lock resolves twice (two
/// versions) is walked through both, so the closure is never smaller than any build's.
fn closure<'l>(lock: &'l str, roots: &[&'l str]) -> std::collections::BTreeSet<&'l str> {
  let edges = lock_edges(lock);
  let mut reached = std::collections::BTreeSet::new();
  let mut pending: std::vec::Vec<&str> = roots.to_vec();
  while let std::option::Option::Some(name) = pending.pop() {
    if reached.insert(name) {
      pending.extend(edges.get(name).into_iter().flatten().copied());
    }
  }
  reached
}

/// The names in `forbidden` that `reached` holds, in `forbidden`'s order.
fn forbidden_in<'f>(
  reached: &std::collections::BTreeSet<&str>,
  forbidden: &[&'f str],
) -> std::vec::Vec<&'f str> {
  forbidden
    .iter()
    .copied()
    .filter(|name| reached.contains(name))
    .collect()
}

/// The lines of the capability table's body (`capability_members`, up to `capability_of`) that hold a string
/// literal.
fn literal_rows(source: &str) -> std::vec::Vec<&str> {
  source
    .lines()
    .skip_while(|line| !line.starts_with("pub const fn capability_members("))
    .take_while(|line| !line.starts_with("pub fn capability_of("))
    .filter(|line| line.contains('"'))
    .collect()
}

/// Whether `name` is a Node or file-system capability's name, read without case or separators.
fn names_a_node_capability(name: &str) -> bool {
  let folded: std::string::String = name
    .chars()
    .filter(char::is_ascii_alphanumeric)
    .map(|letter| letter.to_ascii_lowercase())
    .collect();
  NODE_CAPABILITIES.contains(&folded.as_str())
}

/// Every name the capability table holds, which is every `host_member` const (pinned by `capability_members`'s own
/// count test).
fn host_member_names() -> std::vec::Vec<&'static str> {
  typewright::domain::environment::capability::Capability::ALL
    .into_iter()
    .flat_map(|capability| {
      typewright::domain::environment::capability_members::capability_members(capability)
        .iter()
        .copied()
    })
    .collect()
}

#[test]
fn the_default_build_reaches_no_web_file_system_or_host_crate() {
  // Test: walking `Cargo.lock` from the manifest's five non-optional dependencies reaches `hexser`, `serde_json` and
  // `indexmap` (a dependency of a dependency) and none of the seventeen forbidden crates; and the same walk, with
  // `indexmap` added to the forbidden input, reports `indexmap`.
  // Justification: the core is the pure half (no DOM, no file system, no host crate, §527); the lock is the
  // resolver's own answer, so a dependency that would reach one reds here before any code uses it. The last
  // assertion is the must-fail arm: a list the closure could never hold would prove nothing.
  let manifest = include_str!("../Cargo.toml");
  let lock = include_str!("../Cargo.lock");
  let roots = default_dependencies(manifest);
  std::assert_eq!(
    roots,
    [
      "hexser",
      "serde_json",
      "thiserror",
      "unicode-ident",
      "unicode-normalization"
    ]
  );
  let reached = closure(lock, &roots);
  for expected in ["hexser", "serde_json", "indexmap"] {
    std::assert!(
      reached.contains(expected),
      "{expected} is not reached: {reached:?}"
    );
  }
  std::assert_eq!(
    forbidden_in(&reached, &FORBIDDEN),
    std::vec::Vec::<&str>::new()
  );
  let mut widened = FORBIDDEN.to_vec();
  widened.push("indexmap");
  std::assert_eq!(forbidden_in(&reached, &widened), ["indexmap"]);
}

#[test]
fn no_host_member_is_spelled_for_node_and_no_capability_is_node_or_the_file_system() {
  // Test: none of the host members the capability table holds is one of the 24 Node spellings, and no
  // `Capability`, by its variant name or by the name a refusal spells, is a Node or file-system capability; while
  // `FileSystem` and `node` would be read as one.
  // Justification: the frontend half never reaches a file system (the plan's negative space): a Node consumer is a
  // new last-position variant on its own flag and Scott's per-edit word, never a name that slips in. The last two
  // assertions are the must-fail arm: a predicate that matched nothing would pass anything.
  let names = host_member_names();
  std::assert!(names.len() > 1);
  for name in names {
    std::assert!(
      !NODE_SPELLINGS.contains(&name),
      "`{name}` is a Node spelling"
    );
  }
  for capability in typewright::domain::environment::capability::Capability::ALL {
    std::assert!(
      !names_a_node_capability(&std::format!("{capability:?}")),
      "{capability:?}"
    );
    std::assert!(!names_a_node_capability(capability.name()), "{capability}");
  }
  std::assert!(names_a_node_capability("FileSystem"));
  std::assert!(names_a_node_capability("node"));
}

#[test]
fn the_capability_table_cites_each_name_by_its_const_and_spells_none() {
  // Test: the body of `capability_members` holds no string literal; and the same body with its `DOCUMENT` row
  // replaced by the literal `"document"` reports that one row.
  // Justification: one const per spelling, cited, never re-spelled (`canon-cites-the-derivation-never-the-value`);
  // a literal in the table would pass every count and every lookup while a second spelling of the name drifted.
  // The replaced row is the must-fail arm.
  let source = include_str!("../src/domain/environment/capability_members.rs");
  std::assert_eq!(literal_rows(source), std::vec::Vec::<&str>::new());
  let cited = "      crate::domain::ts_module::host_member::DOCUMENT,";
  std::assert!(source.contains(cited));
  let spelled = source.replacen(cited, "      \"document\",", 1);
  std::assert_eq!(literal_rows(&spelled), ["      \"document\","]);
}
