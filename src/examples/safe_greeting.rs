//! `safe_greeting`: put a visitor's registered name into a page's script as text, however hostile the name.
//!
//! The problem it solves. A server renders a page whose script greets the visitor by the name they
//! registered with. A name holding a quote, a backslash, `</script>`, `<!--` or a line separator must stay
//! text: it must never end the script block, break out of the string it sits in, or run. The one string
//! encoder (SQUILLO_BOOK ch15 §527) does that for every string the model prints, so this example only
//! hands the name to `Expr::string` and shows what comes out. The greeting is written through
//! `textContent`, which is not an HTML sink.
//!
//! Layer and claim. This is an L0 program (`domain::ts_module`), built through the shared kit
//! `examples::l0`; the typed layer has neither `getElementById` nor `textContent` yet. The PRD-875 claims
//! "well-typed by construction" and "zero `tsc` diagnostics" cover the typed layer only, so they do NOT
//! cover this example, and it is not worded as type-checked, `tsc`-clean, or proven in browsers (rungs R6
//! and R7 are not run). It IS covered by the printer's own well-formedness (the oxc parse-back, R3, and the
//! erasure equivalence, R4, through the corpus pair) and by the Boa half of "erases to JavaScript whose
//! behaviour equals the declared vectors".
//!
//! Where it is pinned. Its printed bytes: `tests/suite/examples_tour.rs`, together with a byte scan of both
//! projections for the bare hazards, which Boa cannot do (a JavaScript engine accepts a raw `</script>`
//! inside a string, so only a scan sees that hazard). Its behaviour vectors, run in Boa against a DOM:
//! `harness/tests/suite/examples_tour.rs`, which calls this function and never rebuilds the program.
//! GENERIC ONLY (SQUILLO_BOOK ch15 §478).
//!
//! Revision History
//! - 2026-11-05T14:26:50Z @AI(PRD-875-EXT D0): NEW. An L0 example of the one string encoder, with doctests
//!   that state structure and scan the printed bytes for the bare hazards.
//! - 2026-11-05T14:35:49Z @AI(PRD-875-EXT D0): de-duplication. The element lookup is the kit's `by_id`;
//!   the printed program is unchanged.
//! - 2026-11-27T23:50:33Z @AI(PRD-875-EXT SPD-4, on Scott's ruling "Root tests into one binary"): the test files its comments name moved to `tests/suite/`, each a module of the crate's one test binary; comments only.
//! - 2026-12-03T20:55:02Z @AI(PRD-875-EXT tour rebuild, on Scott's ruling "Rebuild on typed layer"): Build and check the typed tour replacement.

/// A server renders a page whose script greets the visitor by the name they registered with, and a name
/// holding a quote, `</script>` or a line separator must stay text: it must never end the script block,
/// break the string, or run.
///
/// The program binds the name as a typed string, looks up the element with id `greeting`, and writes
/// `'Hello, ' + visitor` to its `textContent`. The name reaches the page only through the one string
/// encoder. Only the annotation on the name's slot differs between the two projections:
///
/// ```
/// let module = typewright::examples::safe_greeting::safe_greeting("O'Neil")?;
/// let artifact = typewright::domain::compile_native::compile_native(&module);
/// std::assert!(artifact.ts().contains("const visitor: string = 'O\\'Neil';"));
/// std::assert!(artifact.js().contains("const visitor = 'O\\'Neil';"));
/// std::assert_eq!(artifact.ts().replace(": string", ""), artifact.js());
/// std::assert!(artifact.js().contains("document.getElementById('greeting')"));
/// std::assert!(artifact.js().contains("greeting.textContent = 'Hello, ' + visitor;"));
/// # std::result::Result::Ok::<(), std::boxed::Box<dyn std::error::Error>>(())
/// ```
///
/// A hostile name stays text. The printed bytes hold none of the bare hazards (the closing script tag, the
/// comment opener, the two line separators); the closing script tag is printed in its escaped form. The
/// hazards are written below as Rust escapes, so this file holds none of them raw:
///
/// ```
/// let hostile = "it's \\ \u{3c}/script> \u{3c}!-- \u{2028} \u{2029}\n";
/// let module = typewright::examples::safe_greeting::safe_greeting(hostile)?;
/// let artifact = typewright::domain::compile_native::compile_native(&module);
/// for printed in [artifact.ts(), artifact.js()] {
///   std::assert!(!printed.contains("\u{3c}/script"));
///   std::assert!(!printed.contains("\u{3c}!--"));
///   std::assert!(!printed.contains('\u{2028}'));
///   std::assert!(!printed.contains('\u{2029}'));
///   std::assert!(printed.contains("\\u003c/script>"));
/// }
/// # std::result::Result::Ok::<(), std::boxed::Box<dyn std::error::Error>>(())
/// ```
pub fn safe_greeting(visitor: &str) -> crate::examples::l0::Built {
  let name = crate::examples::l0::bind(
    "visitor",
    std::option::Option::Some(crate::domain::ts_module::types::TsType::String),
    crate::domain::ts_module::expr::Expr::string(visitor),
  )?;
  let node = crate::examples::l0::by_id("greeting", "greeting")?;
  let hello = crate::examples::l0::set(
    crate::examples::l0::id("greeting")?,
    "textContent",
    crate::examples::l0::plus(
      crate::domain::ts_module::expr::Expr::string("Hello, "),
      crate::examples::l0::id("visitor")?,
    ),
  )?;
  std::result::Result::Ok(crate::examples::l0::page(std::vec![name, node, hello]))
}

/// Build the safe greeting tour program through the typed layer.
///
/// # Errors
/// Returns the typed builder's scope or declaration refusal.
#[cfg(feature = "dom-html")]
pub fn typed_safe_greeting(visitor: &str) -> crate::examples::l0::Built {
  Ok(crate::rust::script::Script::iife(
    crate::domain::artifact::script_kind::ScriptKind::Classic,
    crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let visitor = b.constant("visitor", &b.string(visitor))?;
      let found = b.document().get_element_by_id(&b.string("greeting"))?;
      let greeting = b.constant("greeting", &found)?;
      let greeting = b.guard_instance_of::<_, crate::rust::dom::html::html_paragraph_element::HtmlParagraphElement>(&greeting)?;
      greeting.set_text_content(b, &b.string("Hello, ").concat(&visitor))
    },
  )?)
}
