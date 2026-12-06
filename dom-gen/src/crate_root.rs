//! `crate_root`: the typewright checkout dom-gen reads, and its bin writes into.
//!
//! Every read dom-gen makes of the crate it generates for (the hand markers under `src/rust`, the core's
//! `DomInterface` table, the generated files the freshness test compares, the `dom-*` features of `Cargo.toml` and
//! `.rustfmt.toml`) and of its own tables and vendored files (`dom-gen/areas.toml` and the rest, which
//! `generated_files` reads through the checkout too) starts from this one path. It is the directory `TYPEWRIGHT_ROOT`
//! names when that is set, and otherwise the checkout this root sits in, the directory above it.
//!
//! The mutation runner sets it (the owner's ruling "dom-gen to lane A", 2026-11-27): it judges the `dom-gen` gate in lane
//! A, beside lane-B mutants that edit the crate's `src/` in place, so it gives the judge a private snapshot of exactly
//! the paths these tests read (`DOM_GEN_ROOT` in `mutate/src/dom_gen_root.rs`), taken from the unmutated tree, as the oracle
//! is given a snapshot of its corpus. By hand (`cargo test`, `cargo run`) it is unset and nothing changes.
//!
//! Revision History
//! - 2026-11-28T01:06:53Z @AI(typewright-v1 gate speed SPD-2, on the owner's ruling "dom-gen to lane A"): NEW. The eight places that spelled the checkout above this root by hand (`main.rs`, the tests of `format_rust` and `area_files`, `tests/fresh.rs` and `tests/agreement.rs`) call this instead.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The root `given` names, or the checkout above this root when none is given.
fn root_from(given: std::option::Option<std::ffi::OsString>) -> std::path::PathBuf {
  given.map_or_else(
    || std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(".."),
    std::path::PathBuf::from,
  )
}

/// The typewright checkout dom-gen works on: the one `TYPEWRIGHT_ROOT` names, or the one above this root.
pub fn crate_root() -> std::path::PathBuf {
  root_from(std::env::var_os("TYPEWRIGHT_ROOT"))
}

#[cfg(test)]
mod tests {
  #[test]
  fn a_given_root_is_the_root_and_without_one_it_is_the_checkout_above_dom_gen() {
    // Test: a root given is the root as given; none given is this crate's manifest directory joined with `..`; and
    // `crate_root` is what this process's own `TYPEWRIGHT_ROOT` gives (the runner sets it for the judge; `cargo test`
    // by hand does not).
    // Justification: the dom-gen gate may run in lane A only because every read goes to the runner's snapshot; a
    // root that ignored the variable would read the live `src/` a lane-B mutant is editing, and one that lost the
    // fallback would send `cargo run` by hand to write into the wrong directory.
    let given = std::ffi::OsString::from("/a/checkout");
    std::assert_eq!(
      super::root_from(std::option::Option::Some(given)),
      std::path::PathBuf::from("/a/checkout")
    );
    std::assert_eq!(
      super::root_from(std::option::Option::None),
      std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
    );
    std::assert_eq!(
      super::crate_root(),
      super::root_from(std::env::var_os("TYPEWRIGHT_ROOT"))
    );
  }
}
