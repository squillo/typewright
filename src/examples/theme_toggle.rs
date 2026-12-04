//! `theme_toggle`: a light and dark theme switch that remembers the visitor's choice.
//!
//! The problem: a visitor who chose dark mode must still have it on the next visit, and a screen reader
//! must hear whether the toggle is on, which is what `aria-pressed` carries. The choice is stored under
//! the key `theme` in local storage; the page theme is the `data-theme` attribute of the document element.
//! A local typed arrow `apply` is the one place that sets both attributes, so a click and the load-time
//! restore cannot disagree. Every choice is a conditional EXPRESSION (`Expr::conditional`), never a
//! statement `if`, and the program has no `let` and no assignment: only constants and expression
//! statements.
//!
//! The page it needs: an element with id `theme-toggle`, `document.documentElement`, and `localStorage`.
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
//! - 2026-11-05T14:35:49Z @AI(PRD-875-EXT D0): de-duplication. The element lookup is the kit's `by_id`
//!   and the result alias is the kit's `Made<T>`; the printed program is unchanged.
//! - 2026-11-05T14:39:34Z @AI(PRD-875-EXT D0): gate G1 compile fix: the arrow body is statements, so each setAttribute call is wrapped with l0::run.
//! - 2026-11-06T01:06:03Z @AI(PRD-875-EXT D0): data contracts. The listener is registered by event type (`l0::listen::<Click>`) and the host members are the `host_member` consts; no event or member name is a string literal here.
//! - 2026-11-19T14:55:20Z @AI(PRD-875-EXT, the typed layer's move, on Scott's rulings "Move and re-pin" and "Move now, first"): `src/domain/typed` is `src/rust`, and every `domain::typed` path is `rust` (path only; no behaviour change).
//! - 2026-11-27T23:50:33Z @AI(PRD-875-EXT SPD-4, on Scott's ruling "Root tests into one binary"): the test files its comments name moved to `tests/suite/`, each a module of the crate's one test binary; comments only.
//! - 2026-12-03T20:55:02Z @AI(PRD-875-EXT tour rebuild, on Scott's ruling "Rebuild on typed layer"): Build and check the typed tour replacement.
//! - 2026-12-03T23:21:47Z @AI(PRD-875-EXT 06, on Scott's ruling "Approve, retire old later (Recommended)"): Pass the checked element to the Block attribute helper.

/// The model's expression type, under a short name for the helpers below.
type Expr = crate::domain::ts_module::expr::Expr;

/// A visitor who chose dark mode must still have it on the next visit, and a screen reader must hear
/// whether the toggle is on.
///
/// At load the saved choice is read from local storage and applied (dark when the saved value is dark,
/// light otherwise). A click flips the theme, saves the new choice and applies it. Applying sets
/// `data-theme` on the document element and `aria-pressed` on the toggle. The page must provide the
/// element id `theme-toggle`.
///
/// ```
/// let module = typewright::examples::theme_toggle::theme_toggle()?;
/// let artifact = typewright::domain::compile_native::compile_native(&module);
/// let (ts, js) = (artifact.ts(), artifact.js());
/// std::assert_ne!(ts, js);
/// std::assert_eq!(
///   js,
///   ts.replace(": MouseEvent", "").replace(": string", "").replace(": void", "").as_str()
/// );
/// std::assert!(js.contains("localStorage.getItem('theme')"));
/// std::assert!(js.contains("localStorage.setItem('theme', next)"));
/// std::assert!(js.contains("root.setAttribute('data-theme', "));
/// std::assert!(js.contains("toggle.setAttribute('aria-pressed', "));
/// std::assert_eq!(js.matches(" ? ").count(), 3);
/// std::assert!(!js.contains("if ("));
/// std::assert!(!js.contains("let "));
/// # std::result::Result::Ok::<(), std::boxed::Box<dyn std::error::Error>>(())
/// ```
pub fn theme_toggle() -> crate::examples::l0::Built {
  let toggle = crate::examples::l0::by_id("toggle", "theme-toggle")?;
  let document = crate::examples::l0::id("document")?;
  let element = crate::examples::l0::dot(document, "documentElement")?;
  let root = crate::examples::l0::bind("root", std::option::Option::None, element)?;
  let arrow = apply_arrow()?;
  let define = crate::examples::l0::bind("apply", std::option::Option::None, arrow)?;
  let saved = restored_theme()?;
  let first = crate::examples::l0::apply("apply", std::vec![saved])?;
  let boot = crate::examples::l0::run(first);
  let handler = flip_handler()?;
  let listen = crate::examples::l0::listen::<crate::examples::l0::Click>(
    crate::examples::l0::id("toggle")?,
    handler,
    false,
  )?;
  let body = std::vec![toggle, root, define, boot, listen];
  std::result::Result::Ok(crate::examples::l0::page(body))
}

/// `theme === 'dark' ? dark : light`, for the typed parameter `theme` of the local arrow.
fn tone(dark: &str, light: &str) -> crate::examples::l0::Made<Expr> {
  let theme = crate::examples::l0::id("theme")?;
  let is_dark = crate::examples::l0::eq(theme, Expr::string("dark"));
  let choice = Expr::conditional(is_dark, Expr::string(dark), Expr::string(light));
  std::result::Result::Ok(choice)
}

/// The local arrow `(theme: string): void => { ... }`: sets `data-theme` on the root and `aria-pressed`
/// on the toggle from the one value it is given.
fn apply_arrow() -> crate::examples::l0::Made<Expr> {
  let root = crate::examples::l0::id("root")?;
  let theme = crate::examples::l0::id("theme")?;
  let page_args = std::vec![Expr::string("data-theme"), theme];
  let page_theme = crate::examples::l0::call(root, "setAttribute", page_args)?;
  let toggle = crate::examples::l0::id("toggle")?;
  let pressed_args = std::vec![Expr::string("aria-pressed"), tone("true", "false")?];
  let pressed = crate::examples::l0::call(toggle, "setAttribute", pressed_args)?;
  let string_type = std::option::Option::Some(crate::domain::ts_module::types::TsType::String);
  let void_type = std::option::Option::Some(crate::domain::ts_module::types::TsType::Void);
  let params = std::vec![("theme", string_type)];
  let body = std::vec![
    crate::examples::l0::run(page_theme),
    crate::examples::l0::run(pressed)
  ];
  crate::examples::l0::arrow(params, void_type, body)
}

/// The theme to apply at load: dark when the saved choice is dark, light otherwise (including no choice).
fn restored_theme() -> crate::examples::l0::Made<Expr> {
  let storage = crate::examples::l0::id("localStorage")?;
  let saved = crate::examples::l0::call(storage, "getItem", std::vec![Expr::string("theme")])?;
  let is_dark = crate::examples::l0::eq(saved, Expr::string("dark"));
  let choice = Expr::conditional(is_dark, Expr::string("dark"), Expr::string("light"));
  std::result::Result::Ok(choice)
}

/// The click listener: the opposite of the current `data-theme`, saved, then applied.
fn flip_handler() -> crate::examples::l0::Made<Expr> {
  let root = crate::examples::l0::id("root")?;
  let attribute = std::vec![Expr::string("data-theme")];
  let read = crate::examples::l0::call(root, "getAttribute", attribute)?;
  let current = crate::examples::l0::eq(read, Expr::string("dark"));
  let opposite = Expr::conditional(current, Expr::string("light"), Expr::string("dark"));
  let next = crate::examples::l0::bind("next", std::option::Option::None, opposite)?;
  let storage = crate::examples::l0::id("localStorage")?;
  let key = std::vec![Expr::string("theme"), crate::examples::l0::id("next")?];
  let save = crate::examples::l0::run(crate::examples::l0::call(storage, "setItem", key)?);
  let next_arg = std::vec![crate::examples::l0::id("next")?];
  let again = crate::examples::l0::run(crate::examples::l0::apply("apply", next_arg)?);
  let body = std::vec![next, save, again];
  crate::examples::l0::on_click(body)
}

/// Build the theme toggle tour program through the typed layer.
///
/// # Errors
/// Returns the typed builder's scope or declaration refusal.
#[cfg(all(
  feature = "dom-window",
  feature = "dom-files-storage",
  feature = "dom-ui-events"
))]
pub fn typed_theme_toggle() -> crate::examples::l0::Built {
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
