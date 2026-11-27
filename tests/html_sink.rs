//! The typed HTML sink end to end: all three sink writes in one module, pinned in both projections and
//! emitted to the corpus for the independent oracle.
//!
//! The pinned text was derived by hand from the encoder's rules (the house single quote, `<` written as
//! `<` only where it starts `<!--` or `<script`/`</script`) and not blessed from the output; since Trusted
//! Types (Scott's ruling "Always", 2026-11-18, whose card re-pinned this crate's sink pins) each write hands its
//! markup through `typewright$html`, the wrapper the script's first statement declares, and the TypeScript
//! begins with the ambient declaration of `trustedTypes`, both in the shapes the book states. The oracle
//! (oxc, `oracle/`) reads the printed text back and its structural digest must equal the model's, which is
//! what shows the sink prints the ordinary assignment or call a reader expects.
//!
//! Revision History
//! - 2026-10-24T20:30:00Z @AI(PRD-875-EXT P1): NEW.
//! - 2026-11-15T05:30:00Z @AI(PRD-875-EXT TW-11 S1, L14): the markers for the two new dependencies (`unicode-ident`, `unicode-normalization`).
//! - 2026-11-18T19:57:45Z @AI(PRD-875-EXT TW-11, Trusted Types, on Scott's ruling "Always", whose card re-pinned this crate's sink pins): the one pin became two, `pinned_js` and `pinned_ts`: each write's markup through `typewright$html`, the wrapper first in the IIFE, and in the TypeScript the ambient declaration before it.
//! - 2026-11-18T20:03:56Z @AI(PRD-875-EXT TW-11, Trusted Types): two module programs pinned by hand and emitted for the oracle: one with imports (`declare global`, the wrapper after the imports, the type import erased from JavaScript) and one of a run alone (`declare var`, as TypeScript reads such a file as a script).
//! - 2026-11-19T15:56:14Z @AI(PRD-875-EXT, the Rust front end, on Scott's ruling "Trace its serde impl"): the `serde-trace` feature's two crates marked, present only on an `--all-features` leg.
//! - 2026-11-20T19:26:22Z @AI(PRD-875-EXT TW-9, on Scott's ruling "SingleQuote / DoubleQuote"): `PrintStyle::HouseClassic` is `PrintStyle::SingleQuote` and `PrintStyle::HouseDouble` is `PrintStyle::DoubleQuote` (names only; no printed byte and no expected value changes).
//! - 2026-11-27T21:17:15Z @AI(PRD-875-EXT TW-7 security landing, on Scott's ruling "One reductive landing first"): a test, appended last, shows from outside the crate that `setHTMLUnsafe`, `parseHTMLUnsafe`, `createContextualFragment`, `parseFromString`, `srcdoc` and `execCommand` are refused as member names.
//! - 2026-11-27T21:17:15Z @AI(PRD-875-EXT security landing SEC-5, on Scott's ruling "One reductive landing first"): `HtmlSinkWrite::DocumentWrite` is deleted, so the program holds the three sinks (`the_four_sinks_print_as_pinned_in_both_projections` is `the_three_sinks_print_as_pinned_in_both_projections`) and the two module programs' run writes `el.innerHTML`. Pinned text edited with Scott's permission: `WRITES` loses its `document.write` line and `RUN` its statement.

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
// Present only when the optional `serde-trace` feature is on (an `--all-features` leg).
#[cfg(feature = "serde-trace")]
extern crate serde as _;
#[cfg(feature = "serde-trace")]
extern crate serde_reflection as _;

mod corpus;

type Failure = std::boxed::Box<dyn std::error::Error>;
type Expr = typewright::domain::ts_module::expr::Expr;
type Stmt = typewright::domain::ts_module::stmt::Stmt;
type Sink = typewright::domain::ts_module::html_sink::HtmlSinkWrite;
type Html = typewright::domain::ts_module::html_sink::TrustedHtml;

/// The writes, byte for byte, the same in both projections: each one's markup through the wrapper.
const WRITES: &str = "  const el = document.createElement('div');\n  el.innerHTML = typewright$html('<b>x</b>');\n  el.outerHTML = typewright$html('<i>y</i>');\n  el.insertAdjacentHTML('beforeend', typewright$html('<u>z</u>'));\n  el.innerHTML = typewright$html('a\\u003c/script>b\\u003c!--c');\n  el.innerHTML = typewright$html('&lt;svg&gt;&lt;script&gt;');\n})();\n";

/// The JavaScript program: the IIFE, the wrapper first, then the writes.
fn pinned_js() -> String {
  [
    "(function () {\n  const typewright$html = ((policy) => {\n    return (html) => {\n      return policy === null ? html : policy.createHTML(html);\n    };\n  })(typeof trustedTypes === 'undefined' ? null : trustedTypes.createPolicy('typewright', { createHTML: (html) => {\n    return html;\n  } }));\n",
    WRITES,
  ]
  .concat()
}

/// The TypeScript program: the ambient declaration, then the JavaScript's program with the wrapper annotated.
fn pinned_ts() -> String {
  [
    "declare var trustedTypes: { createPolicy: (name: string, rules: { createHTML: (html: string) => string }) => { createHTML: (html: string) => string } } | undefined;\n",
    "(function () {\n  const typewright$html = ((policy: { createHTML: (html: string) => string } | null) => {\n    return (html: string): string => {\n      return policy === null ? html : policy.createHTML(html);\n    };\n  })(typeof trustedTypes === 'undefined' ? null : trustedTypes.createPolicy('typewright', { createHTML: (html: string): string => {\n    return html;\n  } }));\n",
    WRITES,
  ]
  .concat()
}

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

/// The program: `el = document.createElement('div')`, then the three writes, then two with hostile text.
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
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    body,
  ))
}

#[test]
fn the_three_sinks_print_as_pinned_in_both_projections() -> Result<(), Failure> {
  // Test: the whole program prints as the pinned text in TypeScript and in JavaScript.
  // Justification: a typed sink must print the ordinary assignment or call byte for byte, its markup handed
  // through the script's one Trusted Types wrapper, and the encoder must still stand between the markup and the
  // script (the hostile constant prints `<`, never a raw `</script` or `<!--`), in the same program that holds
  // the plain cases.
  let artifact = typewright::domain::compile_native::compile_native(&module()?);
  std::assert_eq!(artifact.js(), pinned_js());
  std::assert_eq!(artifact.ts(), pinned_ts());
  std::assert!(!artifact.js().contains("</script") && !artifact.js().contains("<!--"));
  Ok(())
}

#[test]
fn the_program_is_written_to_the_corpus_for_the_oracle() -> Result<(), Failure> {
  // Test: the pair is emitted, and its `.js` equals the pinned program.
  // Justification: the oracle reads the corpus, not this test, so the pair has to exist to be verified;
  // the oracle's structural digest of the printed text must then equal the model's.
  let (typescript, javascript) = corpus::emit("html_sink", &module()?)?;
  std::assert_eq!(std::fs::read_to_string(&javascript)?, pinned_js());
  std::assert_eq!(std::fs::read_to_string(&typescript)?, pinned_ts());
  Ok(())
}

/// The wrapper's `const` at module scope (no indent), in the TypeScript projection (`typed`) or the JavaScript one.
fn module_prelude(typed: bool) -> &'static str {
  match typed {
    true => {
      "const typewright$html = ((policy: { createHTML: (html: string) => string } | null) => {\n  return (html: string): string => {\n    return policy === null ? html : policy.createHTML(html);\n  };\n})(typeof trustedTypes === 'undefined' ? null : trustedTypes.createPolicy('typewright', { createHTML: (html: string): string => {\n  return html;\n} }));\n"
    }
    false => {
      "const typewright$html = ((policy) => {\n  return (html) => {\n    return policy === null ? html : policy.createHTML(html);\n  };\n})(typeof trustedTypes === 'undefined' ? null : trustedTypes.createPolicy('typewright', { createHTML: (html) => {\n  return html;\n} }));\n"
    }
  }
}

/// The ambient declaration's type, as both forms print it.
const DECLARED: &str = "trustedTypes: { createPolicy: (name: string, rules: { createHTML: (html: string) => string }) => { createHTML: (html: string) => string } } | undefined;";

/// A run of `el.innerHTML = '<p>w</p>'`, the one sink write the module programs hold.
fn run_write() -> Result<typewright::domain::ts_module::module_item::ModuleItem, Failure> {
  Ok(typewright::domain::ts_module::module_item::ModuleItem::Run(
    vec![Stmt::HtmlSink(Sink::InnerHtml {
      target: el()?,
      html: constant("<p>w</p>")?,
    })],
  ))
}

/// The run as printed, the same in both projections.
const RUN: &str = "(function () {\n  el.innerHTML = typewright$html('<p>w</p>');\n})();\n";

#[test]
fn a_module_that_writes_a_sink_declares_the_global_and_its_wrapper_after_its_imports()
-> Result<(), Failure> {
  // Test: an ES module of a side-effect import, a type import and a run writing a sink prints, in TypeScript,
  // both imports, then `declare global { var trustedTypes: ...; }`, then the wrapper, then the run; in JavaScript
  // the type import is erased and the wrapper follows the one import left. Both are emitted for the oracle.
  // Justification: Scott's ruling "One ambient declaration" (2026-11-18): `declare global` in a module, which this
  // file is by its syntax; the wrapper goes after the imports because an import must stay first in the reading
  // order a reader expects, and the type import, erased from JavaScript, must not leave the wrapper misplaced.
  let module = typewright::domain::ts_module::module::TsModule::module(
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    vec![
      typewright::domain::ts_module::module_item::ModuleItem::Import {
        specifier: String::from("x"),
        clause: typewright::domain::ts_module::import_clause::ImportClause::SideEffect,
      },
      typewright::domain::ts_module::module_item::ModuleItem::ImportType {
        specifier: String::from("y"),
        names: vec![typewright::domain::ts_module::import_name::ImportName::new(
          typewright::domain::js_literal::js_ident::JsIdent::new("A")?,
          typewright::domain::js_literal::js_ident::JsIdent::new("A")?,
        )],
      },
      run_write()?,
    ],
  );
  let ts = [
    "import 'x';\nimport type { A } from 'y';\ndeclare global {\n  var ",
    DECLARED,
    "\n}\n",
    module_prelude(true),
    RUN,
  ]
  .concat();
  let js = ["import 'x';\n", module_prelude(false), RUN].concat();
  let (typescript, javascript) = corpus::emit("html_sink_module", &module)?;
  std::assert_eq!(std::fs::read_to_string(&typescript)?, ts);
  std::assert_eq!(std::fs::read_to_string(&javascript)?, js);
  Ok(())
}

#[test]
fn a_module_with_no_import_or_export_declares_the_global_as_a_script_does() -> Result<(), Failure> {
  // Test: an ES module of one run writing a sink prints, in TypeScript, `declare var trustedTypes: ...;`, then the
  // wrapper, then the run; in JavaScript the wrapper and the run. Both are emitted for the oracle.
  // Justification: TypeScript reads a file with no import or export as a script, where `declare global` is refused
  // (TS2669), so the classic form is the one that type-checks; the file is still loaded as a module, where
  // `trustedTypes` is the browser's global all the same.
  let module = typewright::domain::ts_module::module::TsModule::module(
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    vec![run_write()?],
  );
  let ts = ["declare var ", DECLARED, "\n", module_prelude(true), RUN].concat();
  let js = [module_prelude(false), RUN].concat();
  let (typescript, javascript) = corpus::emit("html_sink_bare_module", &module)?;
  std::assert_eq!(std::fs::read_to_string(&typescript)?, ts);
  std::assert_eq!(std::fs::read_to_string(&javascript)?, js);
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

#[test]
fn the_untyped_nodes_cannot_reach_an_html_parser_that_has_no_typed_door() {
  // Test: a member name equal to any of the six HTML parsers that never had a typed sink (`setHTMLUnsafe`,
  // `parseHTMLUnsafe`, `createContextualFragment`, `parseFromString`, `srcdoc`, `execCommand`) is refused, each with
  // its own name in the refusal, so neither `element.setHTMLUnsafe(s)` nor `frame.srcdoc = s` can be built from a
  // member name.
  // Justification: each parses a string as HTML as the three typed sinks do, but no node takes a `TrustedHtml` for
  // it, so its untyped door is its only one and must be closed. This is the check, from outside the crate, of the
  // property `MemberName`'s unit test pins from inside.
  for name in [
    "setHTMLUnsafe",
    "parseHTMLUnsafe",
    "createContextualFragment",
    "parseFromString",
    "srcdoc",
    "execCommand",
  ] {
    std::assert_eq!(
      typewright::domain::ts_module::member_name::MemberName::new(name),
      std::result::Result::Err(typewright::error::ident_error::IdentError::HtmlSinkName {
        ident: std::string::String::from(name)
      }),
      "{name}"
    );
  }
}
