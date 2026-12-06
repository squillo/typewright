//! `sink_member_line`: the revision line of a generated file that lost a member to the HTML-sink name rule.
//!
//! `member_files` leaves out every member named in `html_sink_members` (the owner's ruling "Exclude in dom-gen"), so a
//! file is altered by the rule exactly when its owner lost a member to it (`MemberCode::sunk`); the line is derived
//! from that, not kept by hand.
//!
//! Revision History
//! - 2026-11-27T23:08:51Z @AI(typewright-v1 security landing SEC-9, on the owner's ruling "Exclude in dom-gen"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The revision line for a generated file whose owner `lost` a member to the HTML-sink name rule, else nothing.
pub fn sink_member_line(lost: bool) -> &'static str {
  if lost {
    "//! - 2026-11-27T23:08:51Z @AI(typewright-v1 security landing SEC-9, on the owner's ruling \"Exclude in dom-gen\"): no member whose name `MemberName` refuses (`HTML_SINK_NAMES`) is generated here, generated.\n"
  } else {
    ""
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn only_a_file_that_lost_a_member_gets_the_line() {
    // Test: a file whose owner lost a member gets one revision line naming `HTML_SINK_NAMES`, and any other gets none.
    // Justification: a file the rule did not change must keep its history, and one it did change must say so.
    let line = super::sink_member_line(true);
    std::assert!(
      line.starts_with("//! - ")
        && line.contains("`HTML_SINK_NAMES`")
        && line.ends_with("generated.\n")
        && line.matches('\n').count() == 1,
      "{line}"
    );
    std::assert_eq!(super::sink_member_line(false), "");
  }
}
