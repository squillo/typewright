//! `consent_banner`: a cookie-consent banner that asks once and then stays out of the way.
//!
//! The problem: a site must ask a visitor for cookie consent exactly once. The banner shows until the
//! visitor accepts, the answer is remembered in a cookie, and every later page load hides the banner at
//! once. A cookie that merely ends in the consent name (`noconsent=yes`) must not count as consent, so the
//! program searches the cookie jar after a `; ` separator that it adds itself. The choice between hiding
//! and showing at load is a conditional EXPRESSION (`Expr::conditional`), never a statement `if`.
//!
//! The page it needs: an element with id `consent-banner` (the banner; it may ship with the `hidden`
//! attribute) and an element with id `consent-accept` (the accept control), and `document.cookie`.
//!
//! Layer and claim: this is an L0 program, built from the body model (`domain::ts_module`) through the
//! shared kit `examples::l0`, not through the typed layer. Claims (a) "well-typed by construction" and
//! (b) "zero `tsc` diagnostics" cover the typed layer (`rust`) only, so they do not cover it.
//! What covers it is the printer's own well-formedness (the oxc parse-back and the erasure equivalence,
//! rungs R3 and R4) and the Boa half of claim (c): the behaviour vectors. It has not been run in a
//! browser (rungs R6 and R7 are not run).
//!
//! Its printed bytes are pinned in `tests/suite/examples_tour.rs`; the Boa vectors that run it are in
//! `harness/tests/suite/examples_tour.rs`. GENERIC ONLY (SQUILLO_BOOK ch15 §478).
//!
//! Revision History
//! - 2026-11-05T14:25:26Z @AI(PRD-875-EXT D0): NEW.
//! - 2026-11-05T14:35:49Z @AI(PRD-875-EXT D0): de-duplication. The element lookups are the kit's `by_id`
//!   and the result alias is the kit's `Made<T>`; the printed program is unchanged.
//! - 2026-11-06T01:06:03Z @AI(PRD-875-EXT D0): data contracts. The listener is registered by event type (`l0::listen::<Click>`) and the host members are the `host_member` consts; no event or member name is a string literal here.
//! - 2026-11-19T14:55:20Z @AI(PRD-875-EXT, the typed layer's move, on Scott's rulings "Move and re-pin" and "Move now, first"): `src/domain/typed` is `src/rust`, and every `domain::typed` path is `rust` (path only; no behaviour change).
//! - 2026-11-27T23:50:33Z @AI(PRD-875-EXT SPD-4, on Scott's ruling "Root tests into one binary"): the test files its comments name moved to `tests/suite/`, each a module of the crate's one test binary; comments only.
//! - 2026-12-03T20:55:02Z @AI(PRD-875-EXT tour rebuild, on Scott's ruling "Rebuild on typed layer"): Build and check the typed tour replacement.
//! - 2026-12-03T23:21:47Z @AI(PRD-875-EXT 06, on Scott's ruling "Approve, retire old later (Recommended)"): Pass the checked element to the Block attribute helper.

/// The model's expression type, under a short name for the helpers below.
type Expr = crate::domain::ts_module::expr::Expr;

/// A site must ask for cookie consent once: the banner shows until the visitor accepts, the answer is
/// remembered in a cookie, and later page loads hide the banner at once.
///
/// At load the banner is hidden when the consent cookie is already present and shown otherwise (one
/// conditional expression). A click on the accept control writes the consent cookie with a one-year
/// `Max-Age` and hides the banner. The page must provide the element ids `consent-banner` and
/// `consent-accept`.
///
/// ```
/// let module = typewright::examples::consent_banner::consent_banner()?;
/// let artifact = typewright::domain::compile_native::compile_native(&module);
/// let (ts, js) = (artifact.ts(), artifact.js());
/// std::assert_ne!(ts, js);
/// std::assert_eq!(js, ts.replace(": MouseEvent", "").replace(": void", "").as_str());
/// std::assert!(js.contains("document.cookie = 'consent=yes; Max-Age="));
/// std::assert!(js.contains("; Path=/; SameSite=Lax';"));
/// std::assert!(js.contains("('; ' + document.cookie).includes("));
/// std::assert_eq!(js.matches(" ? ").count(), 1);
/// std::assert!(!js.contains("if ("));
/// # std::result::Result::Ok::<(), std::boxed::Box<dyn std::error::Error>>(())
/// ```
pub fn consent_banner() -> crate::examples::l0::Built {
  let banner = crate::examples::l0::by_id("banner", "consent-banner")?;
  let accept = crate::examples::l0::by_id("accept", "consent-accept")?;
  let hide = on_banner(
    "setAttribute",
    std::vec![Expr::string("hidden"), Expr::string("")],
  )?;
  let show = on_banner("removeAttribute", std::vec![Expr::string("hidden")])?;
  let seen = consent_seen()?;
  let boot = crate::examples::l0::run(Expr::conditional(seen, hide.clone(), show));
  let answer = crate::examples::l0::set(
    crate::examples::l0::id("document")?,
    "cookie",
    Expr::string("consent=yes; Max-Age=31536000; Path=/; SameSite=Lax"),
  )?;
  let click = std::vec![answer, crate::examples::l0::run(hide)];
  let handler = crate::examples::l0::on_click(click)?;
  let listen = crate::examples::l0::listen::<crate::examples::l0::Click>(
    crate::examples::l0::id("accept")?,
    handler,
    false,
  )?;
  let body = std::vec![banner, accept, boot, listen];
  std::result::Result::Ok(crate::examples::l0::page(body))
}

/// `banner.method(args)`: a call on the local constant that holds the banner element.
fn on_banner(method: &str, args: std::vec::Vec<Expr>) -> crate::examples::l0::Made<Expr> {
  crate::examples::l0::call(crate::examples::l0::id("banner")?, method, args)
}

/// Whether the cookie jar, with a leading separator added, holds the consent cookie. The added separator
/// is what keeps a cookie that only ends in the consent name from counting. The looser `+` receiver of
/// `includes` is printed in parentheses by the printer.
fn consent_seen() -> crate::examples::l0::Made<Expr> {
  let jar = crate::examples::l0::plus(
    Expr::string("; "),
    crate::examples::l0::dot(crate::examples::l0::id("document")?, "cookie")?,
  );
  let needle = std::vec![Expr::string("; consent=yes")];
  crate::examples::l0::call(jar, "includes", needle)
}

/// Build the consent banner tour program through the typed layer.
///
/// # Errors
/// Returns the typed builder's scope or declaration refusal.
#[cfg(feature = "dom-ui-events")]
pub fn typed_consent_banner() -> crate::examples::l0::Built {
  Ok(crate::rust::script::Script::iife(
    crate::domain::artifact::script_kind::ScriptKind::Classic,
    crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let doc = b.document();
      let banner = b.constant(
        "banner",
        &doc.get_element_by_id(&b.string("consent-banner"))?,
      )?;
      let banner = b.guard_not_null(&banner)?;
      let accept = b.constant(
        "accept",
        &doc.get_element_by_id(&b.string("consent-accept"))?,
      )?;
      let accept = b.guard_not_null(&accept)?;
      let cookie = crate::rust::dom::core::document::DocumentMembers::cookie(&*doc)?;
      let consent = b
        .string("; ")
        .concat(&cookie)
        .includes(&b.string("; consent=yes"));
      b.set_hidden_attribute(&banner, &consent)?;
      b.listen(
        &*accept,
        crate::rust::click::Click,
        "event",
        false,
        |b, _| {
          crate::rust::dom::core::document::DocumentMembers::set_cookie(
            &*doc,
            b,
            &b.string("consent=yes; Max-Age=31536000; Path=/; SameSite=Lax"),
          )?;
          b.set_hidden_attribute(&banner, &b.boolean(true))
        },
      )
    },
  )?)
}
