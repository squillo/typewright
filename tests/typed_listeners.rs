//! The typed layer's second end-to-end fixture: two listeners built ONLY through the typed API, pinned
//! in both projections. Together they use every narrowing form and member the first typed layer
//! could not express: a compound early-return guard (`!(x instanceof C) || <bail on x narrowed>`), an
//! `if (x instanceof C)` narrowing, `x === null || <rhs on x narrowed>`, `Reflect.get(globalThis, key)`
//! narrowed by `instanceof Function` and called through the visible untyped escape, `contains`, `focus`,
//! the document's `fullscreenElement` / `activeElement` / `exitFullscreen`, and the `ended` / `play`
//! events.
//!
//! PRD-875-EXT TW-4. GENERIC FIXTURE ONLY (SQUILLO_BOOK ch15 §478): this crate moves unchanged to a
//! neutral repository, so nothing here names a product, site or surface. The listeners have the SHAPE of
//! the shipped hero's `ended` and `play` listeners; the shipped seam pins its OWN bytes in its own test.
//!
//! Revision History
//! - 2026-10-23T00:40:00Z @AI(PRD-875-EXT TW-4): NEW.
//! - 2026-10-23T08:20:00Z @AI(PRD-875-EXT TW-5): the two listeners are also emitted as a corpus pair
//!   (`mod corpus;`), so the independent oracle verifies the bytes this file pins. No existing test or
//!   pin changed.
//! - 2026-10-23T13:35:21Z @AI(PRD-875-EXT TW-1): the package and every path in this file renamed squillo_tsgen -> typewright (name only; no behaviour change).

// The crate's other dependencies are not exercised here; the house marker keeps
// `unused_crate_dependencies` (workspace `warn`) quiet for this test target.
extern crate hexser as _;
extern crate proptest as _;
extern crate serde_json as _;
extern crate squillo_neutrality_guard as _;
extern crate thiserror as _;
extern crate trybuild as _;
// Present only when the optional parse-only `syntax` feature is on (an `--all-features` leg).
#[cfg(feature = "syntax")]
extern crate boa_ast as _;
#[cfg(feature = "syntax")]
extern crate boa_interner as _;
#[cfg(feature = "syntax")]
extern crate boa_parser as _;

mod corpus;

type Built = std::result::Result<
  typewright::domain::ts_module::module::TsModule,
  typewright::error::build_error::BuildError,
>;

/// The two listeners' TypeScript projection, byte for byte.
const LISTENERS_TS: &str = r#"(function () {
  const AREA = '[data-role="area"]';
  const LINK = '[data-role="link"]';
  const KEY = 'hook';
  const DONE = 'done';
  document.addEventListener('ended', (event: Event): void => {
    const target = event.target;
    if (!(target instanceof HTMLVideoElement) || target.closest(AREA) === null) {
      return;
    }
    if (document.fullscreenElement === target) {
      document.exitFullscreen().catch((): void => {});
    }
    if (target.contains(document.activeElement)) {
      const link = document.querySelector(LINK);
      if (link instanceof HTMLElement) {
        link.focus();
      }
    }
    target.muted = true;
    const hook = Reflect.get(globalThis, KEY);
    if (hook instanceof Function) {
      hook(DONE, event);
    }
  }, true);
  document.addEventListener('play', (event: Event): void => {
    const target = event.target;
    if (!(target instanceof HTMLVideoElement) || target.closest(AREA) === null) {
      return;
    }
    const link = document.querySelector(LINK);
    if (link === null || link.getAttribute('aria-expanded') !== 'true') {
      target.pause();
      target.muted = true;
    }
  }, true);
})();
"#;

/// The same two listeners, built only through the typed layer.
fn listeners() -> Built {
  typewright::domain::typed::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::HouseClassic,
    |b| {
      let area = b.string("[data-role=\"area\"]");
      let area = b.constant("AREA", &area)?;
      let link_selector = b.string("[data-role=\"link\"]");
      let link_selector = b.constant("LINK", &link_selector)?;
      let key = b.string("hook");
      let key = b.constant("KEY", &key)?;
      let done = b.string("done");
      let done = b.constant("DONE", &done)?;
      let document = b.document();
      let global = b.global_this();
      b.add_event_listener(
        &document,
        typewright::domain::typed::ended::Ended,
        "event",
        true,
        |h, event| {
          let raw = event.target()?;
          let target = h.constant("target", &raw)?;
          let target = h.guard_instance_of_or::<
            _,
            typewright::domain::typed::html_video_element::HtmlVideoElement,
            _,
          >(&target, |video| {
            std::result::Result::Ok(video.closest(&area)?.is_null())
          })?;
          let fullscreen = document.fullscreen_element()?.strict_eq_value(&target);
          h.if_(&fullscreen, |h| {
            let exit = document.exit_fullscreen()?;
            let swallow = h.void_arrow(|_| std::result::Result::Ok(()))?;
            h.run(&exit.catch(&swallow)?)
          })?;
          let inside = target.contains(&document.active_element()?)?;
          h.if_(&inside, |h| {
            let found = document.query_selector(&link_selector)?;
            let link = h.constant("link", &found)?;
            h.if_instance_of::<_, typewright::domain::typed::html_element::HtmlElement, _>(
              &link,
              |h, element| h.run(&element.focus()?),
            )
          })?;
          let on = h.boolean(true);
          target.set_muted(h, &on)?;
          let looked = h.reflect_get(&global, &key)?;
          let hook = h.constant("hook", &looked)?;
          h.if_unknown_function(&hook, |h, function| {
            let call = function.call_untyped(&[done.untyped(), event.untyped()]);
            h.run(&call)
          })
        },
      )?;
      b.add_event_listener(
        &document,
        typewright::domain::typed::play::Play,
        "event",
        true,
        |h, event| {
          let raw = event.target()?;
          let target = h.constant("target", &raw)?;
          let target = h.guard_instance_of_or::<
            _,
            typewright::domain::typed::html_video_element::HtmlVideoElement,
            _,
          >(&target, |video| {
            std::result::Result::Ok(video.closest(&area)?.is_null())
          })?;
          let found = document.query_selector(&link_selector)?;
          let link = h.constant("link", &found)?;
          let attribute = h.string("aria-expanded");
          let open = h.string("true");
          let closed = h.null_or(&link, |link| {
            std::result::Result::Ok(link.get_attribute(&attribute)?.strict_ne_value(&open))
          })?;
          h.if_(&closed, |h| {
            h.run(&target.pause()?)?;
            let on = h.boolean(true);
            target.set_muted(h, &on)
          })
        },
      )
    },
  )
}

#[test]
fn the_two_listeners_print_their_pinned_typescript()
-> std::result::Result<(), typewright::error::build_error::BuildError> {
  // Test: the module built only through the typed API prints the pinned TypeScript.
  // Justification: every new narrowing form and member must print exactly the text TypeScript narrows
  // on, byte for byte; the typed layer is a facade over the one printer.
  let artifact = typewright::domain::compile_native::compile_native(&listeners()?);
  std::assert_eq!(artifact.ts(), LISTENERS_TS);
  std::result::Result::Ok(())
}

#[test]
fn the_javascript_is_the_typescript_minus_its_annotations()
-> std::result::Result<(), typewright::error::build_error::BuildError> {
  // Test: erasing the listener parameter annotations and the `void` returns gives exactly the
  // JavaScript projection.
  // Justification: the erasure invariant (PRD-875 plan M1B), on a program with every new node.
  let artifact = typewright::domain::compile_native::compile_native(&listeners()?);
  let erased = artifact
    .ts()
    .replace("(event: Event): void =>", "(event) =>")
    .replace("(): void =>", "() =>");
  std::assert_eq!(artifact.js(), erased);
  std::assert!(!artifact.js().contains(": Event"));
  std::assert!(!artifact.js().contains(": void"));
  std::result::Result::Ok(())
}

#[test]
fn building_twice_prints_the_same_bytes()
-> std::result::Result<(), typewright::error::build_error::BuildError> {
  // Test: two builds are equal modules and print equal artifacts.
  // Justification: deterministic generation: no id or counter reaches the output.
  std::assert_eq!(listeners()?, listeners()?);
  std::result::Result::Ok(())
}

#[test]
fn an_untyped_call_prints_exactly_its_arguments_in_order()
-> std::result::Result<(), typewright::error::build_error::BuildError> {
  // Test: `function.call_untyped(&[a.untyped(), b.untyped()])` prints `hook(a, b)`, and an empty list
  // prints `hook()`.
  // Justification: the visible escape must not reorder, drop or add an argument.
  let module = typewright::domain::typed::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::HouseClassic,
    |b| {
      let global = b.global_this();
      let key = b.string("hook");
      let looked = b.reflect_get(&global, &key)?;
      let hook = b.constant("hook", &looked)?;
      let first = b.string("a");
      let second = b.string("b");
      b.if_unknown_function(&hook, |b, function| {
        b.run(&function.call_untyped(&[first.untyped(), second.untyped()]))?;
        b.run(&function.call_untyped(&[]))
      })
    },
  )?;
  let artifact = typewright::domain::compile_native::compile_native(&module);
  std::assert_eq!(
    artifact.js(),
    "(function () {\n  const hook = Reflect.get(globalThis, 'hook');\n  if (hook instanceof Function) {\n    hook('a', 'b');\n    hook();\n  }\n})();\n"
  );
  std::result::Result::Ok(())
}

#[test]
fn the_right_side_of_null_or_sees_the_narrowed_name_and_nothing_else_does()
-> std::result::Result<(), typewright::error::build_error::BuildError> {
  // Test: the narrowed handle made for `null_or`'s right side, smuggled out and used afterwards, is
  // refused as `OutOfScope`.
  // Justification: TypeScript narrows `x` on the right of `x === null || ...` only; after the
  // expression `x` is nullable again, so a narrowed handle that outlived it would be a lie.
  let built = typewright::domain::typed::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::HouseClassic,
    |b| {
      let document = b.document();
      let selector = b.string("p");
      let found = document.query_selector(&selector)?;
      let maybe = b.constant("maybe", &found)?;
      let mut escaped = std::option::Option::None;
      let _ = b.null_or(&maybe, |narrowed| {
        escaped = std::option::Option::Some(narrowed.clone());
        std::result::Result::Ok(narrowed.get_attribute(&selector)?.is_null())
      })?;
      match escaped {
        std::option::Option::Some(narrowed) => b.run(&narrowed.get_attribute(&selector)?),
        std::option::Option::None => std::result::Result::Ok(()),
      }
    },
  );
  std::assert_eq!(
    built,
    std::result::Result::Err(typewright::error::build_error::BuildError::OutOfScope {
      ident: std::string::String::from("maybe"),
    })
  );
  std::result::Result::Ok(())
}

#[test]
fn the_listeners_are_emitted_as_a_corpus_pair_with_the_generators_own_bytes()
-> std::result::Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: the corpus pair on disk holds exactly the artifact's two projections.
  // Justification: the independent verifiers read these files and nothing else; a pair that differed
  // from the generator's output would verify something the generator never printed.
  let artifact = typewright::domain::compile_native::compile_native(&listeners()?);
  let (typescript, javascript) = corpus::emit("listeners", &artifact)?;
  std::assert_eq!(std::fs::read_to_string(typescript)?, artifact.ts());
  std::assert_eq!(std::fs::read_to_string(javascript)?, artifact.js());
  std::result::Result::Ok(())
}
