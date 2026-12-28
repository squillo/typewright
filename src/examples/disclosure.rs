//! `disclosure`: an FAQ-style show and hide button that reports its state to assistive technology.
//!
//! The problem: a button that shows and hides a panel must tell assistive technology whether the panel is
//! open (`aria-expanded`) and must really hide the panel when it is closed, for every such button on the
//! page independently. A button that opens a panel without updating `aria-expanded` is the classic defect.
//! The program walks every `button` of the page and skips one without an `aria-controls` attribute; each
//! other button gets one click listener, which finds its own panel by the id that the button's
//! `aria-controls` names, so no two buttons share state.
//!
//! The page it needs: one or more `button` elements with an `aria-controls` attribute naming a panel and
//! an `aria-expanded` attribute (`false` or `true`), and one element per panel whose id is that name
//! (shipped with the `hidden` attribute when closed).
//!
//! SCOPE LIMIT, stated plainly: the vectors that run this example assert ATTRIBUTE STATE only (the
//! `aria-expanded` value of each button and whether each panel carries `hidden`). Keyboard activation
//! (Enter and Space), focus order and what a screen reader announces are NOT tested: the harness host
//! dispatches only the click, ended and play events. A green run is therefore not accessibility
//! conformance evidence, and it is never a VPAT or HECVAT claim.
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
//! - 2026-11-05T14:35:49Z @AI(typewright-v1 D0): de-duplication. The panel lookup is the kit's `by_id_expr`
//!   (its id is the computed `aria-controls` value) and the result alias is the kit's `Made<T>`; the
//!   printed program is unchanged.
//! - 2026-11-06T01:06:03Z @AI(typewright-v1 D0): data contracts. The listener is registered by event type (`l0::listen::<Click>`) and the host members are the `host_member` consts; no event or member name is a string literal here.
//! - 2026-11-19T14:55:20Z @AI(typewright-v1, the typed layer's move, on the owner's rulings "Move and re-pin" and "Move now, first"): `src/domain/typed` is `src/rust`, and every `domain::typed` path is `rust` (path only; no behaviour change).
//! - 2026-11-27T23:50:33Z @AI(typewright-v1 SPD-4, on the owner's ruling "Root tests into one binary"): the test files its comments name moved to `tests/suite/`, each a module of the crate's one test binary; comments only.
//! - 2026-12-03T20:55:02Z @AI(typewright-v1 tour rebuild, on the owner's ruling "Rebuild on typed layer"): Build and check the typed tour replacement.
//! - 2026-12-03T23:21:47Z @AI(typewright-v1 06, on the owner's ruling "Approve, retire old later (Recommended)"): Pass the checked element to the Block attribute helper.
//! - 2026-12-04T04:13:16Z @AI(typewright-v1 tour retirement, on the owner's ruling "Approve, retire old later (Recommended)"): the untyped L0 original and its private helpers are retired; the typed program is the example, and the module documentation says so.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-24T17:58:30Z @AI(typewright-v1 0.2.0 Phase D door, on the owner's ruling "Opaque output (Recommended)"): a `Script` constructor returns a `Program`, so this file reads one (a test that still needs the body model reads it through the transitional `module()`).

/// Build the disclosure tour program through the typed layer.
///
/// # Errors
/// Returns the typed builder's scope or declaration refusal.
#[cfg(all(feature = "dom-html", feature = "dom-ui-events"))]
pub fn typed_disclosure()
-> std::result::Result<crate::rust::program::Program, crate::examples::l0::Failure> {
  Ok(crate::rust::script::Script::iife(
    crate::domain::artifact::script_kind::ScriptKind::Classic,
    crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let doc = b.document();
      let buttons = b.query_selector_all(&doc, crate::rust::dom::tags::ButtonTag)?;
      b.walk(&buttons, "button", |w, button| {
        let key = w.string("aria-controls");
        let has_id =
          crate::rust::dom::core::element::ElementMembers::has_attribute(&**button, &key)?;
        w.when(&has_id.strict_eq(&w.boolean(false)), |w| Ok(w.again()))?;
        w.listen(
          &**button,
          crate::rust::click::Click,
          "event",
          false,
          |b, _| {
            let open = b.constant(
              "open",
              &button
                .get_attribute(&b.string("aria-expanded"))?
                .strict_eq_value(&b.string("true")),
            )?;
            let id = b.constant("id", &button.get_attribute(&key)?)?;
            let id = b.guard_not_null(&id)?;
            let panel = b.constant("panel", &doc.get_element_by_id(&id)?)?;
            let panel = b.guard_not_null(&panel)?;
            let next = open.choose(&b.string("false"), &b.string("true"));
            crate::rust::dom::core::aria_mixin::AriaMixinMembers::set_aria_expanded(
              &**button, b, &next,
            )?;
            b.set_hidden_attribute(&panel, &open)
          },
        )?;
        Ok(w.again())
      })
    },
  )?)
}
