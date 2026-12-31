//! The typed HTML sink, checked by html5ever: nothing the generator accepted as a trusted HTML constant parses
//! with a script element in foreign content.
//!
//! The generator's own check is a few lines of byte matching and an over-approximation by design. This test
//! is the independent check of it: the constants the generator accepted are read from disk and every one is
//! parsed as a browser parses a fragment. It REQUIRES `TYPEWRIGHT_HTML_CORPUS` (the generator's tests write
//! it; `scripts/verify.sh` sets it) and fails when it is missing, empty or unreadable: a check that found no
//! input must not read as a pass.
//!
//! Revision History
//! - 2026-10-24T22:30:00Z @AI(typewright-v1 P1): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-31T04:18:36Z @AI(typewright-v1 0.2.0 no scratch trees, on the owner's rulings "Data in, port at the edge (Recommended)" and "Read fixtures + gate (Recommended)"): the test reads `accepted.hex` and `refused.hex` with `read_hex_lines` and hands the two decoded lists to `check_html_corpus`, which no longer takes a directory; its assertions are unchanged.

// The oracle's dependencies are used by the library; the house marker keeps `unused_crate_dependencies`
// quiet for this test target.
extern crate html5ever as _;
extern crate markup5ever_rcdom as _;
extern crate oxc as _;
extern crate thiserror as _;

#[test]
fn nothing_the_generator_accepted_has_a_foreign_script() {
  // Test: every accepted constant in the generator's HTML sink corpus parses, as the children of a `div`,
  // with no `script` element outside the HTML namespace; and the run prints how many it parsed.
  // Justification: this is the one-way property the typed sink claims. The count line is what
  // `verify.sh` greps for, so a run that parsed nothing cannot pass.
  let directory = std::env::var("TYPEWRIGHT_HTML_CORPUS").expect(
    "TYPEWRIGHT_HTML_CORPUS must name the directory the generator's tests wrote (scripts/verify.sh sets it)",
  );
  let directory = std::path::Path::new(&directory);
  let report = match typewright_oracle::hex_lines::read_hex_lines(&directory.join("accepted.hex"))
    .and_then(|accepted| {
      let refused = typewright_oracle::hex_lines::read_hex_lines(&directory.join("refused.hex"))?;
      typewright_oracle::check_html_corpus::check_html_corpus(&accepted, &refused)
    }) {
    Ok(report) => report,
    Err(error) => panic!("{error}"),
  };
  assert!(report.accepted > 0, "the accepted list was empty");
  assert!(report.refused > 0, "the refused list was empty");
  println!(
    "html corpus: {} accepted constant(s) parsed, none with a foreign script",
    report.accepted
  );
  println!(
    "html corpus: {} refused, of which html5ever finds {} free of a foreign script (the measured over-refusal)",
    report.refused, report.refused_but_safe
  );
}
