//! `node_writer_line`: the revision line of a generated file whose owner lost a member to `NODE_WRITERS`.
//!
//! `member_files` leaves each of `NODE_WRITERS` out of the full text, so a file is altered by the typed content model's
//! exclusions exactly when its owner lost one (`MemberCode::unwritten`); the line is derived from that, as the
//! `sink_member_line` is.
//!
//! Revision History
//! - 2026-12-03T20:38:38Z @AI(typewright-v1 tour gap G3, on the owner's rulings "Typed content model (Recommended)" and "Type Range now"): NEW.
//! - 2026-12-03T20:38:38Z @AI(typewright-v1 G3, on the owner's ruling "Typed content model (Recommended)"): Integrate content-model checks.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The revision line for a generated file whose owner `lost` a node writer, else nothing.
pub fn node_writer_line(lost: bool) -> &'static str {
  if lost {
    "//! - 2026-12-03T20:38:38Z @AI(typewright-v1 tour gap G3, on the owner's rulings \"Typed content model (Recommended)\" and \"Type Range now\"): its node writers where the parent's content model is not typed (`NODE_WRITERS`) are no longer generated, generated.\n"
  } else {
    ""
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn only_a_file_that_lost_a_node_writer_gets_the_line() {
    // Test: a file whose owner lost a node writer gets one revision line naming `NODE_WRITERS`, and any other gets none.
    // Justification: a file the exclusions did not change must keep its history, and one they did change must say so.
    let line = super::node_writer_line(true);
    std::assert!(
      line.starts_with("//! - ")
        && line.contains("(`NODE_WRITERS`)")
        && line.ends_with("generated.\n")
        && line.matches('\n').count() == 1,
      "{line}"
    );
    std::assert_eq!(super::node_writer_line(false), "");
  }
}
