//! The Svelte component reading's gate: every component the generator printed agrees with its model.
//!
//! `the_generated_components_agree` reads the directory named by `TYPEWRIGHT_CORPUS` (the generator's tests write
//! the components there, beside the program pairs) and FAILS when the variable is missing: a skipped gate would
//! read as a pass. The reading is the oracle's own (its splitter, html5ever and oxc); it is NOT Svelte's parser,
//! and what it does not claim is written at the head of `read_component`.
//!
//! The rows below are the reading's controls on hand-written components, each printed as the printer would: the
//! reading of a good one, then one-byte tampers that change the tree the model would have, which the reading must
//! show as a different digest.
//!
//! typewright-v1 TW-11 L12.
//!
//! Revision History
//! - 2026-11-18T14:03:00Z @AI(typewright-v1 TW-11 L12, the Svelte oracle): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-31T04:18:36Z @AI(typewright-v1 0.2.0 no scratch trees, on the owner's rulings "Data in, port at the edge (Recommended)" and "Read fixtures + gate (Recommended)"): the gate reads the generated corpus with `read_corpus` and hands what it read to `check_svelte_corpus`; its assertions are unchanged.

// The oracle's dependencies are used by the library; the house marker keeps
// `unused_crate_dependencies` (`warn`) quiet for this test target.
extern crate html5ever as _;
extern crate markup5ever_rcdom as _;
extern crate oxc as _;
extern crate thiserror as _;

/// The reading's digest of `source`.
fn read(source: &str) -> std::string::String {
  match typewright_oracle::read_component::read_component(source) {
    std::result::Result::Ok(read) => read.digest,
    std::result::Result::Err(refusal) => std::panic!("{source:?}: {refusal}"),
  }
}

#[test]
fn the_generated_components_agree()
-> std::result::Result<(), typewright_oracle::oracle_error::OracleError> {
  // Test: every component the generator's tests emitted passes the reading, and the five it writes are among them.
  // Justification: this is the gate: the generator's bytes, read by parsers that did not write them, must be the
  // tree of the model they were printed from.
  let directory = std::env::var("TYPEWRIGHT_CORPUS").expect(
    "TYPEWRIGHT_CORPUS must name the corpus directory the generator's tests wrote (scripts/verify.sh sets it)",
  );
  let files = typewright_oracle::read_corpus::read_corpus(std::path::Path::new(&directory))?;
  let checked = typewright_oracle::check_svelte_corpus::check_svelte_corpus(
    std::path::Path::new(&directory),
    &files,
  )?;
  std::println!("svelte corpus: {checked} component(s) verified in {directory}");
  for name in [
    "svelte_counter",
    "svelte_hostile",
    "svelte_nested",
    "svelte_script_only",
    "svelte_empty",
  ] {
    std::assert!(
      std::path::Path::new(&directory)
        .join([name, ".svelte-digest"].concat())
        .is_file(),
      "the corpus must hold {name}"
    );
  }
  std::result::Result::Ok(())
}

#[test]
fn a_tamper_that_changes_the_tree_changes_the_reading() {
  // Test: from one good component, each one-byte or one-token tamper below reads differently from the good one, and
  // the reading of each names the change: a quote that ends the attribute early, an encoded `<` written raw (a tag, which the paragraph's end closes),
  // a brace written raw in text (an expression), an expression attribute quoted (not an expression), a void element
  // given a closing tag the printer never writes (an extra element in html5ever's tree), and a script language
  // changed (the program read as JavaScript, which its annotation does not parse as).
  // Justification: each is a printer bug the reading exists to catch; a reading that ignored any of them would let
  // it pass.
  let good = "<script lang=\"ts\">\n  const a: string = 'x';\n</script>\n<p title=\"a &quot;b\">x &lt;span&gt; &#123;y&#125;<br><button onclick={go}>Go</button></p>\n";
  let reading = read(good);
  std::assert_eq!(
    reading,
    "(component (script ts (program (const (bind a (ty string)) (str \"x\")))) (markup (element p (attrs (attr title \"a \\\"b\")) (text \"x <span> {y}\") (element br (attrs)) (element button (attrs (attr-expr onclick (name go))) (text \"Go\")))))"
  );
  let tampers = [
    ("a &quot;b\"", "a \"b\"", "(attr b"),
    ("&lt;span&gt;", "<span>", "(element span"),
    ("&#123;y&#125;", "{y}", "(expr (name y))"),
    (
      "onclick={go}",
      "onclick=\"{go}\"",
      "(unsupported attribute-value)",
    ),
    (
      "<br>",
      "<br></br>",
      "(element br (attrs)) (element br (attrs))",
    ),
  ];
  for (from, to, shows) in tampers {
    std::assert_eq!(good.matches(from).count(), 1, "{from:?}");
    let tampered = read(&good.replacen(from, to, 1));
    std::assert!(
      tampered != reading && tampered.contains(shows),
      "{from:?} -> {to:?}: {tampered}"
    );
  }
  match typewright_oracle::read_component::read_component(&good.replacen(" lang=\"ts\"", "", 1)) {
    std::result::Result::Err(typewright_oracle::oracle_error::OracleError::Parse {
      language: typewright_oracle::language::Language::JavaScript,
      ..
    }) => {}
    other => std::panic!("{other:?}"),
  }
}
