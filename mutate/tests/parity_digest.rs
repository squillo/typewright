//! PARITY of `sha256_hex` with the system's own SHA-256 tool, at every padding boundary.
//!
//! SHA-256 pads each message to a multiple of 64 bytes with a final length, and the places a hand-written or
//! mis-wired hash breaks are the boundaries: lengths 55, 56, 57, 63, 64, 65, 111 to 113, 119 to 121 and 127 to 129.
//! `the_fips_180_4_vectors…` in the crate's unit tests pins four published digests; this checks the same function
//! against an INDEPENDENT implementation (`shasum -a 256`, or `sha256sum`) on those lengths and a few large ones,
//! so the expected values come from outside this crate. It FAILS, never skips, if neither tool runs: a digest that
//! could not be compared has not been checked.
//!
//! Like `parity_lists` it runs an external program, so it is not part of the `mutate` gate's judge (the design book
//! ch15 §320).
//!
//! Revision History
//! - 2026-10-28T00:40:00Z @AI(typewright-v1 P14 phase 3): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

extern crate sha2 as _;
extern crate thiserror as _;

type Failure = std::boxed::Box<dyn std::error::Error>;

/// The digest the system tool gives for the file at `path`.
fn system_digest(path: &std::path::Path) -> Result<String, Failure> {
  for (program, arguments) in [("shasum", vec!["-a", "256"]), ("sha256sum", vec![])] {
    if let Ok(output) = std::process::Command::new(program)
      .args(&arguments)
      .arg(path)
      .output()
      && output.status.success()
    {
      let text = String::from_utf8(output.stdout)?;
      return text
        .split_whitespace()
        .next()
        .map(str::to_string)
        .ok_or_else(|| Failure::from(format!("{program} printed nothing")));
    }
  }
  Err(Failure::from(
    "neither `shasum` nor `sha256sum` ran: the digest could not be compared",
  ))
}

#[test]
fn sha256_hex_equals_the_system_tool_at_every_padding_boundary() -> Result<(), Failure> {
  // Test: for lengths around every 64-byte boundary (0, 1, 2, 55 to 57, 63 to 65, 111 to 113, 119 to 121, 127 to
  // 129) and 1000, 4096 and 65537 bytes of a patterned message, `sha256_hex` equals the system tool's digest of
  // the same bytes in a file.
  // Justification: every key, tree hash and record checksum in the ledger is this function; the boundaries are
  // where a wrong padding or length encoding shows.
  let directory = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("parity-digest");
  let _ = std::fs::remove_dir_all(&directory);
  std::fs::create_dir_all(&directory)?;
  let lengths = [
    0_usize, 1, 2, 55, 56, 57, 63, 64, 65, 111, 112, 113, 119, 120, 121, 127, 128, 129, 1000, 4096,
    65537,
  ];
  for length in lengths {
    let bytes: Vec<u8> = (0..length)
      .map(|index| ((index * 31 + 7) % 256) as u8)
      .collect();
    let path = directory.join(format!("message-{length}"));
    std::fs::write(&path, &bytes)?;
    std::assert_eq!(
      typewright_mutate::digest::sha256_hex(&bytes),
      system_digest(&path)?,
      "length {length}"
    );
  }
  println!(
    "mutate digest: {} message length(s) agree with the system SHA-256 tool",
    lengths.len()
  );
  Ok(())
}
