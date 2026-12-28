//! `safe_greeting`: put a visitor's registered name into a page's script as text, however hostile the name.
//!
//! The problem it solves. A server renders a page whose script greets the visitor by the name they
//! registered with. A name holding a quote, a backslash, `</script>`, `<!--` or a line separator must stay
//! text: it must never end the script block, break out of the string it sits in, or run. The one string
//! encoder (the design book ch15 §527) does that for every string the model prints, so this example only
//! hands the name to the typed layer's string and shows what comes out. The greeting is written through
//! `textContent`, which is not an HTML sink, to a `p` element; a page whose `greeting` is not a `p` is left
//! alone.
//!
//! Layer and what covers it: the program is built only through the typed layer (`rust`). Its printed
//! TypeScript is pinned byte for byte in `tests/suite/examples_tour.rs`, which also writes its labelled
//! corpus pair for the independent oracle. Its behaviour vectors, run in Boa against a DOM, are in
//! `harness/tests/suite/examples_tour.rs`, together with a byte scan of both projections for the bare
//! hazards, which Boa cannot do (a JavaScript engine accepts a raw `</script>` inside a string, so only a
//! scan sees that hazard); the doctest below makes the same scan. It is not proven in browsers. The untyped
//! L0 original that this program replaced is retired. GENERIC ONLY (the design book ch15 §478).
//!
//! Revision History
//! - 2026-11-05T14:26:50Z @AI(typewright-v1 D0): NEW. An L0 example of the one string encoder, with doctests
//!   that state structure and scan the printed bytes for the bare hazards.
//! - 2026-11-05T14:35:49Z @AI(typewright-v1 D0): de-duplication. The element lookup is the kit's `by_id`;
//!   the printed program is unchanged.
//! - 2026-11-27T23:50:33Z @AI(typewright-v1 SPD-4, on the owner's ruling "Root tests into one binary"): the test files its comments name moved to `tests/suite/`, each a module of the crate's one test binary; comments only.
//! - 2026-12-03T20:55:02Z @AI(typewright-v1 tour rebuild, on the owner's ruling "Rebuild on typed layer"): Build and check the typed tour replacement.
//! - 2026-12-04T04:13:16Z @AI(typewright-v1 tour retirement, on the owner's ruling "Approve, retire old later (Recommended)"): the untyped L0 original and its private helpers are retired; the typed program is the example, and the module documentation says so. The hazard-scan doctest moves onto `typed_safe_greeting`, its assertions unchanged.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-24T17:58:30Z @AI(typewright-v1 0.2.0 Phase D door, on the owner's ruling "Opaque output (Recommended)"): a `Script` constructor returns a `Program`, so this file reads one (a test that still needs the body model reads it through the transitional `module()`).

/// Build the safe greeting tour program through the typed layer.
///
/// A hostile name stays text. The printed bytes hold none of the bare hazards (the closing script tag, the
/// comment opener, the two line separators); the closing script tag is printed in its escaped form. The
/// hazards are written below as Rust escapes, so this file holds none of them raw:
///
/// ```
/// let hostile = "it's \\ \u{3c}/script> \u{3c}!-- \u{2028} \u{2029}\n";
/// let program = typewright::examples::safe_greeting::typed_safe_greeting(hostile)?;
/// for printed in [program.ts(), program.js()] {
///   std::assert!(!printed.contains("\u{3c}/script"));
///   std::assert!(!printed.contains("\u{3c}!--"));
///   std::assert!(!printed.contains('\u{2028}'));
///   std::assert!(!printed.contains('\u{2029}'));
///   std::assert!(printed.contains("\\u003c/script>"));
/// }
/// # std::result::Result::Ok::<(), std::boxed::Box<dyn std::error::Error>>(())
/// ```
///
/// # Errors
/// Returns the typed builder's scope or declaration refusal.
#[cfg(feature = "dom-html")]
pub fn typed_safe_greeting(
  visitor: &str,
) -> std::result::Result<crate::rust::program::Program, crate::examples::l0::Failure> {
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
