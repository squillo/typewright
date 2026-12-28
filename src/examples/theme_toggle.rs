//! `theme_toggle`: a light and dark theme switch that remembers the visitor's choice.
//!
//! The problem: a visitor who chose dark mode must still have it on the next visit, and a screen reader
//! must hear whether the toggle is on, which is what `aria-pressed` carries. The choice is stored under
//! the key `theme` in local storage; the page theme is the `data-theme` attribute of the document element.
//! A local typed arrow `apply` is the one place that sets both, so a click and the load-time restore cannot
//! disagree.
//!
//! The page it needs: an element with id `theme-toggle`, `document.documentElement`, and `localStorage`. A
//! page without the toggle is left alone.
//!
//! Layer and what covers it: the program is built only through the typed layer (`rust`). Its printed
//! TypeScript is pinned byte for byte, with the JavaScript as that pin minus its annotation spellings, in
//! `tests/suite/examples_tour.rs`, which also writes its labelled corpus pair for the independent oracle;
//! the Boa vectors that run it are in `harness/tests/suite/examples_tour.rs`, and its reload chain and its
//! shared-page scenario in `harness/tests/suite/end_to_end.rs`. It has not been run in a browser. The
//! untyped L0 original that this program replaced is retired. GENERIC ONLY (the design book ch15 §478).
//!
//! Revision History
//! - 2026-11-05T14:25:26Z @AI(typewright-v1 D0): NEW.
//! - 2026-11-05T14:35:49Z @AI(typewright-v1 D0): de-duplication. The element lookup is the kit's `by_id`
//!   and the result alias is the kit's `Made<T>`; the printed program is unchanged.
//! - 2026-11-05T14:39:34Z @AI(typewright-v1 D0): gate G1 compile fix: the arrow body is statements, so each setAttribute call is wrapped with l0::run.
//! - 2026-11-06T01:06:03Z @AI(typewright-v1 D0): data contracts. The listener is registered by event type (`l0::listen::<Click>`) and the host members are the `host_member` consts; no event or member name is a string literal here.
//! - 2026-11-19T14:55:20Z @AI(typewright-v1, the typed layer's move, on the owner's rulings "Move and re-pin" and "Move now, first"): `src/domain/typed` is `src/rust`, and every `domain::typed` path is `rust` (path only; no behaviour change).
//! - 2026-11-27T23:50:33Z @AI(typewright-v1 SPD-4, on the owner's ruling "Root tests into one binary"): the test files its comments name moved to `tests/suite/`, each a module of the crate's one test binary; comments only.
//! - 2026-12-03T20:55:02Z @AI(typewright-v1 tour rebuild, on the owner's ruling "Rebuild on typed layer"): Build and check the typed tour replacement.
//! - 2026-12-03T23:21:47Z @AI(typewright-v1 06, on the owner's ruling "Approve, retire old later (Recommended)"): Pass the checked element to the Block attribute helper.
//! - 2026-12-04T04:13:16Z @AI(typewright-v1 tour retirement, on the owner's ruling "Approve, retire old later (Recommended)"): the untyped L0 original and its private helpers are retired; the typed program is the example, and the module documentation says so.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-24T17:58:30Z @AI(typewright-v1 0.2.0 Phase D door, on the owner's ruling "Opaque output (Recommended)"): a `Script` constructor returns a `Program`, so this file reads one (a test that still needs the body model reads it through the transitional `module()`).

/// Build the theme toggle tour program through the typed layer.
///
/// # Errors
/// Returns the typed builder's scope or declaration refusal.
#[cfg(all(
  feature = "dom-window",
  feature = "dom-files-storage",
  feature = "dom-ui-events"
))]
pub fn typed_theme_toggle()
-> std::result::Result<crate::rust::program::Program, crate::examples::l0::Failure> {
  Ok(crate::rust::script::Script::iife(
    crate::domain::artifact::script_kind::ScriptKind::Classic,
    crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let doc = b.document();
      let toggle = b.constant("toggle", &doc.get_element_by_id(&b.string("theme-toggle"))?)?;
      let toggle = b.guard_not_null(&toggle)?;
      let root = b.constant(
        "root",
        &crate::rust::dom::core::document::DocumentMembers::document_element(&*doc)?,
      )?;
      let apply = b.void_arrow1::<crate::rust::ts_string::TsString, _>("theme", |b, theme| {
        b.set_data_attribute(
          &root,
          crate::rust::html_attribute::DataAttribute::Theme,
          theme,
        )?;
        let pressed = theme
          .strict_eq(&b.string("dark"))
          .choose(&b.string("true"), &b.string("false"));
        crate::rust::dom::core::aria_mixin::AriaMixinMembers::set_aria_pressed(
          &*toggle, b, &pressed,
        )
      })?;
      let apply = b.constant("apply", &apply)?;
      let storage = b.local_storage()?;
      let theme = crate::rust::dom::files_storage::storage::StorageMembers::get_item(
        &storage,
        &b.string("theme"),
      )?;
      b.run(
        &apply.call1(
          &theme
            .strict_eq_value(&b.string("dark"))
            .choose(&b.string("dark"), &b.string("light")),
        ),
      )?;
      b.listen(
        &*toggle,
        crate::rust::click::Click,
        "event",
        false,
        |b, _| {
          let current = root.get_attribute(&b.string("data-theme"))?;
          let next = b.constant(
            "next",
            &current
              .strict_eq_value(&b.string("dark"))
              .choose(&b.string("light"), &b.string("dark")),
          )?;
          let write = crate::rust::dom::files_storage::storage::StorageMembers::set_item(
            &storage,
            &b.string("theme"),
            &next,
          )?;
          b.run(&write)?;
          b.run(&apply.call1(&next))
        },
      )
    },
  )?)
}
