//! `gate_base`: the key shared by every mutant of one gate: a hash over all of the gate's inputs.
//!
//! The per-mutant key (`mutant_key`) is the base plus the mutant's edit, so the base is computed ONCE per gate and
//! a mutant costs one more hash. Every field goes through `encode_fields` and every list but the LAST (the data
//! hashes, which run to the end of the field list) is preceded by its count, so no two different inputs can
//! produce the same bytes. Roots, data and environment are sorted by name
//! first: the order a caller happened to list them in is not an input. FLAGS keep their order, which is.
//!
//! A judge with a FIRST STAGE (`GateInputs.first`) has it right after its flags: the word `first-stage`, the stage's
//! count, its flags. The field in that place is otherwise the environment's count, a decimal number, which that word
//! never is, so a staged key and a one-stage key cannot be the same bytes, and a gate with no first stage keeps every
//! byte of the layout it had (still `v1`).
//!
//! NOTHING TIME-DERIVED and nothing machine-specific beyond the toolchain text is in the key: a clock field would
//! make the hit rate structurally zero (the design book ch15 §235, second instance), and a machine-specific one would
//! make a verdict measured on the M1 useless here.
//!
//! Revision History
//! - 2026-10-27T23:20:00Z @AI(typewright-v1 P14 phase 3): NEW.
//! - 2026-11-28T01:24:59Z @AI(typewright-v1 SPD-3, on the owner's ruling "Two-stage judge"): the first stage, after the flags and only when there is one; a test pins its bytes, and the `v1` pin is unchanged.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Names the key's layout. Changing the layout means changing this to `v2`, which discards every cached kill.
const TAG: &str = "typewright-mutate/key/v1/gate";

/// The base key of the gate whose inputs are `inputs`.
pub fn gate_base(inputs: &crate::gate_inputs::GateInputs) -> crate::key::Key {
  let text = |value: &str| value.as_bytes().to_vec();
  let number = |count: usize| count.to_string().into_bytes();
  let mut roots = inputs.roots.to_vec();
  roots.sort();
  let mut data = inputs.data.to_vec();
  data.sort();
  let mut environment = inputs.environment.to_vec();
  environment.sort();
  let stage: std::vec::Vec<std::vec::Vec<u8>> = if inputs.first.is_empty() {
    std::vec::Vec::new()
  } else {
    [text(FIRST), number(inputs.first.len())]
      .into_iter()
      .chain(inputs.first.iter().map(|flag| text(flag)))
      .collect()
  };
  let fields: std::vec::Vec<std::vec::Vec<u8>> = [
    text(TAG),
    text(inputs.toolchain),
    text(inputs.instrument.as_str()),
    number(inputs.flags.len()),
  ]
  .into_iter()
  .chain(inputs.flags.iter().map(|flag| text(flag)))
  .chain(stage)
  .chain([number(environment.len())])
  .chain(
    environment
      .iter()
      .flat_map(|(name, value)| [text(name), text(value)]),
  )
  .chain([number(roots.len())])
  .chain(
    roots
      .iter()
      .flat_map(|(name, hash)| [text(name), text(hash.as_str())]),
  )
  .chain(
    data
      .iter()
      .flat_map(|(name, hash)| [text(name), text(hash.as_str())]),
  )
  .collect();
  let views: std::vec::Vec<&[u8]> = fields.iter().map(|field| field.as_slice()).collect();
  crate::key::Key::of(&crate::encode_fields::encode_fields(&views))
}

/// Opens a judge's first stage in the key, right after its flags. The field there is otherwise the environment's
/// count, a decimal number, which this word never is, so a staged key and a one-stage key cannot be the same bytes.
const FIRST: &str = "first-stage";

#[cfg(test)]
mod tests {
  fn key(seed: &str) -> crate::key::Key {
    crate::key::Key::of(seed.as_bytes())
  }

  fn pair(name: &str, seed: &str) -> (std::string::String, crate::key::Key) {
    (name.to_string(), key(seed))
  }

  fn strings(items: &[&str]) -> std::vec::Vec<std::string::String> {
    items.iter().map(|item| item.to_string()).collect()
  }

  /// A base made from the given parts; the unchanged parts are the same in every call, so a test changes one.
  fn base(
    roots: &[(std::string::String, crate::key::Key)],
    data: &[(std::string::String, crate::key::Key)],
    instrument: &str,
    toolchain: &str,
    flags: &[std::string::String],
    environment: &[(std::string::String, std::string::String)],
  ) -> crate::key::Key {
    let instrument = key(instrument);
    super::gate_base(&crate::gate_inputs::GateInputs {
      roots,
      data,
      instrument: &instrument,
      toolchain,
      flags,
      environment,
      first: &[],
    })
  }

  fn reference() -> crate::key::Key {
    base(
      &[pair(".", "crate"), pair("harness", "harness")],
      &[pair("CORPUS", "corpus")],
      "instrument",
      "rustc 1.98.1",
      &strings(&["--lib", "--test", "suite"]),
      &[("RUSTFLAGS".to_string(), "-D warnings".to_string())],
    )
  }

  #[test]
  fn the_layout_is_pinned_byte_for_byte_against_an_independent_computation() {
    // Test: roots `r` = SHA-256("1"), no data, instrument SHA-256("2"), toolchain `tc`, flag `--lib`, environment
    // `E=v` give the key `e19c44af...f877`. That value was computed OUTSIDE this crate: the field list built by
    // hand with `printf` (8-byte big-endian length, then the bytes, for each of the eleven fields in the documented
    // order) and hashed with the system `shasum -a 256`.
    // Justification: the layout decides every key ever stored. A change to it must be a deliberate `v2`, never a
    // refactor that happens to keep the tests green while discarding (or worse, mismatching) every cached kill.
    let roots = [pair("r", "1")];
    let instrument = key("2");
    let flags = strings(&["--lib"]);
    let environment = [("E".to_string(), "v".to_string())];
    let made = super::gate_base(&crate::gate_inputs::GateInputs {
      roots: &roots,
      data: &[],
      instrument: &instrument,
      toolchain: "tc",
      flags: &flags,
      environment: &environment,
      first: &[],
    });
    std::assert_eq!(
      made.as_str(),
      "e19c44af54725751ae57275c233a9e72aacdce4aea9e135c22a3ac1a3d25f877"
    );
  }

  #[test]
  fn the_same_inputs_give_the_same_key() {
    // Test: two bases built from identical inputs are equal.
    // Justification: a key that is not repeatable never hits.
    std::assert_eq!(reference(), reference());
  }

  #[test]
  fn changing_any_one_input_changes_the_key() {
    // Test: a different root hash, a different root NAME, a different data hash, a different instrument, a
    // different toolchain, one more flag, a different flag, a different environment value, and one more
    // environment variable each give a key different from the reference (and from each other).
    // Justification: this is §329. An input missing from the key serves a stale kill, so each input is changed
    // alone and must change the key.
    let others = [
      base(
        &[pair(".", "CHANGED"), pair("harness", "harness")],
        &[pair("CORPUS", "corpus")],
        "instrument",
        "rustc 1.98.1",
        &strings(&["--lib", "--test", "suite"]),
        &[("RUSTFLAGS".to_string(), "-D warnings".to_string())],
      ),
      base(
        &[pair(".", "crate"), pair("harness2", "harness")],
        &[pair("CORPUS", "corpus")],
        "instrument",
        "rustc 1.98.1",
        &strings(&["--lib", "--test", "suite"]),
        &[("RUSTFLAGS".to_string(), "-D warnings".to_string())],
      ),
      base(
        &[pair(".", "crate"), pair("harness", "harness")],
        &[pair("CORPUS", "CHANGED")],
        "instrument",
        "rustc 1.98.1",
        &strings(&["--lib", "--test", "suite"]),
        &[("RUSTFLAGS".to_string(), "-D warnings".to_string())],
      ),
      base(
        &[pair(".", "crate"), pair("harness", "harness")],
        &[pair("CORPUS", "corpus")],
        "CHANGED",
        "rustc 1.98.1",
        &strings(&["--lib", "--test", "suite"]),
        &[("RUSTFLAGS".to_string(), "-D warnings".to_string())],
      ),
      base(
        &[pair(".", "crate"), pair("harness", "harness")],
        &[pair("CORPUS", "corpus")],
        "instrument",
        "rustc 1.98.2",
        &strings(&["--lib", "--test", "suite"]),
        &[("RUSTFLAGS".to_string(), "-D warnings".to_string())],
      ),
      base(
        &[pair(".", "crate"), pair("harness", "harness")],
        &[pair("CORPUS", "corpus")],
        "instrument",
        "rustc 1.98.1",
        &strings(&["--lib", "--test", "suite", "--all-features"]),
        &[("RUSTFLAGS".to_string(), "-D warnings".to_string())],
      ),
      base(
        &[pair(".", "crate"), pair("harness", "harness")],
        &[pair("CORPUS", "corpus")],
        "instrument",
        "rustc 1.98.1",
        &strings(&["--lib", "--test", "other"]),
        &[("RUSTFLAGS".to_string(), "-D warnings".to_string())],
      ),
      base(
        &[pair(".", "crate"), pair("harness", "harness")],
        &[pair("CORPUS", "corpus")],
        "instrument",
        "rustc 1.98.1",
        &strings(&["--lib", "--test", "suite"]),
        &[("RUSTFLAGS".to_string(), "-C opt-level=3".to_string())],
      ),
      base(
        &[pair(".", "crate"), pair("harness", "harness")],
        &[pair("CORPUS", "corpus")],
        "instrument",
        "rustc 1.98.1",
        &strings(&["--lib", "--test", "suite"]),
        &[
          ("RUSTFLAGS".to_string(), "-D warnings".to_string()),
          ("CARGO_INCREMENTAL".to_string(), "0".to_string()),
        ],
      ),
    ];
    let reference = reference();
    for (index, other) in others.iter().enumerate() {
      std::assert_ne!(other, &reference, "input {index} did not change the key");
    }
    for (first, one) in others.iter().enumerate() {
      for (second, two) in others.iter().enumerate().skip(first + 1) {
        std::assert_ne!(one, two, "inputs {first} and {second} collide");
      }
    }
  }

  #[test]
  fn the_order_roots_data_and_environment_are_listed_in_is_not_an_input_but_the_flag_order_is() {
    // Test: swapping the two roots, listing two data entries and two environment entries the other way round
    // leaves the key as it was; swapping two flags changes it.
    // Justification: a caller's listing order must not decide a hit, but flags are arguments, and
    // `--lib --test x` is not the same judge as `--test x --lib` in the log's order of tests.
    let roots_ab = [pair("a", "1"), pair("b", "2")];
    let roots_ba = [pair("b", "2"), pair("a", "1")];
    let data_ab = [pair("A", "1"), pair("B", "2")];
    let data_ba = [pair("B", "2"), pair("A", "1")];
    let env_ab = [
      ("A".to_string(), "1".to_string()),
      ("B".to_string(), "2".to_string()),
    ];
    let env_ba = [
      ("B".to_string(), "2".to_string()),
      ("A".to_string(), "1".to_string()),
    ];
    let flags = strings(&["--lib", "--test"]);
    std::assert_eq!(
      base(&roots_ab, &data_ab, "i", "t", &flags, &env_ab),
      base(&roots_ba, &data_ba, "i", "t", &flags, &env_ba)
    );
    std::assert_ne!(
      base(&roots_ab, &data_ab, "i", "t", &flags, &env_ab),
      base(
        &roots_ab,
        &data_ab,
        "i",
        "t",
        &strings(&["--test", "--lib"]),
        &env_ab
      )
    );
  }

  #[test]
  fn inputs_that_would_concatenate_to_the_same_text_still_differ() {
    // Test: flags `a`,`bc` against `ab`,`c`; a flag `x` with no environment against no flags and an environment
    // variable `x` with an empty value; a toolchain `ab` with instrument `c` against `a` with `bc`... (the
    // instrument is a hash, so that last pair is flags and toolchain): all differ.
    // Justification: the length-prefixed encoding and the counts are what make a key mean one question; a
    // collision here is a verdict served for a different build.
    let none: [(std::string::String, crate::key::Key); 0] = [];
    let no_env: [(std::string::String, std::string::String); 0] = [];
    std::assert_ne!(
      base(&none, &none, "i", "t", &strings(&["a", "bc"]), &no_env),
      base(&none, &none, "i", "t", &strings(&["ab", "c"]), &no_env)
    );
    std::assert_ne!(
      base(&none, &none, "i", "t", &strings(&["x"]), &no_env),
      base(
        &none,
        &none,
        "i",
        "t",
        &[],
        &[("x".to_string(), std::string::String::new())]
      )
    );
    std::assert_ne!(
      base(&none, &none, "i", "ab", &strings(&["c"]), &no_env),
      base(&none, &none, "i", "a", &strings(&["bc"]), &no_env)
    );
  }

  #[test]
  fn a_first_stage_is_in_the_key_and_a_gate_without_one_keeps_its_v1_bytes() {
    // Test: the pinned test's inputs with the flags `--lib --test t` and the first stage `--lib` give the key
    // `d4b2d1d9...4965e`, computed OUTSIDE this crate as that test's was (`printf`, an 8-byte big-endian length and the
    // bytes for each of the sixteen fields in order: tag, toolchain, instrument, `3`, the three flags, `first-stage`,
    // `1`, `--lib`, `1`, `E`, `v`, `1`, `r`, the root hash; then `shasum -a 256`). With no first stage and the flag
    // `--lib` the same inputs give the pinned v1 key. A first stage changes the key, another first stage changes it
    // again, and moving a flag between the judge and its first stage changes it.
    // Justification: the gate table is not part of the instrument because it reaches the key BY VALUE, so the first
    // stage must be in the key, or a verdict of one judge would be served to another. The v1 bytes are kept exactly, so
    // no gate without a first stage re-keys by layout.
    let roots = [pair("r", "1")];
    let instrument = key("2");
    let environment = [("E".to_string(), "v".to_string())];
    let made = |flags: &[&str], first: &[&str]| {
      super::gate_base(&crate::gate_inputs::GateInputs {
        roots: &roots,
        data: &[],
        instrument: &instrument,
        toolchain: "tc",
        flags: &strings(flags),
        environment: &environment,
        first: &strings(first),
      })
    };
    std::assert_eq!(
      made(&["--lib", "--test", "t"], &["--lib"]).as_str(),
      "d4b2d1d951081ab1208348237e381d84def5cb9d7f9c293e1d5c690b67d4965e"
    );
    std::assert_eq!(
      made(&["--lib"], &[]).as_str(),
      "e19c44af54725751ae57275c233a9e72aacdce4aea9e135c22a3ac1a3d25f877"
    );
    let staged = made(&["--lib", "--test", "t"], &["--lib"]);
    std::assert_ne!(made(&["--lib", "--test", "t"], &[]), staged);
    std::assert_ne!(
      made(&["--lib", "--test", "t"], &["--all-features", "--lib"]),
      staged
    );
    std::assert_ne!(
      made(&["--lib", "--test"], &["t"]),
      made(&["--lib"], &["--test", "t"])
    );
  }
}
