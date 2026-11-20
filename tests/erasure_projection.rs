//! The erasure projection end to end: two generic whole scripts, built as typed models through the
//! PUBLIC API and compiled natively, pinned in both projections.
//!
//! PRD-875 M1B's planned home for the projection pins (plan M1B "Files": `tests/erasure_projection.rs`).
//! Two generic fixtures: a `panel` script (a typed `let`, a name assignment, `&&`) and a `media`
//! script (two capture-phase listeners, nested `if`/`else`, member assignments, a method chain,
//! `||`). For each, this target pins the TypeScript and the JavaScript byte for byte, proves the
//! JavaScript is the TypeScript of the same program with its type slots empty (plan M1B's invariant:
//! JavaScript = TypeScript minus every annotation and type node), proves determinism, and proves no
//! type text and no HTML script-data hazard reaches the JavaScript. Every builder returns `Result`
//! and uses `?`: an invalid name is a refusal at build time.
//!
//! GENERIC FIXTURES ONLY (plan M1A "no product nouns"; SQUILLO_BOOK ch15 §478): this crate moves
//! unchanged to the neutral repository at plan T2 (F2), so nothing here names a product, site or
//! surface. A seam that ships a script built with this generator pins its OWN bytes in its own test,
//! next to the selectors it owns.
//!
//! STILL TO COME, each with its owner: `.ts.golden`/`.js.golden` pairs under `tests/golden/projection/`
//! once W0-C's golden comparator exists; a `#[cfg(feature = "syntax")]` test that parses both
//! fixtures' `js()` under the Script and the Module goals (Annex B on) once W0-C fills
//! `domain::syntax` (today the pins prove the bytes are stable, not that they parse); and M1A's
//! completeness walker once M1A's remaining nodes land.
//!
//! Revision History
//! - 2026-10-15T19:50:00Z @AI(PRD-875 M1A + M1B partial, the subset the first generated seam needs):
//!   NEW as `tests/compile_native_consumer.rs`: the first seam's script, its two pinned projections,
//!   erasure, determinism and hazard checks.
//! - 2026-10-15T20:30:00Z @AI(PRD-875 M1A + M1B partial, review fix): MOVED here (M1B's planned home)
//!   and made generic: the seam's selectors and nouns are replaced by `OPEN`, `CLOSE`, `MEDIA`,
//!   `MEDIA_WRAP` and `media`; the seam's own byte pin belongs to the seam's test. The type assertion
//!   is gone from the model, so the lookup narrows with `!(media instanceof HTMLVideoElement)` (a
//!   run-time check TypeScript also narrows on). The `panel` fixture and its pins MOVED here from
//!   `src/domain/compile_native.rs`, narrowed the same way. `instanceof` reads its class through
//!   `Expr::dom_class`.
//! - 2026-10-22T14:50:00Z @AI(PRD-875-EXT TW-3): the `trybuild` marker for the new dev-dependency.
//! - 2026-10-23T13:35:21Z @AI(PRD-875-EXT TW-1): the package and every path in this file renamed squillo_tsgen -> typewright (name only; no behaviour change).
//! - 2026-10-23T14:19:01Z @AI(PRD-875-EXT production readiness): a `type Fixture` alias for the fixture tuple (clippy::type_complexity); no test or pin changed.
//! - 2026-11-15T05:30:00Z @AI(PRD-875-EXT TW-11 S1, L14): the markers for the two new dependencies (`unicode-ident`, `unicode-normalization`).
//! - 2026-11-19T15:56:14Z @AI(PRD-875-EXT, the Rust front end, on Scott's ruling "Trace its serde impl"): the `serde-trace` feature's two crates marked, present only on an `--all-features` leg.
//! - 2026-11-20T19:26:22Z @AI(PRD-875-EXT TW-9, on Scott's ruling "SingleQuote / DoubleQuote"): `PrintStyle::HouseClassic` is `PrintStyle::SingleQuote` and `PrintStyle::HouseDouble` is `PrintStyle::DoubleQuote` (names only; no printed byte and no expected value changes).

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

/// A model value, or the identifier refusal that stopped it being built.
type Built<T> = std::result::Result<T, typewright::error::ident_error::IdentError>;

/// The `panel` fixture's TypeScript projection, byte for byte.
const PANEL_TS: &str = r#"(function () {
  const SELECTOR = '[data-role="panel"]';
  let opened: HTMLElement | null = null;
  document.addEventListener('click', (event: MouseEvent): void => {
    const target = event.target;
    if (!(target instanceof Element)) {
      return;
    }
    const panel = target.closest(SELECTOR);
    if (panel instanceof HTMLElement && panel.hidden === false) {
      opened = panel;
    } else {
      opened = null;
    }
  }, true);
})();
"#;

/// The `panel` fixture's JavaScript projection, byte for byte.
const PANEL_JS: &str = r#"(function () {
  const SELECTOR = '[data-role="panel"]';
  let opened = null;
  document.addEventListener('click', (event) => {
    const target = event.target;
    if (!(target instanceof Element)) {
      return;
    }
    const panel = target.closest(SELECTOR);
    if (panel instanceof HTMLElement && panel.hidden === false) {
      opened = panel;
    } else {
      opened = null;
    }
  }, true);
})();
"#;

/// The `media` fixture's TypeScript projection, byte for byte.
const MEDIA_TS: &str = r#"(function () {
  const OPEN = '[data-n="OPEN"]';
  const CLOSE = '[data-n="CLOSE"]';
  const MEDIA = '[data-n="MEDIA"] video';
  const MEDIA_WRAP = '[data-n="MEDIA"]';
  document.addEventListener('click', (event: MouseEvent): void => {
    const target = event.target;
    if (!(target instanceof Element)) {
      return;
    }
    const media = document.querySelector(MEDIA);
    if (!(media instanceof HTMLVideoElement)) {
      return;
    }
    if (target.closest(OPEN) !== null) {
      if (document.querySelector(CLOSE) === null) {
        media.currentTime = 0;
        media.muted = false;
        media.play().catch((): void => {});
      } else {
        media.pause();
      }
      return;
    }
    if (target.closest(CLOSE) !== null) {
      media.pause();
    }
  }, true);
  document.addEventListener('ended', (event: Event): void => {
    const target = event.target;
    if (!(target instanceof Element) || target.closest(MEDIA_WRAP) === null) {
      return;
    }
    const close = document.querySelector(CLOSE);
    if (close instanceof HTMLElement) {
      close.click();
    }
  }, true);
})();
"#;

/// The `media` fixture's JavaScript projection, byte for byte.
const MEDIA_JS: &str = r#"(function () {
  const OPEN = '[data-n="OPEN"]';
  const CLOSE = '[data-n="CLOSE"]';
  const MEDIA = '[data-n="MEDIA"] video';
  const MEDIA_WRAP = '[data-n="MEDIA"]';
  document.addEventListener('click', (event) => {
    const target = event.target;
    if (!(target instanceof Element)) {
      return;
    }
    const media = document.querySelector(MEDIA);
    if (!(media instanceof HTMLVideoElement)) {
      return;
    }
    if (target.closest(OPEN) !== null) {
      if (document.querySelector(CLOSE) === null) {
        media.currentTime = 0;
        media.muted = false;
        media.play().catch(() => {});
      } else {
        media.pause();
      }
      return;
    }
    if (target.closest(CLOSE) !== null) {
      media.pause();
    }
  }, true);
  document.addEventListener('ended', (event) => {
    const target = event.target;
    if (!(target instanceof Element) || target.closest(MEDIA_WRAP) === null) {
      return;
    }
    const close = document.querySelector(CLOSE);
    if (close instanceof HTMLElement) {
      close.click();
    }
  }, true);
})();
"#;

/// A checked name.
fn ident(text: &str) -> Built<typewright::domain::js_literal::js_ident::JsIdent> {
  typewright::domain::js_literal::js_ident::JsIdent::new(text)
}

/// A read of the name `text`.
fn name(text: &str) -> Built<typewright::domain::ts_module::expr::Expr> {
  std::result::Result::Ok(typewright::domain::ts_module::expr::Expr::ident(ident(
    text,
  )?))
}

/// A read of `object.property` (no call).
fn member_read(object: &str, property: &str) -> Built<typewright::domain::ts_module::expr::Expr> {
  std::result::Result::Ok(typewright::domain::ts_module::expr::Expr::member(
    name(object)?,
    typewright::domain::ts_module::member_name::MemberName::new(property)?,
  ))
}

/// `receiver.method(args…)`.
fn call(
  receiver: typewright::domain::ts_module::expr::Expr,
  method: &str,
  args: std::vec::Vec<typewright::domain::ts_module::expr::Expr>,
) -> Built<typewright::domain::ts_module::expr::Expr> {
  std::result::Result::Ok(typewright::domain::ts_module::expr::Expr::method_call(
    receiver,
    typewright::domain::ts_module::member_name::MemberName::new(method)?,
    args,
  ))
}

/// `document.querySelector(selector)`, the selector read from the constant named `selector`.
fn query(selector: &str) -> Built<typewright::domain::ts_module::expr::Expr> {
  call(
    name("document")?,
    "querySelector",
    std::vec![name(selector)?],
  )
}

/// `target.closest(selector) op null`.
fn closest(
  op: typewright::domain::ts_module::binary_op::BinaryOp,
  selector: &str,
) -> Built<typewright::domain::ts_module::expr::Expr> {
  std::result::Result::Ok(typewright::domain::ts_module::expr::Expr::binary(
    op,
    call(name("target")?, "closest", std::vec![name(selector)?])?,
    typewright::domain::ts_module::expr::Expr::null(),
  ))
}

/// `object instanceof Interface`, the class read through the one DOM spelling table.
fn instance_of(
  object: &str,
  interface: typewright::domain::ts_module::dom_interface::DomInterface,
) -> Built<typewright::domain::ts_module::expr::Expr> {
  std::result::Result::Ok(typewright::domain::ts_module::expr::Expr::binary(
    typewright::domain::ts_module::binary_op::BinaryOp::InstanceOf,
    name(object)?,
    typewright::domain::ts_module::expr::Expr::dom_class(interface),
  ))
}

/// `!(object instanceof Interface)`.
fn not_instance_of(
  object: &str,
  interface: typewright::domain::ts_module::dom_interface::DomInterface,
) -> Built<typewright::domain::ts_module::expr::Expr> {
  std::result::Result::Ok(typewright::domain::ts_module::expr::Expr::logical_not(
    instance_of(object, interface)?,
  ))
}

/// The DOM type `interface`.
fn dom(
  interface: typewright::domain::ts_module::dom_interface::DomInterface,
) -> typewright::domain::ts_module::types::TsType {
  typewright::domain::ts_module::types::TsType::Dom(interface)
}

/// `const text = init;` (never annotated: TypeScript infers every constant here).
fn constant(
  text: &str,
  init: typewright::domain::ts_module::expr::Expr,
) -> Built<typewright::domain::ts_module::stmt::Stmt> {
  std::result::Result::Ok(typewright::domain::ts_module::stmt::Stmt::Const {
    binding: typewright::domain::ts_module::binding::Binding::untyped(ident(text)?),
    init,
  })
}

/// `receiver.method();` as a statement.
fn invoke(receiver: &str, method: &str) -> Built<typewright::domain::ts_module::stmt::Stmt> {
  std::result::Result::Ok(typewright::domain::ts_module::stmt::Stmt::Expression(call(
    name(receiver)?,
    method,
    std::vec![],
  )?))
}

/// `object.property = value;`.
fn set(
  object: &str,
  property: &str,
  value: typewright::domain::ts_module::expr::Expr,
) -> Built<typewright::domain::ts_module::stmt::Stmt> {
  let place = typewright::domain::ts_module::reference::Reference::member(
    name(object)?,
    typewright::domain::ts_module::member_name::MemberName::new(property)?,
  );
  std::result::Result::Ok(typewright::domain::ts_module::stmt::Stmt::Expression(
    typewright::domain::ts_module::expr::Expr::assign(place, value),
  ))
}

/// `target = value;` for a name in scope.
fn assign_name(
  target: &str,
  value: typewright::domain::ts_module::expr::Expr,
) -> Built<typewright::domain::ts_module::stmt::Stmt> {
  std::result::Result::Ok(typewright::domain::ts_module::stmt::Stmt::Expression(
    typewright::domain::ts_module::expr::Expr::assign(
      typewright::domain::ts_module::reference::Reference::name(ident(target)?),
      value,
    ),
  ))
}

/// `if (test) { body }` with no `else`.
fn when(
  test: typewright::domain::ts_module::expr::Expr,
  body: std::vec::Vec<typewright::domain::ts_module::stmt::Stmt>,
) -> typewright::domain::ts_module::stmt::Stmt {
  typewright::domain::ts_module::stmt::Stmt::If {
    test,
    consequent: body,
    alternate: std::option::Option::None,
  }
}

/// `return;`.
fn bail() -> typewright::domain::ts_module::stmt::Stmt {
  typewright::domain::ts_module::stmt::Stmt::Return(std::option::Option::None)
}

/// `Some(void)` when `typed` holds: an arrow's erasable return slot.
fn returns_void(typed: bool) -> std::option::Option<typewright::domain::ts_module::types::TsType> {
  if typed {
    std::option::Option::Some(typewright::domain::ts_module::types::TsType::Void)
  } else {
    std::option::Option::None
  }
}

/// `(event: ty): void => { body }`, every type slot filled only when `typed` holds.
fn handler(
  ty: typewright::domain::ts_module::types::TsType,
  body: std::vec::Vec<typewright::domain::ts_module::stmt::Stmt>,
  typed: bool,
) -> Built<typewright::domain::ts_module::expr::Expr> {
  let event = ident("event")?;
  let param = if typed {
    typewright::domain::ts_module::binding::Binding::typed(event, ty)
  } else {
    typewright::domain::ts_module::binding::Binding::untyped(event)
  };
  std::result::Result::Ok(typewright::domain::ts_module::expr::Expr::arrow(
    std::vec![param],
    returns_void(typed),
    body,
  ))
}

/// `document.addEventListener('event_name', listener, true);` (capture phase).
fn listen(
  event_name: &str,
  listener: typewright::domain::ts_module::expr::Expr,
) -> Built<typewright::domain::ts_module::stmt::Stmt> {
  let args = std::vec![
    typewright::domain::ts_module::expr::Expr::string(event_name),
    listener,
    typewright::domain::ts_module::expr::Expr::boolean(true),
  ];
  std::result::Result::Ok(typewright::domain::ts_module::stmt::Stmt::Expression(call(
    name("document")?,
    "addEventListener",
    args,
  )?))
}

/// The `panel` click handler's body: narrow the target, find the panel, record it.
fn panel_body() -> Built<std::vec::Vec<typewright::domain::ts_module::stmt::Stmt>> {
  let element = typewright::domain::ts_module::dom_interface::DomInterface::Element;
  let html = typewright::domain::ts_module::dom_interface::DomInterface::HtmlElement;
  let shown = typewright::domain::ts_module::expr::Expr::binary(
    typewright::domain::ts_module::binary_op::BinaryOp::And,
    instance_of("panel", html)?,
    typewright::domain::ts_module::expr::Expr::binary(
      typewright::domain::ts_module::binary_op::BinaryOp::StrictEquals,
      member_read("panel", "hidden")?,
      typewright::domain::ts_module::expr::Expr::boolean(false),
    ),
  );
  let lookup = call(name("target")?, "closest", std::vec![name("SELECTOR")?])?;
  std::result::Result::Ok(std::vec![
    constant("target", member_read("event", "target")?)?,
    when(not_instance_of("target", element)?, std::vec![bail()]),
    constant("panel", lookup)?,
    typewright::domain::ts_module::stmt::Stmt::If {
      test: shown,
      consequent: std::vec![assign_name("opened", name("panel")?)?],
      alternate: std::option::Option::Some(std::vec![assign_name(
        "opened",
        typewright::domain::ts_module::expr::Expr::null()
      )?]),
    },
  ])
}

/// The `panel` fixture, every erasable slot filled when `typed` holds and empty otherwise.
fn panel(typed: bool) -> Built<typewright::domain::ts_module::module::TsModule> {
  let html = dom(typewright::domain::ts_module::dom_interface::DomInterface::HtmlElement);
  let opened = if typed {
    typewright::domain::ts_module::binding::Binding::typed(ident("opened")?, html.or_null())
  } else {
    typewright::domain::ts_module::binding::Binding::untyped(ident("opened")?)
  };
  let mouse = dom(typewright::domain::ts_module::dom_interface::DomInterface::MouseEvent);
  let click = handler(mouse, panel_body()?, typed)?;
  std::result::Result::Ok(typewright::domain::ts_module::module::TsModule::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    std::vec![
      constant(
        "SELECTOR",
        typewright::domain::ts_module::expr::Expr::string("[data-role=\"panel\"]"),
      )?,
      typewright::domain::ts_module::stmt::Stmt::Let {
        binding: opened,
        init: std::option::Option::Some(typewright::domain::ts_module::expr::Expr::null()),
      },
      listen("click", click)?,
    ],
  ))
}

/// The open control's branch: start the media from the top when the player is closed, otherwise
/// pause it; either way stop.
fn open_branch(typed: bool) -> Built<typewright::domain::ts_module::stmt::Stmt> {
  let closed = typewright::domain::ts_module::expr::Expr::binary(
    typewright::domain::ts_module::binary_op::BinaryOp::StrictEquals,
    query("CLOSE")?,
    typewright::domain::ts_module::expr::Expr::null(),
  );
  let swallow =
    typewright::domain::ts_module::expr::Expr::arrow(std::vec![], returns_void(typed), std::vec![]);
  let play = call(name("media")?, "play", std::vec![])?;
  let start = std::vec![
    set(
      "media",
      "currentTime",
      typewright::domain::ts_module::expr::Expr::number(0.0)
    )?,
    set(
      "media",
      "muted",
      typewright::domain::ts_module::expr::Expr::boolean(false)
    )?,
    typewright::domain::ts_module::stmt::Stmt::Expression(
      call(play, "catch", std::vec![swallow],)?
    ),
  ];
  let toggle = typewright::domain::ts_module::stmt::Stmt::If {
    test: closed,
    consequent: start,
    alternate: std::option::Option::Some(std::vec![invoke("media", "pause")?]),
  };
  std::result::Result::Ok(when(
    closest(
      typewright::domain::ts_module::binary_op::BinaryOp::StrictNotEquals,
      "OPEN",
    )?,
    std::vec![toggle, bail()],
  ))
}

/// The `media` fixture's `click` listener body.
fn click_body(typed: bool) -> Built<std::vec::Vec<typewright::domain::ts_module::stmt::Stmt>> {
  let element = typewright::domain::ts_module::dom_interface::DomInterface::Element;
  let video = typewright::domain::ts_module::dom_interface::DomInterface::HtmlVideoElement;
  std::result::Result::Ok(std::vec![
    constant("target", member_read("event", "target")?)?,
    when(not_instance_of("target", element)?, std::vec![bail()]),
    constant("media", query("MEDIA")?)?,
    when(not_instance_of("media", video)?, std::vec![bail()]),
    open_branch(typed)?,
    when(
      closest(
        typewright::domain::ts_module::binary_op::BinaryOp::StrictNotEquals,
        "CLOSE"
      )?,
      std::vec![invoke("media", "pause")?],
    ),
  ])
}

/// The `media` fixture's `ended` listener body.
fn ended_body() -> Built<std::vec::Vec<typewright::domain::ts_module::stmt::Stmt>> {
  let outside = typewright::domain::ts_module::expr::Expr::binary(
    typewright::domain::ts_module::binary_op::BinaryOp::Or,
    not_instance_of(
      "target",
      typewright::domain::ts_module::dom_interface::DomInterface::Element,
    )?,
    closest(
      typewright::domain::ts_module::binary_op::BinaryOp::StrictEquals,
      "MEDIA_WRAP",
    )?,
  );
  std::result::Result::Ok(std::vec![
    constant("target", member_read("event", "target")?)?,
    when(outside, std::vec![bail()]),
    constant("close", query("CLOSE")?)?,
    when(
      instance_of(
        "close",
        typewright::domain::ts_module::dom_interface::DomInterface::HtmlElement,
      )?,
      std::vec![invoke("close", "click")?],
    ),
  ])
}

/// The `media` fixture, every erasable slot filled when `typed` holds and empty otherwise.
fn media(typed: bool) -> Built<typewright::domain::ts_module::module::TsModule> {
  let selector = typewright::domain::ts_module::expr::Expr::string;
  let mouse = dom(typewright::domain::ts_module::dom_interface::DomInterface::MouseEvent);
  let event = dom(typewright::domain::ts_module::dom_interface::DomInterface::Event);
  let click = handler(mouse, click_body(typed)?, typed)?;
  let ended = handler(event, ended_body()?, typed)?;
  std::result::Result::Ok(typewright::domain::ts_module::module::TsModule::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    std::vec![
      constant("OPEN", selector("[data-n=\"OPEN\"]"))?,
      constant("CLOSE", selector("[data-n=\"CLOSE\"]"))?,
      constant("MEDIA", selector("[data-n=\"MEDIA\"] video"))?,
      constant("MEDIA_WRAP", selector("[data-n=\"MEDIA\"]"))?,
      listen("click", click)?,
      listen("ended", ended)?,
    ],
  ))
}

/// One fixture: `(label, fixture builder, pinned TypeScript, pinned JavaScript, TS-only texts)`.
type Fixture = (
  &'static str,
  fn(bool) -> Built<typewright::domain::ts_module::module::TsModule>,
  &'static str,
  &'static str,
  &'static [&'static str],
);

/// Both fixtures.
fn fixtures() -> [Fixture; 2] {
  [
    (
      "panel",
      panel,
      PANEL_TS,
      PANEL_JS,
      &[": ", " | ", "void", "MouseEvent"],
    ),
    (
      "media",
      media,
      MEDIA_TS,
      MEDIA_JS,
      &[": ", "void", "MouseEvent"],
    ),
  ]
}

#[test]
fn each_fixture_prints_its_pinned_typescript_and_javascript() -> Built<()> {
  // Test: each typed fixture compiles to exactly its pinned TypeScript and JavaScript, as a classic
  // script.
  // Justification: the printer is a byte-pinned projection contract (SQUILLO_BOOK ch15 §151), so any
  // drift must fail here first.
  for (label, build, ts, js, _) in fixtures() {
    let artifact = typewright::domain::compile_native::compile_native(&build(true)?);
    std::assert_eq!(artifact.ts(), ts, "{label} TypeScript");
    std::assert_eq!(artifact.js(), js, "{label} JavaScript");
    std::assert_eq!(
      artifact.kind(),
      typewright::domain::artifact::script_kind::ScriptKind::Classic
    );
  }
  std::result::Result::Ok(())
}

#[test]
fn javascript_is_the_typescript_of_the_program_without_its_type_slots() -> Built<()> {
  // Test: each typed fixture's JavaScript equals the untyped fixture's TypeScript and JavaScript,
  // and differs from the typed fixture's TypeScript.
  // Justification: plan M1B's erasure invariant: JavaScript = TypeScript with every annotation and
  // type node removed, and nothing else changed.
  for (label, build, _, _, _) in fixtures() {
    let typed = typewright::domain::compile_native::compile_native(&build(true)?);
    let untyped = typewright::domain::compile_native::compile_native(&build(false)?);
    std::assert_eq!(typed.js(), untyped.ts(), "{label}");
    std::assert_eq!(untyped.ts(), untyped.js(), "{label}");
    std::assert_ne!(typed.ts(), typed.js(), "{label}");
  }
  std::result::Result::Ok(())
}

#[test]
fn each_fixture_compiles_deterministically() -> Built<()> {
  // Test: two independently built models compile to equal artifacts, and one model compiled twice
  // does too.
  // Justification: plan D11 and N_BOOK Code Generation :535-537: same input, same bytes, every run.
  for (label, build, _, _, _) in fixtures() {
    let module = build(true)?;
    let first = typewright::domain::compile_native::compile_native(&module);
    std::assert_eq!(
      first,
      typewright::domain::compile_native::compile_native(&module),
      "{label}"
    );
    std::assert_eq!(
      first,
      typewright::domain::compile_native::compile_native(&build(true)?),
      "{label}"
    );
  }
  std::result::Result::Ok(())
}

#[test]
fn no_type_text_and_no_script_data_hazard_reaches_the_javascript() -> Built<()> {
  // Test: each fixture's TypeScript-only spellings (`: `, a lone `|`, `void`, `MouseEvent`) appear
  // in its TypeScript and never in its JavaScript; neither projection carries `</script`, `<!--`,
  // `<script` (any case), U+2028 or U+2029.
  // Justification: the JavaScript is parsed by a browser as JavaScript and inlined in a `<script>`
  // element; a leaked type token is a SyntaxError and a hazard ends the element early.
  for (label, build, _, _, type_texts) in fixtures() {
    let artifact = typewright::domain::compile_native::compile_native(&build(true)?);
    for type_text in type_texts {
      std::assert!(
        artifact.ts().contains(type_text),
        "{label}: {type_text:?} in TypeScript"
      );
      std::assert!(
        !artifact.js().contains(type_text),
        "{label}: {type_text:?} in JavaScript"
      );
    }
    for text in [artifact.ts(), artifact.js()] {
      let lower = text.to_ascii_lowercase();
      for hazard in ["</script", "<!--", "<script"] {
        std::assert!(!lower.contains(hazard), "{label}: {hazard:?}");
      }
      std::assert!(
        !text.contains('\u{2028}') && !text.contains('\u{2029}'),
        "{label}"
      );
    }
  }
  std::result::Result::Ok(())
}
