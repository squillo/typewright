//! `disclosure`: an FAQ-style show and hide button that reports its state to assistive technology.
//!
//! The problem: a button that shows and hides a panel must tell assistive technology whether the panel is
//! open (`aria-expanded`) and must really hide the panel when it is closed, for every such button on the
//! page independently. A button that opens a panel without updating `aria-expanded` is the classic defect.
//! Every button that matches `button[aria-controls]` gets one click listener; the listener finds its own
//! panel by the id that the button's `aria-controls` names, so no two buttons share state. Opening or
//! closing is a conditional EXPRESSION (`Expr::conditional`), never a statement `if`.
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
//! - 2026-11-05T14:35:49Z @AI(PRD-875-EXT D0): de-duplication. The panel lookup is the kit's `by_id_expr`
//!   (its id is the computed `aria-controls` value) and the result alias is the kit's `Made<T>`; the
//!   printed program is unchanged.
//! - 2026-11-06T01:06:03Z @AI(PRD-875-EXT D0): data contracts. The listener is registered by event type (`l0::listen::<Click>`) and the host members are the `host_member` consts; no event or member name is a string literal here.
//! - 2026-11-19T14:55:20Z @AI(PRD-875-EXT, the typed layer's move, on Scott's rulings "Move and re-pin" and "Move now, first"): `src/domain/typed` is `src/rust`, and every `domain::typed` path is `rust` (path only; no behaviour change).
//! - 2026-11-27T23:50:33Z @AI(PRD-875-EXT SPD-4, on Scott's ruling "Root tests into one binary"): the test files its comments name moved to `tests/suite/`, each a module of the crate's one test binary; comments only.
//! - 2026-12-03T20:55:02Z @AI(PRD-875-EXT tour rebuild, on Scott's ruling "Rebuild on typed layer"): Build and check the typed tour replacement.
//! - 2026-12-03T23:21:47Z @AI(PRD-875-EXT 06, on Scott's ruling "Approve, retire old later (Recommended)"): Pass the checked element to the Block attribute helper.

/// The model's expression type, under a short name for the helpers below.
type Expr = crate::domain::ts_module::expr::Expr;

/// The model's statement type, under a short name for the helpers below.
type Stmt = crate::domain::ts_module::stmt::Stmt;

/// What the helper that builds the listener body returns.
type Steps = std::result::Result<std::vec::Vec<Stmt>, crate::examples::l0::Failure>;

/// A button that shows and hides a panel must tell assistive technology whether the panel is open and
/// must really hide the panel when it is closed, for every such button on the page independently.
///
/// Every `button[aria-controls]` gets a click listener. The listener reads whether its button is
/// expanded, flips `aria-expanded`, looks its panel up by the id in `aria-controls`, and sets or removes
/// `hidden` on that panel.
///
/// SCOPE LIMIT: the vectors for this example assert ATTRIBUTE STATE only. Keyboard activation, focus
/// order and screen-reader output are NOT tested, so a green run is not accessibility conformance
/// evidence and is never a VPAT or HECVAT claim.
///
/// ```
/// let module = typewright::examples::disclosure::disclosure()?;
/// let artifact = typewright::domain::compile_native::compile_native(&module);
/// let (ts, js) = (artifact.ts(), artifact.js());
/// std::assert_ne!(ts, js);
/// std::assert_eq!(
///   js,
///   ts.replace(": MouseEvent", "").replace(": Element", "").replace(": void", "").as_str()
/// );
/// std::assert!(js.contains("querySelectorAll('button[aria-controls]').forEach("));
/// std::assert!(js.contains("'aria-expanded'"));
/// std::assert!(js.contains("'aria-controls'"));
/// std::assert!(js.contains("'hidden'"));
/// std::assert_eq!(js.matches(" ? ").count(), 2);
/// std::assert!(!js.contains("if ("));
/// # std::result::Result::Ok::<(), std::boxed::Box<dyn std::error::Error>>(())
/// ```
pub fn disclosure() -> crate::examples::l0::Built {
  let click = crate::examples::l0::on_click(click_body()?)?;
  let button = crate::examples::l0::id("button")?;
  let listen = crate::examples::l0::listen::<crate::examples::l0::Click>(button, click, false)?;
  let element = crate::domain::ts_module::types::TsType::Dom(
    crate::domain::ts_module::dom_interface::DomInterface::Element,
  );
  let element_type = std::option::Option::Some(element);
  let void_type = std::option::Option::Some(crate::domain::ts_module::types::TsType::Void);
  let params = std::vec![("button", element_type)];
  let body = std::vec![listen];
  let each = crate::examples::l0::arrow(params, void_type, body)?;
  let all = crate::examples::l0::call(
    crate::examples::l0::id("document")?,
    "querySelectorAll",
    std::vec![Expr::string("button[aria-controls]")],
  )?;
  let visit = crate::examples::l0::call(all, "forEach", std::vec![each])?;
  let page = std::vec![crate::examples::l0::run(visit)];
  std::result::Result::Ok(crate::examples::l0::page(page))
}

/// `button.getAttribute(name)`, on the arrow parameter `button`.
fn attribute(name: &str) -> crate::examples::l0::Made<Expr> {
  crate::examples::l0::call(
    crate::examples::l0::id("button")?,
    "getAttribute",
    std::vec![Expr::string(name)],
  )
}

/// `panel.method(args)`, on the local constant that holds this button's panel.
fn on_panel(method: &str, args: std::vec::Vec<Expr>) -> crate::examples::l0::Made<Expr> {
  crate::examples::l0::call(crate::examples::l0::id("panel")?, method, args)
}

/// The listener body: remember whether the button was open, find the panel by `aria-controls`, flip
/// `aria-expanded`, then hide the panel if it was open and show it if it was not.
fn click_body() -> Steps {
  let state = attribute("aria-expanded")?;
  let was_open = crate::examples::l0::eq(state, Expr::string("true"));
  let open = crate::examples::l0::bind("open", std::option::Option::None, was_open)?;
  let controls = attribute("aria-controls")?;
  let panel = crate::examples::l0::by_id_expr("panel", controls)?;
  let flip = Expr::conditional(
    crate::examples::l0::id("open")?,
    Expr::string("false"),
    Expr::string("true"),
  );
  let state_args = std::vec![Expr::string("aria-expanded"), flip];
  let button = crate::examples::l0::id("button")?;
  let expanded = crate::examples::l0::call(button, "setAttribute", state_args)?;
  let flipped = crate::examples::l0::run(expanded);
  let hide = on_panel(
    "setAttribute",
    std::vec![Expr::string("hidden"), Expr::string("")],
  )?;
  let show = on_panel("removeAttribute", std::vec![Expr::string("hidden")])?;
  let visible = Expr::conditional(crate::examples::l0::id("open")?, hide, show);
  let last = crate::examples::l0::run(visible);
  std::result::Result::Ok(std::vec![open, panel, flipped, last])
}

/// Build the disclosure tour program through the typed layer.
///
/// # Errors
/// Returns the typed builder's scope or declaration refusal.
#[cfg(all(feature = "dom-html", feature = "dom-ui-events"))]
pub fn typed_disclosure() -> crate::examples::l0::Built {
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
