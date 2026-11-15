//! The typed HTML sink end to end: all four sink writes in one module, pinned in both projections and
//! emitted to the corpus for the independent oracle.
//!
//! The pinned text was derived by hand from the encoder's rules (the house single quote, `<` written as
//! `<` only where it starts `<!--` or `<script`/`</script`) and not blessed from the output. The oracle
//! (oxc, `oracle/`) reads the printed text back and its structural digest must equal the model's, which is
//! what shows the sink prints the ordinary assignment or call a reader expects.
//!
//! Revision History
//! - 2026-10-24T20:30:00Z @AI(PRD-875-EXT P1): NEW.
//! - 2026-11-15T05:30:00Z @AI(PRD-875-EXT TW-11 S1, L14): the markers for the two new dependencies (`unicode-ident`, `unicode-normalization`).

// The crate's other dependencies are not exercised here; the house marker keeps
// `unused_crate_dependencies` (workspace `warn`) quiet for this test target.
extern crate hexser as _;
extern crate proptest as _;
extern crate serde_json as _;
extern crate squillo_neutrality_guard as _;
extern crate thiserror as _;
extern crate trybuild as _;
extern crate unicode_ident as _;
extern crate unicode_normalization as _;
// Present only when the optional parse-only `syntax` feature is on (an `--all-features` leg).
#[cfg(feature = "syntax")]
extern crate boa_ast as _;
#[cfg(feature = "syntax")]
extern crate boa_interner as _;
#[cfg(feature = "syntax")]
extern crate boa_parser as _;

mod corpus;

type Failure = std::boxed::Box<dyn std::error::Error>;
type Expr = typewright::domain::ts_module::expr::Expr;
type Stmt = typewright::domain::ts_module::stmt::Stmt;
type Sink = typewright::domain::ts_module::html_sink::HtmlSinkWrite;
type Html = typewright::domain::ts_module::html_sink::TrustedHtml;

/// The program, byte for byte, in both projections (nothing in it is erasable).
const PINNED: &str = "(function () {\n  const el = document.createElement('div');\n  el.innerHTML = '<b>x</b>';\n  el.outerHTML = '<i>y</i>';\n  el.insertAdjacentHTML('beforeend', '<u>z</u>');\n  document.write('<p>w</p>');\n  el.innerHTML = 'a\\u003c/script>b\\u003c!--c';\n  el.innerHTML = '&lt;svg&gt;&lt;script&gt;';\n})();\n";

/// `el`, the element every write goes to.
fn el() -> Result<Expr, Failure> {
  Ok(Expr::ident(
    typewright::domain::js_literal::js_ident::JsIdent::new("el")?,
  ))
}

/// A trusted constant.
fn constant(markup: &str) -> Result<Html, Failure> {
  Ok(Html::constant(markup)?)
}

/// The program: `el = document.createElement('div')`, then the four writes, then two with hostile text.
fn module() -> Result<typewright::domain::ts_module::module::TsModule, Failure> {
  let document = Expr::ident(typewright::domain::js_literal::js_ident::JsIdent::new(
    "document",
  )?);
  let create = Expr::method_call(
    document,
    typewright::domain::ts_module::member_name::MemberName::new("createElement")?,
    std::vec![Expr::string("div")],
  );
  let body = std::vec![
    Stmt::Const {
      binding: typewright::domain::ts_module::binding::Binding::untyped(
        typewright::domain::js_literal::js_ident::JsIdent::new("el")?,
      ),
      init: create,
    },
    Stmt::HtmlSink(Sink::InnerHtml {
      target: el()?,
      html: constant("<b>x</b>")?,
    }),
    Stmt::HtmlSink(Sink::OuterHtml {
      target: el()?,
      html: constant("<i>y</i>")?,
    }),
    Stmt::HtmlSink(Sink::InsertAdjacentHtml {
      target: el()?,
      position: typewright::domain::vectors::host::adjacent_position::AdjacentPosition::BeforeEnd,
      html: constant("<u>z</u>")?,
    }),
    Stmt::HtmlSink(Sink::DocumentWrite {
      html: constant("<p>w</p>")?,
    }),
    Stmt::HtmlSink(Sink::InnerHtml {
      target: el()?,
      html: constant("a</script>b<!--c")?,
    }),
    Stmt::HtmlSink(Sink::InnerHtml {
      target: el()?,
      html: Html::text("<svg><script>"),
    }),
  ];
  Ok(typewright::domain::ts_module::module::TsModule::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::HouseClassic,
    body,
  ))
}

#[test]
fn the_four_sinks_print_as_pinned_in_both_projections() -> Result<(), Failure> {
  // Test: the whole program prints as the pinned text in TypeScript and in JavaScript.
  // Justification: a typed sink must print the ordinary assignment or call byte for byte, and the encoder
  // must still stand between the markup and the script (the hostile constant prints `<`, never a raw
  // `</script` or `<!--`), in the same program that holds the plain cases.
  let artifact = typewright::domain::compile_native::compile_native(&module()?);
  std::assert_eq!(artifact.js(), PINNED);
  std::assert_eq!(artifact.ts(), PINNED);
  std::assert!(!artifact.js().contains("</script") && !artifact.js().contains("<!--"));
  Ok(())
}

#[test]
fn the_program_is_written_to_the_corpus_for_the_oracle() -> Result<(), Failure> {
  // Test: the pair is emitted, and its `.js` equals the pinned program.
  // Justification: the oracle reads the corpus, not this test, so the pair has to exist to be verified;
  // the oracle's structural digest of the printed text must then equal the model's.
  let (typescript, javascript) = corpus::emit("html_sink", &module()?)?;
  std::assert_eq!(std::fs::read_to_string(&javascript)?, PINNED);
  std::assert_eq!(std::fs::read_to_string(&typescript)?, PINNED);
  Ok(())
}

#[test]
fn the_untyped_nodes_cannot_reach_a_sink() -> Result<(), Failure> {
  // Test: a member name equal to any of the five sink names is refused, each with its own name in the
  // refusal, so no untyped read, write or call of a sink can be built.
  // Justification: the typed node is only "the way" if it is the ONLY way. This is the check, from outside
  // the crate, of the property the unit tests pin from inside. (The typed layer has no generic property
  // setter, only fixed ones like `set_muted`, so it cannot name a sink at all and needs no refusal.)
  for name in [
    "innerHTML",
    "outerHTML",
    "insertAdjacentHTML",
    "write",
    "writeln",
  ] {
    std::assert_eq!(
      typewright::domain::ts_module::member_name::MemberName::new(name),
      Err(typewright::error::ident_error::IdentError::HtmlSinkName {
        ident: name.to_string()
      }),
      "{name}"
    );
  }
  Ok(())
}

/// The pieces markup candidates are built from: tags that enter or leave foreign content, script starts in
/// several spellings (case, a NUL inside the name, a comment or CDATA around them), and plain text.
const PIECES: [&str; 21] = [
  "<svg>",
  "<SVG ",
  "<math>",
  "<MaTh",
  "</svg>",
  "<script>",
  "<ScRiPt ",
  "<scr\0ipt>",
  "</script>",
  "<g>",
  "<foreignObject>",
  "<annotation-xml encoding=\"text/html\">",
  "<!--",
  "-->",
  "<![CDATA[",
  "]]>",
  "<title>",
  "<template>",
  "<style>",
  "&lt;",
  "text",
];

/// Every sequence of one to three pieces, in a fixed order: 21 + 441 + 9261 = 9723 candidates.
fn candidates() -> Vec<String> {
  let mut all: Vec<String> = Vec::new();
  for first in PIECES {
    all.push(first.to_string());
    for second in PIECES {
      all.push([first, second].concat());
      for third in PIECES {
        all.push([first, second, third].concat());
      }
    }
  }
  all
}

/// The directory the candidate constants are written to: a SIBLING of the pair corpus, not a part of it,
/// because the oracle's pair checker refuses any entry that is not a `.ts`, `.js` or `.digest` file. Only this
/// target writes there, so the helper lives here and not in the `corpus` module every target compiles.
fn html_directory() -> std::path::PathBuf {
  std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("typewright-html-corpus")
}

/// Lower-case hex of `text`'s UTF-8 bytes, so a candidate with a NUL, a newline or a quote is one safe line.
fn hex(text: &str) -> String {
  text
    .bytes()
    .map(|byte| std::format!("{byte:02x}"))
    .collect()
}

#[test]
fn the_accepted_and_refused_constants_are_written_to_the_corpus_for_the_oracle()
-> Result<(), Failure> {
  // Test: all 9723 candidates are classified by `TrustedHtml::constant`; the accepted ones and the refused
  // ones are written, hex-encoded one per line, to `accepted.hex` and `refused.hex` in the HTML sink corpus
  // directory (a sibling of the pair corpus, which refuses any other file); together they hold every
  // candidate once.
  // Justification: the oracle (html5ever) does not depend on the generator, so it can only check what is on
  // disk. The property it checks is one-way: nothing ACCEPTED holds a script element in foreign content.
  // The refused file is written too, so the over-approximation is measurable and not just claimed.
  let mut accepted: Vec<String> = Vec::new();
  let mut refused: Vec<String> = Vec::new();
  for candidate in candidates() {
    match Html::constant(&candidate) {
      Ok(_) => accepted.push(candidate),
      Err(_) => refused.push(candidate),
    }
  }
  let n = PIECES.len();
  std::assert_eq!(accepted.len() + refused.len(), n + n * n + n * n * n);
  // Both sides are non-trivial: the check refuses something and accepts something.
  std::assert!(!accepted.is_empty() && !refused.is_empty());
  // The documented over-approximation is on the refused side: a script after a CLOSED svg.
  std::assert!(
    refused.iter().any(|c| c == "<svg></svg><script>")
      || Html::constant("<svg></svg><script>").is_err()
  );
  let directory = html_directory();
  std::fs::create_dir_all(&directory)?;
  let lines = |list: &[String]| -> String {
    list
      .iter()
      .map(|candidate| hex(candidate) + "\n")
      .collect::<String>()
  };
  std::fs::write(directory.join("accepted.hex"), lines(&accepted))?;
  std::fs::write(directory.join("refused.hex"), lines(&refused))?;
  Ok(())
}
