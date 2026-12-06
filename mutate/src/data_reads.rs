//! `data_reads`: finds where a source file reads data that is not source.
//!
//! A line scan, honest about what it is (the design book ch15 §107: a shape walker is not runtime coverage). It finds
//! reads of environment variables by `env::var` and `env::var_os` with a string literal (and flags `env::vars`,
//! `env::vars_os` and a name that is not a literal as reads that no declaration can match), and the three include
//! macros. It skips lines that are whole-line `//` comments. It does NOT see a variable name built at run time, a
//! read through another crate, or a macro that expands to one; those need the backstop of a re-verified sample
//! (phase 4's `--reverify`). A line mentioning the pattern inside a string is reported, which only costs a
//! declaration or an allowance, never a missed read.
//!
//! Revision History
//! - 2026-10-28T00:30:00Z @AI(typewright-v1 P14 phase 3): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

fn reads_in_line(line: &str) -> std::vec::Vec<crate::data_read::DataRead> {
  let mut found = std::vec::Vec::new();
  for needle in ["env::var(", "env::var_os("] {
    for (at, _) in line.match_indices(needle) {
      let rest = line[at + needle.len()..].trim_start();
      let name = rest
        .strip_prefix('"')
        .and_then(|literal| literal.split('"').next())
        .map(str::to_string)
        .unwrap_or_else(|| std::string::String::from("<not a string literal>"));
      found.push(crate::data_read::DataRead::Environment(name));
    }
  }
  for needle in ["env::vars(", "env::vars_os("] {
    for _ in line.match_indices(needle) {
      found.push(crate::data_read::DataRead::Environment(
        std::string::String::from("<every variable>"),
      ));
    }
  }
  for needle in ["include_str!", "include_bytes!", "include!"] {
    for (at, _) in line.match_indices(needle) {
      let path = line[at + needle.len()..]
        .trim_start()
        .strip_prefix('(')
        .map(str::trim_start)
        .and_then(|rest| rest.strip_prefix('"'))
        .and_then(|literal| literal.split('"').next())
        .map(str::to_string)
        .unwrap_or_else(|| std::string::String::from("<not a string literal>"));
      found.push(crate::data_read::DataRead::Include {
        macro_name: needle.to_string(),
        path,
      });
    }
  }
  found
}

/// The data reads in `source`, in line order.
pub fn data_reads(source: &str) -> std::vec::Vec<crate::data_read::DataRead> {
  source
    .lines()
    .filter(|line| !line.trim_start().starts_with("//"))
    .flat_map(reads_in_line)
    .collect()
}

#[cfg(test)]
mod tests {
  fn environment(name: &str) -> crate::data_read::DataRead {
    crate::data_read::DataRead::Environment(name.to_string())
  }

  fn include(macro_name: &str, path: &str) -> crate::data_read::DataRead {
    crate::data_read::DataRead::Include {
      macro_name: macro_name.to_string(),
      path: path.to_string(),
    }
  }

  #[test]
  fn environment_reads_with_a_literal_name_are_found_with_the_name() {
    // Test: `std::env::var("TYPEWRIGHT_CORPUS").expect(`, `env::var_os( "B" )` with spaces, and two reads on one
    // line are found with their names, in order.
    // Justification: the names are what is compared with a gate's `reads`.
    let source = "let d = std::env::var(\"TYPEWRIGHT_CORPUS\").expect(\"x\");\nlet b = std::env::var_os( \"B\" );\nlet c = (std::env::var(\"C\"), std::env::var(\"D\"));";
    std::assert_eq!(
      super::data_reads(source),
      [
        environment("TYPEWRIGHT_CORPUS"),
        environment("B"),
        environment("C"),
        environment("D")
      ]
    );
  }

  #[test]
  fn a_read_whose_name_cannot_be_known_is_flagged_so_no_declaration_can_match_it() {
    // Test: `env::var(name)`, `env::var(&format!(..))`, `env::vars()` and `env::vars_os()` give the markers
    // `<not a string literal>` and `<every variable>`.
    // Justification: fail closed: a read the scan cannot name must show up as something to decide, not vanish.
    let source = "std::env::var(name)\nstd::env::var(&format!(\"X{}\", 1))\nfor v in std::env::vars() {}\nstd::env::vars_os()";
    std::assert_eq!(
      super::data_reads(source),
      [
        environment("<not a string literal>"),
        environment("<not a string literal>"),
        environment("<every variable>"),
        environment("<every variable>"),
      ]
    );
  }

  #[test]
  fn include_macros_are_found_and_comments_and_compile_time_environment_are_not() {
    // Test: `include_str!`, `include_bytes!` (with a space after the parenthesis) and `include!` are each found with
    // their path literal; a path built by `concat!` is found as `<not a string literal>`; a whole-line `//` comment
    // holding a read, `env!("CARGO_MANIFEST_DIR")`, `option_env!` and an ordinary line give nothing.
    // Justification: `env!` is resolved by the compiler from the build's own variables and cannot differ between
    // a cached and a fresh run; a commented-out read is not a read.
    let source = "const A: &str = include_str!(\"a.txt\");\nconst B: &[u8] = include_bytes!( \"../b\" );\ninclude!(\"c.rs\");\ninclude!(concat!(env!(\"OUT_DIR\"), \"/x.rs\"));\n  // std::env::var(\"COMMENTED\")\nlet m = env!(\"CARGO_MANIFEST_DIR\");\nlet o = option_env!(\"X\");\nlet plain = 1;";
    std::assert_eq!(
      super::data_reads(source),
      [
        include("include_str!", "a.txt"),
        include("include_bytes!", "../b"),
        include("include!", "c.rs"),
        include("include!", "<not a string literal>"),
      ]
    );
  }

  #[test]
  fn source_with_no_reads_has_none() {
    // Test: an empty source and an ordinary function give an empty list.
    // Justification: the common case must be silent.
    std::assert!(super::data_reads("").is_empty());
    std::assert!(super::data_reads("fn main() { println!(\"hi\"); }").is_empty());
  }
}
