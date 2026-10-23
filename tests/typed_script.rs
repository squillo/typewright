//! The typed layer end to end: a generic click handler built from typed values, pinned in both
//! projections, and every build-time refusal the scope check owes.
//!
//! PRD-875-EXT TW-3 (the spike). The handler is the shape a real seam has (narrow an event target
//! with `instanceof`, narrow a nullable lookup, branch on an attribute, assign to a property, handle
//! a rejected promise) written ONLY through the typed API: no `Expr` or `Stmt` is named. Its
//! TypeScript is pinned byte for byte; its JavaScript is the TypeScript with the two erasable
//! annotations removed. GENERIC FIXTURE ONLY (SQUILLO_BOOK ch15 §478): this crate moves unchanged
//! to a neutral repository, so nothing here names a product, site or surface. A seam that ships a
//! script built with this layer pins its OWN bytes in its own test.
//!
//! The refusals: a name declared twice (same scope, or shadowing an outer one), a handle used after
//! its scope closed (a constant, a narrowing, and a same-named handle from a sibling closure), all
//! `BuildError`s. The type errors are in `typed_compile_fail.rs`.
//!
//! Revision History
//! - 2026-10-22T14:50:00Z @AI(PRD-875-EXT TW-3): NEW.
//! - 2026-10-22T19:50:00Z @AI(PRD-875-EXT TW-3): INERT until the typed layer's first green compile:
//!   the crate-level `cfg(any())` below compiles this target to an empty crate, so a workspace
//!   `cargo test` cannot fail on a typed layer that was never compiled. Deleting that one line, in
//!   the same edit that declares `pub mod typed;`, re-enables it.
//! - 2026-10-23T00:05:00Z @AI(PRD-875-EXT TW-3): RE-ENABLED with `pub mod typed;` (the entry above is
//!   superseded); RED returns this file to its `cfg(any())` form.
//! - 2026-10-23T08:20:00Z @AI(PRD-875-EXT TW-5): the click handler is also emitted as a corpus pair
//!   (`mod corpus;`), so the independent oracle verifies the bytes this file pins. No existing test or
//!   pin changed.
//! - 2026-10-23T13:35:21Z @AI(PRD-875-EXT TW-1): the package and every path in this file renamed squillo_tsgen -> typewright (name only; no behaviour change).
//! - 2026-10-23T13:57:31Z @AI(PRD-875-EXT TW-5): the click handler is also built as a MODULE and emitted as a `module` corpus pair, so the oracle parses the generated code under strict mode too.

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

/// The generic click handler's TypeScript projection, byte for byte.
const CLICK_TS: &str = r#"(function () {
  const TRIGGER = '[data-role="trigger"]';
  const MEDIA = '[data-role="media"] video';
  document.addEventListener('click', (event: MouseEvent): void => {
    const target = event.target;
    if (!(target instanceof Element)) {
      return;
    }
    const watch = target.closest(TRIGGER);
    if (watch === null) {
      return;
    }
    const film = document.querySelector(MEDIA);
    if (!(film instanceof HTMLVideoElement)) {
      return;
    }
    if (watch.getAttribute('aria-expanded') === 'true') {
      if (document.pictureInPictureElement === film) {
        document.exitPictureInPicture().catch((): void => {});
      }
      film.pause();
      film.muted = true;
      return;
    }
    film.muted = false;
    if (event.button !== 0 || event.metaKey || event.ctrlKey || event.shiftKey || event.altKey) {
      return;
    }
    film.currentTime = 0;
    film.play().catch((): void => {});
  }, true);
})();
"#;

/// The same handler, typed only through the typed layer, as a classic script.
fn click_script() -> Built {
  click_script_of(typewright::domain::artifact::script_kind::ScriptKind::Classic)
}

/// The same handler, typed only through the typed layer, as a script of the given kind.
fn click_script_of(kind: typewright::domain::artifact::script_kind::ScriptKind) -> Built {
  typewright::domain::typed::script::Script::iife(
    kind,
    typewright::domain::ts_module::print_style::PrintStyle::HouseClassic,
    |b| {
      let trigger_selector = b.string("[data-role=\"trigger\"]");
      let trigger = b.constant("TRIGGER", &trigger_selector)?;
      let media_selector = b.string("[data-role=\"media\"] video");
      let media = b.constant("MEDIA", &media_selector)?;
      let document = b.document();
      b.add_event_listener(
        &document,
        typewright::domain::typed::click::Click,
        "event",
        true,
        |h, event| {
          let raw_target = event.target()?;
          let target = h.constant("target", &raw_target)?;
          let target = h.guard_instance_of::<_, typewright::domain::typed::element::Element>(&target)?;
          let found = target.closest(&trigger)?;
          let watch = h.constant("watch", &found)?;
          let watch = h.guard_not_null(&watch)?;
          let looked_up = document.query_selector(&media)?;
          let film = h.constant("film", &looked_up)?;
          let film = h.guard_instance_of::<_, typewright::domain::typed::html_video_element::HtmlVideoElement>(&film)?;
          let aria = h.string("aria-expanded");
          let yes = h.string("true");
          let open = watch.get_attribute(&aria)?.strict_eq_value(&yes);
          h.if_(&open, |h| {
            let floating = document.picture_in_picture_element()?.strict_eq_value(&film);
            h.if_(&floating, |h| {
              let exit = document.exit_picture_in_picture()?;
              let swallow = h.void_arrow(|_| std::result::Result::Ok(()))?;
              h.run(&exit.catch(&swallow)?)
            })?;
            h.run(&film.pause()?)?;
            let on = h.boolean(true);
            film.set_muted(h, &on)?;
            h.bail()
          })?;
          let off = h.boolean(false);
          film.set_muted(h, &off)?;
          let zero = h.number(0.0);
          let aside = event
            .button()?
            .strict_ne(&zero)
            .or(&event.meta_key()?)
            .or(&event.ctrl_key()?)
            .or(&event.shift_key()?)
            .or(&event.alt_key()?);
          h.if_(&aside, |h| h.bail())?;
          film.set_current_time(h, &zero)?;
          let started = film.play()?;
          let swallow = h.void_arrow(|_| std::result::Result::Ok(()))?;
          h.run(&started.catch(&swallow)?)
        },
      )
    },
  )
}

/// A script that runs `build` over the root block, for the refusal tests.
fn script_of<F>(build: F) -> Built
where
  F: for<'s> FnOnce(
    &mut typewright::domain::typed::block::Block<'s, '_, typewright::domain::typed::ts_void::TsVoid>,
  ) -> std::result::Result<(), typewright::error::build_error::BuildError>,
{
  typewright::domain::typed::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::HouseClassic,
    build,
  )
}

#[test]
fn the_typed_click_handler_prints_its_pinned_typescript()
-> std::result::Result<(), typewright::error::build_error::BuildError> {
  // Test: the module built only through the typed API prints the pinned TypeScript.
  // Justification: the typed layer is a facade over the one printer, so the bytes must be the ones a
  // hand-built model of the same program prints.
  let artifact = typewright::domain::compile_native::compile_native(&click_script()?);
  std::assert_eq!(artifact.ts(), CLICK_TS);
  std::result::Result::Ok(())
}

#[test]
fn the_javascript_is_the_typescript_minus_its_two_annotation_kinds()
-> std::result::Result<(), typewright::error::build_error::BuildError> {
  // Test: erasing the listener parameter's annotation and the `void` returns of the TypeScript gives
  // exactly the JavaScript projection.
  // Justification: the erasure invariant (PRD-875 plan M1B), on a program built through the typed
  // layer.
  let artifact = typewright::domain::compile_native::compile_native(&click_script()?);
  let erased = artifact
    .ts()
    .replace("(event: MouseEvent): void =>", "(event) =>")
    .replace("(): void =>", "() =>");
  std::assert_eq!(artifact.js(), erased);
  std::assert!(!artifact.js().contains("MouseEvent"));
  std::assert!(!artifact.js().contains(": void"));
  std::result::Result::Ok(())
}

#[test]
fn building_twice_prints_the_same_bytes()
-> std::result::Result<(), typewright::error::build_error::BuildError> {
  // Test: two builds of the same script are equal modules and print equal artifacts.
  // Justification: deterministic generation (N_BOOK Code Generation :535-537): no id, counter or
  // address reaches the output.
  let first = click_script()?;
  let second = click_script()?;
  std::assert_eq!(first, second);
  std::assert_eq!(
    typewright::domain::compile_native::compile_native(&first),
    typewright::domain::compile_native::compile_native(&second)
  );
  std::result::Result::Ok(())
}

#[test]
fn a_name_cannot_be_declared_twice_in_one_scope() {
  // Test: the second `const x` is refused as `Redeclared`.
  // Justification: renaming silently would change the printed bytes, so the layer refuses instead.
  let built = script_of(|b| {
    let one = b.number(1.0);
    b.constant("x", &one)?;
    b.constant("x", &one)?;
    std::result::Result::Ok(())
  });
  std::assert_eq!(
    built,
    std::result::Result::Err(typewright::error::build_error::BuildError::Redeclared {
      ident: std::string::String::from("x"),
    })
  );
}

#[test]
fn an_inner_scope_cannot_shadow_an_outer_name() {
  // Test: `x` declared in an `if` body while an outer `x` is visible is refused as `Redeclared`.
  // Justification: a shadow prints the same text for two different bindings.
  let built = script_of(|b| {
    let one = b.number(1.0);
    b.constant("x", &one)?;
    let yes = b.boolean(true);
    b.if_(&yes, |h| {
      let two = h.number(2.0);
      h.constant("x", &two)?;
      std::result::Result::Ok(())
    })
  });
  std::assert_eq!(
    built,
    std::result::Result::Err(typewright::error::build_error::BuildError::Redeclared {
      ident: std::string::String::from("x"),
    })
  );
}

#[test]
fn a_name_declared_in_a_closed_scope_can_be_declared_again()
-> std::result::Result<(), typewright::error::build_error::BuildError> {
  // Test: two sibling `if` bodies may each declare `x`.
  // Justification: the no-shadowing rule is about VISIBLE names; refusing siblings would make the
  // layer unusable for the shape every seam has (each listener declares its own `target`).
  let built = script_of(|b| {
    let yes = b.boolean(true);
    for _ in 0..2 {
      b.if_(&yes, |h| {
        let one = h.number(1.0);
        h.constant("x", &one)?;
        std::result::Result::Ok(())
      })?;
    }
    std::result::Result::Ok(())
  })?;
  let artifact = typewright::domain::compile_native::compile_native(&built);
  std::assert_eq!(
    artifact.js(),
    "(function () {\n  if (true) {\n    const x = 1;\n  }\n  if (true) {\n    const x = 1;\n  }\n})();\n"
  );
  std::result::Result::Ok(())
}

#[test]
fn a_constant_cannot_be_used_after_its_scope_closed() {
  // Test: a handle made inside an `if` body and used in the outer block is refused as `OutOfScope`.
  // Justification: the printed program would read a name that is not in scope there.
  let built = script_of(|b| {
    let yes = b.boolean(true);
    let mut escaped = std::option::Option::None;
    b.if_(&yes, |h| {
      let one = h.number(1.0);
      escaped = std::option::Option::Some(h.constant("inner", &one)?);
      std::result::Result::Ok(())
    })?;
    match escaped {
      std::option::Option::Some(handle) => b.run(&handle),
      std::option::Option::None => std::result::Result::Ok(()),
    }
  });
  std::assert_eq!(
    built,
    std::result::Result::Err(typewright::error::build_error::BuildError::OutOfScope {
      ident: std::string::String::from("inner"),
    })
  );
}

#[test]
fn a_narrowed_handle_cannot_outlive_the_block_that_proved_it() {
  // Test: a handle narrowed by a guard inside an `if` body is `OutOfScope` once that body closed.
  // Justification: TypeScript narrows only inside the block of the guard; outside it the name is
  // still nullable, so the narrowed type would be a lie there.
  let built = script_of(|b| {
    let document = b.document();
    let selector = b.string("p");
    let lookup = document.query_selector(&selector)?;
    let maybe = b.constant("maybe", &lookup)?;
    let yes = b.boolean(true);
    let mut escaped = std::option::Option::None;
    b.if_(&yes, |h| {
      escaped = std::option::Option::Some(h.guard_not_null(&maybe)?);
      std::result::Result::Ok(())
    })?;
    match escaped {
      std::option::Option::Some(narrowed) => b.run(&narrowed.closest(&selector)?),
      std::option::Option::None => std::result::Result::Ok(()),
    }
  });
  std::assert_eq!(
    built,
    std::result::Result::Err(typewright::error::build_error::BuildError::OutOfScope {
      ident: std::string::String::from("maybe"),
    })
  );
}

#[test]
fn a_handle_from_a_sibling_closure_is_refused_even_when_the_name_matches() {
  // Test: listener one's `target` handle used inside listener two, which declares its OWN `target`,
  // is refused as `OutOfScope`.
  // Justification: a name is not an identity. The handles carry declaration ids, so the matching
  // name cannot launder a handle of a different binding (and possibly a different type).
  let built = script_of(|b| {
    let document = b.document();
    let mut stale = std::option::Option::None;
    b.add_event_listener(
      &document,
      typewright::domain::typed::click::Click,
      "event",
      true,
      |h, event| {
        let raw = event.target()?;
        stale = std::option::Option::Some(h.constant("target", &raw)?);
        std::result::Result::Ok(())
      },
    )?;
    b.add_event_listener(
      &document,
      typewright::domain::typed::click::Click,
      "event",
      true,
      |h, event| {
        let raw = event.target()?;
        h.constant("target", &raw)?;
        match &stale {
          std::option::Option::Some(old) => h.run(old),
          std::option::Option::None => std::result::Result::Ok(()),
        }
      },
    )
  });
  std::assert_eq!(
    built,
    std::result::Result::Err(typewright::error::build_error::BuildError::OutOfScope {
      ident: std::string::String::from("target"),
    })
  );
}

#[test]
fn an_invalid_name_is_the_identifier_areas_refusal_unchanged() {
  // Test: a reserved word is refused with the identifier area's own error wrapped in `Ident`.
  // Justification: the typed layer adds no second spelling of a refusal the model already has.
  let built = script_of(|b| {
    let one = b.number(1.0);
    b.constant("return", &one)?;
    std::result::Result::Ok(())
  });
  std::assert_eq!(
    built,
    std::result::Result::Err(typewright::error::build_error::BuildError::Ident(
      typewright::error::ident_error::IdentError::ReservedWord {
        ident: std::string::String::from("return"),
      }
    ))
  );
}

#[test]
fn the_click_handler_is_emitted_as_a_corpus_pair_with_the_generators_own_bytes()
-> std::result::Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: the corpus pair on disk holds exactly the artifact's two projections.
  // Justification: the independent verifiers read these files and nothing else; a pair that differed
  // from the generator's output would verify something the generator never printed.
  let artifact = typewright::domain::compile_native::compile_native(&click_script()?);
  let (typescript, javascript) = corpus::emit("click", &artifact)?;
  std::assert_eq!(std::fs::read_to_string(typescript)?, artifact.ts());
  std::assert_eq!(std::fs::read_to_string(javascript)?, artifact.js());
  std::result::Result::Ok(())
}

#[test]
fn the_module_kind_prints_the_same_bytes_and_is_emitted_for_a_strict_parse()
-> std::result::Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: the click handler built as a MODULE prints exactly the bytes the classic build prints, and is
  // emitted to the corpus as a `module` pair.
  // Justification: the kind is metadata and never changes the text, so the pair is the same program; what
  // changes is the grammar an independent verifier must read it under (an ES module is always strict), and
  // the corpus label is what tells the verifier to do that.
  let classic = typewright::domain::compile_native::compile_native(&click_script()?);
  let module = typewright::domain::compile_native::compile_native(&click_script_of(
    typewright::domain::artifact::script_kind::ScriptKind::Module,
  )?);
  std::assert_eq!(
    module.kind(),
    typewright::domain::artifact::script_kind::ScriptKind::Module
  );
  std::assert_eq!(module.ts(), classic.ts());
  std::assert_eq!(module.js(), classic.js());
  let (typescript, javascript) = corpus::emit("click", &module)?;
  std::assert!(typescript.ends_with("click.module.ts"));
  std::assert!(javascript.ends_with("click.module.js"));
  std::result::Result::Ok(())
}
