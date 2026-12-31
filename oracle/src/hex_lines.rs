//! `read_hex_lines`: a file of lower-case hex lines, each the UTF-8 bytes of one string.
//!
//! The generator writes candidate markup as hex, one per line, because a candidate may hold a NUL, a
//! newline or a quote, and any escaping scheme here would be one more thing to get wrong. The reader is
//! strict (FAIL-CLOSED): an odd length, a non-hex character, bytes that are not UTF-8, or a missing or EMPTY
//! file is a refusal, never a skipped line, because a line silently dropped would be markup never checked.
//!
//! Revision History
//! - 2026-10-24T22:10:00Z @AI(typewright-v1 P1): NEW.
//! - 2026-12-01T17:10:04Z @AI(typewright-v1 SPD-1 step R10, the receipt-test race of the VM verify): the tests' scratch is under `checkout_temp_dir`, this checkout's folder in the system temp dir.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-31T04:14:40Z @AI(typewright-v1 0.2.0 no scratch trees, on the owner's rulings "Data in, port at the edge (Recommended)" and "Read fixtures + gate (Recommended)"): `read_hex_lines` reads the file and hands its text to `parse`, the pure decode of its lines, and its file test reads the tracked fixtures under `tests/fixtures/hex` instead of files it writes.

/// Every line of `path`, decoded.
pub fn read_hex_lines(
  path: &std::path::Path,
) -> std::result::Result<std::vec::Vec<std::string::String>, crate::oracle_error::OracleError> {
  let refuse = |reason: &str| crate::oracle_error::OracleError::Corpus {
    file: path.display().to_string(),
    reason: reason.to_string(),
  };
  let text = std::fs::read_to_string(path).map_err(|error| refuse(&error.to_string()))?;
  parse(&text).map_err(|reason| refuse(&reason))
}

/// One hex line as a string, or why it is not one.
fn decode(line: &str) -> std::result::Result<std::string::String, std::string::String> {
  if !line.len().is_multiple_of(2) {
    return std::result::Result::Err(std::string::String::from("an odd number of hex digits"));
  }
  let mut bytes = std::vec::Vec::with_capacity(line.len() / 2);
  for pair in line.as_bytes().chunks(2) {
    let digit = |byte: u8| match byte {
      b'0'..=b'9' => std::option::Option::Some(byte - b'0'),
      b'a'..=b'f' => std::option::Option::Some(byte - b'a' + 10),
      _ => std::option::Option::None,
    };
    match (digit(pair[0]), digit(pair[1])) {
      (std::option::Option::Some(high), std::option::Option::Some(low)) => {
        bytes.push(high * 16 + low)
      }
      _ => {
        return std::result::Result::Err(std::format!(
          "{:?} is not lower-case hex",
          std::string::String::from_utf8_lossy(pair)
        ));
      }
    }
  }
  std::string::String::from_utf8(bytes)
    .map_err(|_| std::string::String::from("the bytes are not valid UTF-8"))
}

/// Every line of `text`, decoded, or why the text is not a list of hex lines (a bad line, by its number, or none).
fn parse(
  text: &str,
) -> std::result::Result<std::vec::Vec<std::string::String>, std::string::String> {
  let mut lines = std::vec::Vec::new();
  for (number, line) in text.lines().enumerate() {
    lines.push(decode(line).map_err(|reason| std::format!("line {}: {reason}", number + 1))?);
  }
  if lines.is_empty() {
    return std::result::Result::Err(std::string::String::from("the file holds no lines"));
  }
  std::result::Result::Ok(lines)
}

#[cfg(test)]
mod tests {
  #[test]
  fn decode_reads_ascii_nul_newline_and_multibyte_text() {
    // Test: the hex of `a<`, of a lone NUL, of a newline and of `é` (two bytes) decode to those strings;
    // the empty line decodes to the empty string.
    // Justification: these are the inputs the format exists for; each byte value is derived by hand
    // (`a`=61, `<`=3c, NUL=00, LF=0a, `é`=c3 a9).
    std::assert_eq!(
      super::decode("613c"),
      std::result::Result::Ok("a<".to_string())
    );
    std::assert_eq!(
      super::decode("00"),
      std::result::Result::Ok("\0".to_string())
    );
    std::assert_eq!(
      super::decode("0a"),
      std::result::Result::Ok("\n".to_string())
    );
    std::assert_eq!(
      super::decode("c3a9"),
      std::result::Result::Ok("\u{e9}".to_string())
    );
    std::assert_eq!(
      super::decode(""),
      std::result::Result::Ok(std::string::String::new())
    );
  }

  #[test]
  fn decode_refuses_malformed_lines_instead_of_skipping_them() {
    // Test: an odd length, upper-case hex, a non-hex digit and bytes that are not UTF-8 are each refused.
    // Justification: fail-closed; a line dropped quietly is markup that was never parsed. Upper case is
    // refused too: the generator writes lower case, and a second spelling of one byte would let two
    // different files claim to hold the same candidate.
    for bad in ["6", "6A", "zz", "6g", "ff", "c3"] {
      std::assert!(super::decode(bad).is_err(), "{bad:?}");
    }
  }

  #[test]
  fn read_hex_lines_refuses_a_missing_or_empty_file_and_names_the_bad_line() {
    // Test: a missing file, an empty file and a file whose second line is malformed are each refused, the
    // last naming `line 2`.
    // Justification: an absent or empty list would make "every accepted constant parsed clean" vacuously
    // true; and a refusal must say which line to look at.
    // The files are tracked fixtures, read only; each is first read back as the text the case needs, so a fixture
    // that changed (or a `missing.hex` someone added) fails here instead of weakening the case.
    let directory = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/hex");
    let fixture = |path: &std::path::Path| std::fs::read_to_string(path).ok();
    let missing = directory.join("missing.hex");
    std::assert!(!missing.exists(), "{}", missing.display());
    std::assert!(super::read_hex_lines(&missing).is_err());
    let empty = directory.join("empty.hex");
    std::assert_eq!(fixture(&empty).as_deref(), std::option::Option::Some(""));
    std::assert!(super::read_hex_lines(&empty).is_err());
    let bad = directory.join("bad.hex");
    std::assert_eq!(
      fixture(&bad).as_deref(),
      std::option::Option::Some("6161\nzz\n")
    );
    let message = match super::read_hex_lines(&bad) {
      std::result::Result::Err(error) => error.to_string(),
      std::result::Result::Ok(lines) => std::panic!("expected a refusal, got {lines:?}"),
    };
    std::assert!(message.contains("line 2"), "{message}");
    let good = directory.join("good.hex");
    std::assert_eq!(
      fixture(&good).as_deref(),
      std::option::Option::Some("6161\n3c62\n")
    );
    std::assert_eq!(
      super::read_hex_lines(&good).ok(),
      std::option::Option::Some(std::vec!["aa".to_string(), "<b".to_string()])
    );
  }
}
