//! `ambient_environment`: the variables of the caller's environment that can change what the judge builds or runs.
//!
//! `RUSTFLAGS`, `CARGO_INCREMENTAL`, `RUSTC_WRAPPER`, a profile override, a linker setting, `RUST_TEST_THREADS`:
//! all named `CARGO…` or `RUST…`, and any of them can change a result. The rule keeps every such variable
//! (over-inclusion only costs a re-run) EXCEPT a short list of names that say where something is or which package
//! is being built, not what is built: cargo sets `CARGO_MANIFEST_DIR`, `CARGO_PKG_*` and the like in the
//! environment of anything it launches, so with them the same gate would have a different key when the
//! orchestrator is started by `cargo run` than when it is started directly, and a different key on every machine
//! (`CARGO_HOME`, `RUSTUP_HOME` are paths). `RUSTUP_*` is excluded as a whole: which toolchain is selected is
//! already in the key through `toolchain_identity`, asked under the same environment. `CARGO_BUILD_JOBS` is
//! excluded too (the owner's ruling, 2026-10-28): it sets how many build jobs run, not what is built or tested, and the
//! M1 driver exports it (3, to protect the training job there), so keeping it would give every kill measured on the
//! M1 a key this machine never produces and the fetch-only ledger flow (ruling D1) would serve nothing here.
//! `RUST_RECURSION_COUNT` is excluded for the same reason: rustup's `cargo` proxy sets it in the environment of
//! whatever `cargo run` launches (a count of nested proxy calls), so a tool started by `cargo run` had a key a directly
//! started one never had (measured on the M1 differential: 39 kills recorded there, 0 served here through `cargo run`,
//! 39 served by the same binary started directly).
//!
//! Pure: it takes the variables as a list, so it is tested without touching the process environment.
//!
//! Revision History
//! - 2026-10-27T23:50:00Z @AI(typewright-v1 P14 phase 3): NEW.
//! - 2026-10-28T19:00:00Z @AI(typewright-v1 P14 phase 4): `CARGO_BUILD_JOBS` is no longer part of the key (the owner's card, "Leave it out of the key"); the pinned expectation of the kept-variables test loses it, with his permission, and the dropped-names test gains it.
//! - 2026-10-29T07:30:00Z @AI(typewright-v1 P14 phase 4): `RUST_RECURSION_COUNT` is no longer part of the key (a launch-method difference found by the M1 differential); no expectation changed, the dropped-names test gains the names `cargo run` gives its child.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Names that say where or who, not what.
const IGNORED_NAMES: [&str; 9] = [
  "CARGO",
  "CARGO_BUILD_JOBS",
  "CARGO_HOME",
  "CARGO_TARGET_DIR",
  "CARGO_TARGET_TMPDIR",
  "CARGO_CRATE_NAME",
  "CARGO_PRIMARY_PACKAGE",
  "CARGO_MAKEFLAGS",
  "RUST_RECURSION_COUNT",
];
/// Name prefixes that say where or who, not what.
const IGNORED_PREFIXES: [&str; 4] = ["CARGO_PKG_", "CARGO_MANIFEST_", "CARGO_BIN_", "RUSTUP_"];

/// The relevant variables of `variables`, sorted by name.
pub fn ambient_environment(
  variables: impl IntoIterator<Item = (std::string::String, std::string::String)>,
) -> std::vec::Vec<(std::string::String, std::string::String)> {
  let mut kept: std::vec::Vec<(std::string::String, std::string::String)> = variables
    .into_iter()
    .filter(|(name, _)| name.starts_with("CARGO") || name.starts_with("RUST"))
    .filter(|(name, _)| !IGNORED_NAMES.contains(&name.as_str()))
    .filter(|(name, _)| {
      !IGNORED_PREFIXES
        .iter()
        .any(|prefix| name.starts_with(prefix))
    })
    .collect();
  kept.sort();
  kept
}

#[cfg(test)]
mod tests {
  fn vars(names: &[&str]) -> std::vec::Vec<(std::string::String, std::string::String)> {
    names
      .iter()
      .map(|name| (name.to_string(), std::format!("value of {name}")))
      .collect()
  }

  #[test]
  fn what_can_change_a_build_is_kept_and_sorted_by_name() {
    // Test: `RUSTFLAGS`, `RUSTC_WRAPPER`, `RUSTDOCFLAGS`, `RUST_TEST_THREADS`, `RUST_BACKTRACE`,
    // `CARGO_INCREMENTAL`, `CARGO_ENCODED_RUSTFLAGS` and a per-target linker setting are all kept, in name order.
    // Justification: each can change the result; a missing one serves a stale kill.
    let kept = super::ambient_environment(vars(&[
      "RUST_TEST_THREADS",
      "RUSTFLAGS",
      "CARGO_TARGET_AARCH64_APPLE_DARWIN_LINKER",
      "RUSTC_WRAPPER",
      "CARGO_INCREMENTAL",
      "RUST_BACKTRACE",
      "RUSTDOCFLAGS",
      "CARGO_ENCODED_RUSTFLAGS",
    ]));
    let names: std::vec::Vec<&str> = kept.iter().map(|(name, _)| name.as_str()).collect();
    std::assert_eq!(
      names,
      [
        "CARGO_ENCODED_RUSTFLAGS",
        "CARGO_INCREMENTAL",
        "CARGO_TARGET_AARCH64_APPLE_DARWIN_LINKER",
        "RUSTC_WRAPPER",
        "RUSTDOCFLAGS",
        "RUSTFLAGS",
        "RUST_BACKTRACE",
        "RUST_TEST_THREADS",
      ]
    );
    std::assert_eq!(kept[0].1, "value of CARGO_ENCODED_RUSTFLAGS");
  }

  #[test]
  fn variables_of_other_kinds_and_the_where_and_who_names_are_dropped() {
    // Test: `PATH`, `HOME`, a lower-case `rustflags`, and the ignored names (`CARGO`, `CARGO_BUILD_JOBS`, `CARGO_HOME`,
    // `CARGO_TARGET_DIR`, `CARGO_TARGET_TMPDIR`, `CARGO_CRATE_NAME`, `CARGO_PRIMARY_PACKAGE`, `CARGO_MAKEFLAGS`,
    // `CARGO_PKG_NAME`, `CARGO_MANIFEST_DIR`, `CARGO_BIN_NAME`, `RUSTUP_TOOLCHAIN`, `RUSTUP_HOME`) and the three
    // more that `cargo run` gives its child through the rustup proxy (`RUST_RECURSION_COUNT`, `CARGO_MANIFEST_PATH`,
    // `RUSTUP_TOOLCHAIN_SOURCE`) are all dropped; nothing is left.
    // Justification: the dropped ones differ by launch method or by machine without changing what is built, and
    // keeping them would make a kill measured on the M1 a miss here (`RUST_RECURSION_COUNT` did exactly that).
    std::assert_eq!(
      super::ambient_environment(vars(&[
        "PATH",
        "HOME",
        "rustflags",
        "CARGO",
        "CARGO_BUILD_JOBS",
        "CARGO_HOME",
        "CARGO_TARGET_DIR",
        "CARGO_TARGET_TMPDIR",
        "CARGO_CRATE_NAME",
        "CARGO_PRIMARY_PACKAGE",
        "CARGO_MAKEFLAGS",
        "CARGO_PKG_NAME",
        "CARGO_MANIFEST_DIR",
        "CARGO_BIN_NAME",
        "RUSTUP_TOOLCHAIN",
        "RUSTUP_HOME",
        "RUST_RECURSION_COUNT",
        "CARGO_MANIFEST_PATH",
        "RUSTUP_TOOLCHAIN_SOURCE",
      ])),
      std::vec::Vec::new()
    );
  }
}
