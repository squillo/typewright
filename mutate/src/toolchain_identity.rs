//! `toolchain_identity`: the toolchain's own account of itself, as the text that goes into a key.
//!
//! A verdict is about the compiler that built the mutant: `rustc -vV` (release, commit, host, LLVM) and `cargo -V`
//! say which one, and the operating system and architecture say what it ran on. This is the pure half: it only
//! normalises the text (trimmed lines, no blank lines, no carriage returns) so a trailing newline is not an input.
//! `read_toolchain` is the half that asks the tools.
//!
//! Revision History
//! - 2026-10-27T23:50:00Z @AI(typewright-v1 P14 phase 3): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The identity text for the given tool outputs, operating system and architecture.
pub fn toolchain_identity(
  rustc: &str,
  cargo: &str,
  os: &str,
  architecture: &str,
) -> std::string::String {
  let clean = |text: &str| {
    text
      .lines()
      .map(str::trim)
      .filter(|line| !line.is_empty())
      .collect::<std::vec::Vec<&str>>()
      .join("\n")
  };
  std::format!(
    "rustc:\n{}\ncargo:\n{}\nos: {os}\narch: {architecture}",
    clean(rustc),
    clean(cargo)
  )
}

#[cfg(test)]
mod tests {
  #[test]
  fn the_four_parts_appear_in_a_fixed_layout_with_the_noise_removed() {
    // Test: outputs with CRLF line ends, indentation and blank lines come out as clean lines, in the layout
    // `rustc:` lines, `cargo:` lines, `os:`, `arch:`.
    // Justification: the same toolchain must always give the same text, whatever whitespace its output carried.
    let made = super::toolchain_identity(
      "rustc 1.98.1 (abc 2026-09-01)\r\n  release: 1.98.1\r\n\r\n",
      "\ncargo 1.98.1 (def 2026-08-05)  \n",
      "macos",
      "aarch64",
    );
    std::assert_eq!(
      made,
      "rustc:\nrustc 1.98.1 (abc 2026-09-01)\nrelease: 1.98.1\ncargo:\ncargo 1.98.1 (def 2026-08-05)\nos: macos\narch: aarch64"
    );
  }

  #[test]
  fn each_of_the_four_parts_changes_the_text() {
    // Test: changing the compiler text, the cargo text, the OS or the architecture each changes the result.
    // Justification: a kill measured on another compiler or machine kind is a different verdict.
    let base = super::toolchain_identity("r", "c", "o", "a");
    std::assert_ne!(base, super::toolchain_identity("R", "c", "o", "a"));
    std::assert_ne!(base, super::toolchain_identity("r", "C", "o", "a"));
    std::assert_ne!(base, super::toolchain_identity("r", "c", "O", "a"));
    std::assert_ne!(base, super::toolchain_identity("r", "c", "o", "A"));
  }
}
