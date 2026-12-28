//! The typed layer's second end-to-end fixture: two listeners built ONLY through the typed API, pinned
//! in both projections. Together they use every narrowing form and member the first typed layer
//! could not express: a compound early-return guard (`!(x instanceof C) || <bail on x narrowed>`), an
//! `if (x instanceof C)` narrowing, `x === null || <rhs on x narrowed>`, `Reflect.get(globalThis, key)`
//! narrowed to the declared contract `MediaHook` without a throw and its `done` export called, `contains`, `focus`,
//! the document's `fullscreenElement` / `activeElement` / `exitFullscreen`, and the `ended` / `play`
//! events.
//!
//! typewright-v1 TW-4. GENERIC FIXTURE ONLY (the design book ch15 §478): this crate moves unchanged to a
//! neutral repository, so nothing here names a product, site or surface. The listeners have the SHAPE of
//! the shipped hero's `ended` and `play` listeners; the shipped seam pins its OWN bytes in its own test.
//!
//! Revision History
//! - 2026-10-23T00:40:00Z @AI(typewright-v1 TW-4): NEW.
//! - 2026-10-23T08:20:00Z @AI(typewright-v1 TW-5): the two listeners are also emitted as a corpus pair
//!   (`mod corpus;`), so the independent oracle verifies the bytes this file pins. No existing test or
//!   pin changed.
//! - 2026-10-23T13:35:21Z @AI(typewright-v1 TW-1): the package and every path in this file renamed the predecessor generator -> typewright (name only; no behaviour change).
//! - 2026-10-23T15:44:22Z @AI(typewright-v1 P1): the fixture builder moved to `typewright::examples` (one program for the pins and the Boa vectors); the pinned bytes are unchanged.
//! - 2026-11-15T05:30:00Z @AI(typewright-v1 TW-11 S1, L14): the markers for the two new dependencies (`unicode-ident`, `unicode-normalization`).
//! - 2026-11-19T14:55:20Z @AI(typewright-v1, the typed layer's move, on the owner's rulings "Move and re-pin" and "Move now, first"): `src/domain/typed` is `src/rust`, and every `domain::typed` path is `rust` (path only; no behaviour change).
//! - 2026-11-19T15:56:14Z @AI(typewright-v1, the Rust front end, on the owner's ruling "Trace its serde impl"): the `serde-trace` feature's two crates marked, present only on an `--all-features` leg.
//! - 2026-11-20T19:26:22Z @AI(typewright-v1 TW-9, on the owner's ruling "SingleQuote / DoubleQuote"): `PrintStyle::HouseClassic` is `PrintStyle::SingleQuote` and `PrintStyle::HouseDouble` is `PrintStyle::DoubleQuote` (names only; no printed byte and no expected value changes).
//! - 2026-11-27T23:50:33Z @AI(typewright-v1 SPD-4, on the owner's ruling "Root tests into one binary"): moved from `tests/typed_listeners.rs` into the one suite (`tests/suite/main.rs`) as a module; the dependency markers are in `main.rs` once, the `mod` lines of the shared corpus modules are gone (`main.rs` declares each once) and each call names its module by path (`crate::corpus`); no test body or expected value changes otherwise.
//! - 2026-11-29T21:47:31Z @AI(typewright-v1 the typed-layer label, on the owner's ruling "Typed-layer stems (Recommended)"): the listener pair is written by `corpus_typed::emit_typed`, labelled as a typed-layer stem. No expected value changes.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-12T18:24:57Z @AI(typewright-v1 0.2.0 Phase B, on the owner's ruling "Contracts only (Recommended)"): `LISTENERS_TS` re-cut from the new printed output, as the ruling permits: the `ended` listener narrows the page's hook to the declared contract `MediaHook` inside a `try` and calls `hook.done(event)`, and `DONE` is gone; the erasure test also erases the namespace assertion; `an_untyped_call_prints_exactly_its_arguments_in_order` removed with the untyped call (its retirement is pinned by `tests/ui/typed/`).
//! - 2026-12-12T23:18:25Z @AI(typewright-v1 0.2.0 Phase B, on the owner's rulings "Contracts only (Recommended)" and "Non-throwing narrow (Recommended)"): `LISTENERS_TS` re-cut again, as the ruling permits: no `try`; the hook is bound by the non-throwing check (`null` on a mismatch), the listener returns on `null`, and `hook.done(event)` follows.
//! - 2026-12-24T17:58:30Z @AI(typewright-v1 0.2.0 Phase D door, on the owner's ruling "Opaque output (Recommended)"): a `Script` constructor returns a `Program`, so this file reads one (a test that still needs the body model reads it through the transitional `module()`).

type Built = std::result::Result<
  typewright::rust::program::Program,
  typewright::error::build_error::BuildError,
>;

/// The two listeners' TypeScript projection, byte for byte.
const LISTENERS_TS: &str = r#"(function () {
  const AREA = '[data-role="area"]';
  const LINK = '[data-role="link"]';
  const KEY = 'hook';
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
    const typewright$held0 = Reflect.get(globalThis, KEY);
    const hook = typeof typewright$held0 !== 'object' || typewright$held0 === null || typeof Reflect.get(typewright$held0, 'done') !== 'function' ? null : (typewright$held0 as { done: (a: Event) => void });
    if (hook === null) {
      return;
    }
    hook.done(event);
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

/// The same two listeners, built only through the typed layer: the SHARED example.
fn listeners() -> Built {
  typewright::examples::media_listeners::media_listeners()
}

#[test]
fn the_two_listeners_print_their_pinned_typescript()
-> std::result::Result<(), typewright::error::build_error::BuildError> {
  // Test: the module built only through the typed API prints the pinned TypeScript.
  // Justification: every new narrowing form and member must print exactly the text TypeScript narrows
  // on, byte for byte; the typed layer is a facade over the one printer.
  let artifact = typewright::domain::compile_native::compile_native(listeners()?.module());
  std::assert_eq!(artifact.ts(), LISTENERS_TS);
  std::result::Result::Ok(())
}

#[test]
fn the_javascript_is_the_typescript_minus_its_annotations()
-> std::result::Result<(), typewright::error::build_error::BuildError> {
  // Test: erasing the listener parameter annotations, the `void` returns and the hook namespace's assertion gives
  // exactly the JavaScript projection.
  // Justification: the erasure invariant (typewright-v1 plan M1B), on a program with every new node.
  let artifact = typewright::domain::compile_native::compile_native(listeners()?.module());
  let erased = artifact
    .ts()
    .replace("(event: Event): void =>", "(event) =>")
    .replace("(): void =>", "() =>")
    .replace(" as { done: (a: Event) => void }", "");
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
fn the_right_side_of_null_or_sees_the_narrowed_name_and_nothing_else_does()
-> std::result::Result<(), typewright::error::build_error::BuildError> {
  // Test: the narrowed handle made for `null_or`'s right side, smuggled out and used afterwards, is
  // refused as `OutOfScope`.
  // Justification: TypeScript narrows `x` on the right of `x === null || ...` only; after the
  // expression `x` is nullable again, so a narrowed handle that outlived it would be a lie.
  let built = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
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
  let module = listeners()?;
  let artifact = typewright::domain::compile_native::compile_native(module.module());
  let (typescript, javascript) = crate::corpus_typed::emit_typed("listeners", module.module())?;
  std::assert_eq!(std::fs::read_to_string(typescript)?, artifact.ts());
  std::assert_eq!(std::fs::read_to_string(javascript)?, artifact.js());
  std::result::Result::Ok(())
}
