//! `consent_banner`: a cookie-consent banner that asks once and then stays out of the way.
//!
//! The problem: a site must ask a visitor for cookie consent exactly once. The banner shows until the
//! visitor accepts, the answer is remembered in a cookie, and every later page load hides the banner at
//! once. A cookie that merely ends in the consent name (`noconsent=yes`) must not count as consent, so the
//! program searches the cookie jar after a `; ` separator that it adds itself.
//!
//! The page it needs: an element with id `consent-banner` (the banner; it may ship with the `hidden`
//! attribute), an element with id `consent-accept` (the accept control), and `document.cookie`. A page
//! missing either element is left alone.
//!
//! Layer and what covers it: the program is built only through the typed layer (`rust`). Its printed
//! TypeScript is pinned byte for byte, with the JavaScript as that pin minus its annotation spellings, in
//! `tests/suite/examples_tour.rs`, which also writes its labelled corpus pair for the independent oracle;
//! the Boa vectors that run it are in `harness/tests/suite/examples_tour.rs`. It has not been run in a
//! browser. The untyped L0 original that this program replaced is retired. GENERIC ONLY (the design book ch15
//! §478).
//!
//! Revision History
//! - 2026-11-05T14:25:26Z @AI(typewright-v1 D0): NEW.
//! - 2026-11-05T14:35:49Z @AI(typewright-v1 D0): de-duplication. The element lookups are the kit's `by_id`
//!   and the result alias is the kit's `Made<T>`; the printed program is unchanged.
//! - 2026-11-06T01:06:03Z @AI(typewright-v1 D0): data contracts. The listener is registered by event type (`l0::listen::<Click>`) and the host members are the `host_member` consts; no event or member name is a string literal here.
//! - 2026-11-19T14:55:20Z @AI(typewright-v1, the typed layer's move, on the owner's rulings "Move and re-pin" and "Move now, first"): `src/domain/typed` is `src/rust`, and every `domain::typed` path is `rust` (path only; no behaviour change).
//! - 2026-11-27T23:50:33Z @AI(typewright-v1 SPD-4, on the owner's ruling "Root tests into one binary"): the test files its comments name moved to `tests/suite/`, each a module of the crate's one test binary; comments only.
//! - 2026-12-03T20:55:02Z @AI(typewright-v1 tour rebuild, on the owner's ruling "Rebuild on typed layer"): Build and check the typed tour replacement.
//! - 2026-12-03T23:21:47Z @AI(typewright-v1 06, on the owner's ruling "Approve, retire old later (Recommended)"): Pass the checked element to the Block attribute helper.
//! - 2026-12-04T04:13:16Z @AI(typewright-v1 tour retirement, on the owner's ruling "Approve, retire old later (Recommended)"): the untyped L0 original and its private helpers are retired; the typed program is the example, and the module documentation says so.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-24T17:58:30Z @AI(typewright-v1 0.2.0 Phase D door, on the owner's ruling "Opaque output (Recommended)"): a `Script` constructor returns a `Program`, so this file reads one (a test that still needs the body model reads it through the transitional `module()`).

/// Build the consent banner tour program through the typed layer.
///
/// # Errors
/// Returns the typed builder's scope or declaration refusal.
#[cfg(feature = "dom-ui-events")]
pub fn typed_consent_banner()
-> std::result::Result<crate::rust::program::Program, crate::examples::l0::Failure> {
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
