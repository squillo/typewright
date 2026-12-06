//! `ambient_from_process`: the relevant part of THIS process's environment, for the cache key.
//!
//! Reads the environment (variables whose name or value is not valid UTF-8 are skipped: they cannot be recorded
//! faithfully, and a `CARGO*`/`RUST*` setting is ASCII in practice) and keeps what can change a build
//! (`ambient_environment`).
//!
//! Revision History
//! - 2026-10-28T14:00:00Z @AI(typewright-v1 P14 phase 4): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The relevant ambient variables of the running process, sorted by name.
pub fn ambient_from_process() -> std::vec::Vec<(std::string::String, std::string::String)> {
  crate::ambient_environment::ambient_environment(std::env::vars_os().filter_map(
    |(name, value)| {
      std::option::Option::Some((name.into_string().ok()?, value.into_string().ok()?))
    },
  ))
}

#[cfg(test)]
mod tests {
  #[test]
  fn only_cargo_and_rust_variables_come_back_and_in_name_order() {
    // Test: nothing returned has a name outside `CARGO*`/`RUST*`, the list is sorted, and `PATH` (which every
    // process has) is not in it.
    // Justification: setting a variable in a test is not safe in this edition, so this checks the filter against the
    // real environment instead: whatever it holds, only the relevant names may come out.
    let kept = super::ambient_from_process();
    std::assert!(
      kept
        .iter()
        .all(|(name, _)| name.starts_with("CARGO") || name.starts_with("RUST")),
      "{kept:?}"
    );
    std::assert!(kept.windows(2).all(|pair| pair[0].0 <= pair[1].0));
    std::assert!(!kept.iter().any(|(name, _)| name == "PATH"));
  }
}
