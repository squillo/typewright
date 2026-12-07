//! `receipt_check`: the checksum line of a receipt.
//!
//! The first sixteen lowercase hex digits of the SHA-256 of the bytes of the receipt up to and including the line
//! feed that ends its last gate line (everything except the `check` line), the way a ledger record carries its own
//! check. It is over the BYTES exactly as given: no trim, no line-ending normalisation, so a missing final line feed
//! or one added leading byte is a different check. It catches a hand edit and damage; it is not a signature (anyone
//! can recompute it), which is why `verify` also recomputes every fact from the tree.
//!
//! Revision History
//! - 2026-11-06T19:42:55Z @AI(typewright-v1 P14 phase 5): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-07T21:52:55Z @AI(typewright-v1 receipt v2, on the owner's ruling "v2, test example to v3 (Recommended)"): the golden receipt now starts with the v2 header, so its check is `f9f4744acebb187d`, made outside the crate with `head -c 721 FILE | shasum -a 256 | cut -c1-16`.

/// The check of `body`: sixteen lowercase hex digits.
pub fn receipt_check(body: &str) -> std::string::String {
  crate::digest::sha256_hex(body.as_bytes())
    .chars()
    .take(16)
    .collect()
}

#[cfg(test)]
mod tests {
  const GOLDEN: &str = include_str!("../tests/logs/receipt_golden.txt");

  /// The golden text minus its last line (the `check` line): the 721-byte body the check is over.
  fn golden_body() -> &'static str {
    let without_last = GOLDEN.trim_end_matches('\n');
    match without_last.rfind('\n') {
      std::option::Option::Some(end) => &GOLDEN[..=end],
      std::option::Option::None => std::panic!("the golden text has no second line"),
    }
  }

  #[test]
  fn the_check_is_the_first_sixteen_hex_digits_of_the_sha256_of_the_bytes() {
    // Test: for the empty text, `a` and the golden body, the check equals the first 16 characters of
    // `sha256_hex` of the same bytes, is exactly 16 characters long, and is lowercase hex; two literals made with
    // `shasum -a 256` are also matched.
    // Justification: 15 or 17 digits would still look like a check to a reader but would never equal the 16 a
    // writer wrote, and the decoder compares these strings, so the length is the format.
    for body in ["", "a", golden_body()] {
      let check = super::receipt_check(body);
      let full = crate::digest::sha256_hex(body.as_bytes());
      std::assert_eq!(check, &full[..16]);
      std::assert_eq!(check.len(), 16, "{body:?}");
      std::assert!(
        check
          .bytes()
          .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f')),
        "{check}"
      );
    }
    std::assert_eq!(super::receipt_check(""), "e3b0c44298fc1c14");
    std::assert_eq!(super::receipt_check("a"), "ca978112ca1bbdca");
  }

  #[test]
  fn the_golden_body_has_the_check_made_outside_the_crate() {
    // Test: the golden file is 744 bytes; minus its last line it is a 721-byte body whose check is
    // `f9f4744acebb187d`, and the golden's last line is `check ` followed by that value.
    // Justification: the value was made twice with `shasum -a 256` over the body, outside the crate, and
    // `head -c 721 FILE | shasum -a 256 | cut -c1-16` reproduces it from the file. A check computed over anything
    // but the body (the `check` prefix included, a trimmed body) cannot equal it.
    std::assert_eq!(GOLDEN.len(), 744);
    std::assert_eq!(golden_body().len(), 721);
    std::assert_eq!(super::receipt_check(golden_body()), "f9f4744acebb187d");
    std::assert_eq!(&GOLDEN[721..], "check f9f4744acebb187d\n");
  }

  #[test]
  fn a_missing_final_line_feed_or_an_added_leading_byte_changes_the_check() {
    // Test: against the golden body's check, the body without its final line feed, the body with a leading space,
    // a leading line feed, a trailing space, and with its line feeds turned into CR LF all give another check.
    // Justification: the check is over the bytes exactly. A check that trimmed its input would give the same value
    // for a file with a space in front of it or a line feed missing at the end, and the decoder would accept an
    // edit the format forbids.
    let body = golden_body();
    let check = super::receipt_check(body);
    let variants = [
      body.trim_end_matches('\n').to_string(),
      std::format!(" {body}"),
      std::format!("\n{body}"),
      std::format!("{body} "),
      body.replace('\n', "\r\n"),
    ];
    for variant in &variants {
      std::assert_ne!(super::receipt_check(variant), check, "{variant:?}");
    }
  }
}
