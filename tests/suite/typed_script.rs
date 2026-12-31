//! The typed layer end to end: a generic click handler built from typed values, pinned in both
//! projections, and every build-time refusal the scope check owes.
//!
//! typewright-v1 TW-3 (the spike). The handler is the shape a real seam has (narrow an event target
//! with `instanceof`, narrow a nullable lookup, branch on an attribute, assign to a property, handle
//! a rejected promise) written ONLY through the typed API: no `Expr` or `Stmt` is named. Its
//! TypeScript is pinned byte for byte; its JavaScript is the TypeScript with the two erasable
//! annotations removed. GENERIC FIXTURE ONLY (the design book ch15 §478): this crate moves unchanged
//! to a neutral repository, so nothing here names a product, site or surface. A seam that ships a
//! script built with this layer pins its OWN bytes in its own test.
//!
//! The refusals: a name declared twice (same scope, or shadowing an outer one), a handle used after
//! its scope closed (a constant, a narrowing, and a same-named handle from a sibling closure), all
//! `BuildError`s. The type errors are in `typed_compile_fail.rs`.
//!
//! Revision History
//! - 2026-10-22T14:50:00Z @AI(typewright-v1 TW-3): NEW.
//! - 2026-10-22T19:50:00Z @AI(typewright-v1 TW-3): INERT until the typed layer's first green compile:
//!   the crate-level `cfg(any())` below compiles this target to an empty crate, so a workspace
//!   `cargo test` cannot fail on a typed layer that was never compiled. Deleting that one line, in
//!   the same edit that declares `pub mod typed;`, re-enables it.
//! - 2026-10-23T00:05:00Z @AI(typewright-v1 TW-3): RE-ENABLED with `pub mod typed;` (the entry above is
//!   superseded); RED returns this file to its `cfg(any())` form.
//! - 2026-10-23T08:20:00Z @AI(typewright-v1 TW-5): the click handler is also emitted as a corpus pair
//!   (`mod corpus;`), so the independent oracle verifies the bytes this file pins. No existing test or
//!   pin changed.
//! - 2026-10-23T13:35:21Z @AI(typewright-v1 TW-1): the package and every path in this file renamed the predecessor generator -> typewright (name only; no behaviour change).
//! - 2026-10-23T13:57:31Z @AI(typewright-v1 TW-5): the click handler is also built as a MODULE and emitted as a `module` corpus pair, so the oracle parses the generated code under strict mode too.
//! - 2026-10-23T15:44:22Z @AI(typewright-v1 P1): the fixture builder moved to `typewright::examples` (one program for the pins and the Boa vectors); the pinned bytes are unchanged.
//! - 2026-11-15T05:30:00Z @AI(typewright-v1 TW-11 S1, L14): the markers for the two new dependencies (`unicode-ident`, `unicode-normalization`).
//! - 2026-11-18T21:50:53Z @AI(typewright-v1 TW-11, typed index): the typed array read is emitted to the corpus as `typed_index`, for the oracle. A read whose array or index holds a name out of scope is `OutOfScope`.
//! - 2026-11-19T01:09:51Z @AI(typewright-v1 TW-11, record read, on the owner's rulings "Own-property guard" and "Annotated const"): the typed record read is emitted to the corpus as `typed_record`, for the oracle. A record whose value, or a read whose record or key, holds a name out of scope is `OutOfScope`.
//! - 2026-11-19T02:28:26Z @AI(typewright-v1 TW-11, write contract, on the owner's rulings "All three" and "Annotated const" (the map card)): the typed map is emitted to the corpus as `typed_map`, for the oracle.
//! - 2026-11-19T02:41:32Z @AI(typewright-v1 TW-11, write contract, on the owner's rulings "All three" and "Write only; reads guarded"): the checked slot and `push` are emitted to the corpus as `typed_slot`, for the oracle; a check, a slot write or a push that reads a name out of scope is `OutOfScope`.
//! - 2026-11-19T03:18:19Z @AI(typewright-v1 TW-11, keyed record, on the owner's rulings "Typed key, no guard", "Object type" and "Read and write"): the keyed record is emitted to the corpus as `typed_keyed_record`, for the oracle; a keyed record's value, a key's record, a choice's test or a written value that reads a name out of scope is `OutOfScope`.
//! - 2026-11-19T14:55:20Z @AI(typewright-v1, the typed layer's move, on the owner's rulings "Move and re-pin" and "Move now, first"): `src/domain/typed` is `src/rust`, and every `domain::typed` path is `rust` (path only; no behaviour change).
//! - 2026-11-19T15:56:14Z @AI(typewright-v1, the Rust front end, on the owner's ruling "Trace its serde impl"): the `serde-trace` feature's two crates marked, present only on an `--all-features` leg.
//! - 2026-11-20T06:29:23Z @AI(typewright-v1 TW-10 E3, the typed environment typestate): `script_of` names its block's place, `InPage`, which `Script::iife` builds; no expectation changed.
//! - 2026-11-20T15:55:39Z @AI(typewright-v1 TW-10 E6, on the owner's rulings "Marker file" and "New audited writer"): a script of each environment, built by its own constructor, is emitted through the audited writer with its `.environment` label; a script its environment refuses writes nothing; a pair written again with no environment loses its label. No existing test or pin changed.
//! - 2026-11-20T19:26:22Z @AI(typewright-v1 TW-9, on the owner's ruling "SingleQuote / DoubleQuote"): `PrintStyle::HouseClassic` is `PrintStyle::SingleQuote` and `PrintStyle::HouseDouble` is `PrintStyle::DoubleQuote` (names only; no printed byte and no expected value changes).
//! - 2026-11-26T13:42:12Z @AI(typewright-v1 TW-7 arrays, on the owner's ruling "New TsReadonlyArray<T>"): an arrow taking a `readonly string[]`, read at an index and guarded, is emitted to the corpus as `typed_readonly_index`, for the oracle; and a read of a readonly array, or at an index, that holds a name out of scope is `OutOfScope`; both appended last.
//! - 2026-11-27T23:50:33Z @AI(typewright-v1 SPD-4, on the owner's ruling "Root tests into one binary"): moved from `tests/typed_script.rs` into the one suite (`tests/suite/main.rs`) as a module; the dependency markers are in `main.rs` once, the `mod` lines of the shared corpus modules are gone (`main.rs` declares each once) and each call names its module by path (`crate::corpus`, `crate::corpus_environment`); no test body or expected value changes otherwise.
//! - 2026-11-28T20:39:52Z @AI(typewright-v1 iteration landing I3, on the owner's ruling "Full combinator set"): pin the iteration program and emit its corpus pair.
//! - 2026-11-28T20:41:39Z @AI(typewright-v1 iteration landing I4, on the owner's ruling "Replace with a match"): pin a literal match on a narrowed constant.
//! - 2026-11-28T22:17:33Z @AI(typewright-v1 TW-11 typed async, on the owner's ruling "Expression body when it can"): pin both async projections, scope refusals and the corpus pair.
//! - 2026-11-28T22:22:43Z @AI(typewright-v1 TW-11 Unicode bindings, on the owner's ruling "A name enum per position"): pin typed Unicode reads and spelling collisions.
//! - 2026-11-29T17:29:05Z @AI(typewright-v1 FD, on the owner's ruling "as D at construction (Recommended)"): cover reads of omitted dictionary members.
//! - 2026-11-29T17:29:06Z @AI(typewright-v1 FU, on the owner's ruling "Intersect with TS 6.0.3"): Pin the review's Unicode binding.
//! - 2026-11-29T17:29:18Z @AI(typewright-v1 typed fixes, astra review finding 4, with the owner's ruling "Predicate takes T | undefined" for the two find lines): Port the fresh-array review regression; the iteration pin's find calls take the hole-aware predicate.
//! - 2026-11-29T19:27:46Z @AI(typewright-v1 TW-4 audit projection, per the PRD's §3.6 "The audit projection" and §3.2 "derived, never supplied"): pin derived types and corpus bytes at the typed entry points.
//! - 2026-11-29T21:47:31Z @AI(typewright-v1 the typed-layer label, on the owner's ruling "Typed-layer stems (Recommended)"): every pair built through the typed layer is written by `corpus_typed::emit_typed` and passes it to the audited writer, so it carries the `.layer` label; four tests, last, pin the label, the writer's refusal of an unlabelled typed-layer program, the removal of a stale label and an environment-labelled pair's two labels. No existing expected value changes.
//! - 2026-11-30T18:24:32Z @AI(typewright-v1 tour gap G2, on the owner's ruling "`Ex<TsBoolean>::choose` (Recommended)"): a chosen value pinned in both projections and the audit projection, written to the corpus as a typed-layer stem; the test, appended LAST.
//! - 2026-11-30T18:30:56Z @AI(typewright-v1 the typed-layer provenance flag, on the owner's ruling "Provenance flag (Recommended)"): `corpus::emit` refuses a typed-layer program with no constant, and `corpus_typed::emit_typed` refuses a model-layer program, each writing nothing; the two tests, appended LAST.
//! - 2026-12-01T01:40:55Z @AI(typewright-v1 SPD-1 step R10, the release gate's printer finding X1053): `corpus::emit` refuses a model-layer program whose body was copied from a typed-layer program declaring a constant, by its audit check (the provenance flag marks only what `Script` built); the test, appended LAST.
//! - 2026-12-01T01:42:14Z @AI(typewright-v1 tour gap G1, on the owner's ruling "`Ex<TsString>::concat` (Recommended)"): a greeting joined from two strings, pinned in both projections and the audit projection, written to the corpus as a typed-layer stem; the test, appended LAST.
//! - 2026-12-03T20:33:56Z @AI(typewright-v1 G8, on the owner's ruling "Refuse an all-null array (Recommended)"): Check the numeric guard and array construction contract.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-10T13:23:38Z @AI(typewright-v1 G11-G14 for the STC popup, on the owner's word "CODE EVERYTHING WE CAN!"): six tests, appended last: the calls of two to five arguments (G11) and their reads, the negation (G12), a `chrome.runtime.Port` as an arrow parameter and a map value (G14), and the run-time-key own-field read and boolean guard (G15) and their reads; four typed-layer corpus stems.
//! - 2026-12-12T17:10:49Z @AI(typewright-v1 0.2.0 Phase A, on the owner's ruling "Close all four as 0.2.0 (Recommended)"): a justification comment names the strict type check (`verify.sh` step 13) as what selects by the layer label; no expected value changed.
//! - 2026-12-14T15:06:45Z @AI(typewright-v1 0.2.0 Phase C B, on the owner's rulings "Sealed macros (Recommended)" and "Exhaustive closure (Recommended)"): the keyed records are declared over `record_keys!` key sets (`Single`, `Pair`), appended last, with their values from an exhaustive closure, and `key` and `choose` take a key of the set and return no `Result`; the same keys and values, so no expected value and no printed byte changes.
//! - 2026-12-24T17:58:30Z @AI(typewright-v1 0.2.0 Phase D door, on the owner's ruling "Opaque output (Recommended)"): a `Script` constructor returns a `Program`, so this file reads one (a test that still needs the body model reads it through the transitional `module()`).
//! - 2026-12-30T07:01:04Z @AI(typewright-v1 0.2.0 Phase D step (b), Map.delete, on the owner's ruling "Check in place (Recommended)"): `a_map_entry_deleted_by_a_run_time_key_is_emitted_for_the_oracle`, appended last: `TsMap::delete` in the corpus as `typed_map_delete`.
//! - 2026-12-30T15:10:22Z @AI(typewright-v1 0.2.0 Phase D step (b), WeakSet, on the owner's ruling "Sealed WeakKey trait (Recommended)"): `a_weak_set_of_ports_is_emitted_for_the_oracle`, appended last: a `WeakSet` of `RuntimePort` in the corpus as `typed_weak_set`, the proof of its `WeakKey` impl.

type Built = std::result::Result<
  typewright::rust::program::Program,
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

/// The same handler, typed only through the typed layer, as a script of the given kind: the SHARED example.
fn click_script_of(kind: typewright::domain::artifact::script_kind::ScriptKind) -> Built {
  typewright::examples::click_handler::click_handler(kind)
}

/// A script that runs `build` over the root block, for the refusal tests.
fn script_of<F>(build: F) -> Built
where
  F: for<'s> FnOnce(
    &mut typewright::rust::block::Block<
      's,
      '_,
      typewright::rust::ts_void::TsVoid,
      typewright::rust::in_page::InPage,
    >,
  ) -> std::result::Result<(), typewright::error::build_error::BuildError>,
{
  typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    build,
  )
}

#[test]
fn the_typed_click_handler_prints_its_pinned_typescript()
-> std::result::Result<(), typewright::error::build_error::BuildError> {
  // Test: the module built only through the typed API prints the pinned TypeScript.
  // Justification: the typed layer is a facade over the one printer, so the bytes must be the ones a
  // hand-built model of the same program prints.
  let artifact = typewright::domain::compile_native::compile_native(click_script()?.module());
  std::assert_eq!(artifact.ts(), CLICK_TS);
  std::result::Result::Ok(())
}

#[test]
fn the_javascript_is_the_typescript_minus_its_two_annotation_kinds()
-> std::result::Result<(), typewright::error::build_error::BuildError> {
  // Test: erasing the listener parameter's annotation and the `void` returns of the TypeScript gives
  // exactly the JavaScript projection.
  // Justification: the erasure invariant (typewright-v1 plan M1B), on a program built through the typed
  // layer.
  let artifact = typewright::domain::compile_native::compile_native(click_script()?.module());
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
    typewright::domain::compile_native::compile_native(first.module()),
    typewright::domain::compile_native::compile_native(second.module())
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
  let artifact = typewright::domain::compile_native::compile_native(built.module());
  std::assert_eq!(
    artifact.js(),
    "(function () {\n  if (true) {\n    const x = 1;\n  }\n  if (true) {\n    const x = 1;\n  }\n})();\n"
  );
  std::result::Result::Ok(())
}

#[test]
fn an_array_or_an_index_that_reads_a_name_out_of_scope_is_refused() {
  // Test: an array whose element is a constant from a closed `if` body, and an index that is such a constant, are
  // each refused as `OutOfScope` when the read is declared.
  // Justification: the array and the index carry the names they read, so the declaration that holds the read
  // checks them. One that dropped them would print a read of a name that is not in scope there.
  for escaped_as in ["element", "index"] {
    let built = script_of(|b| {
      let yes = b.boolean(true);
      let mut escaped = std::option::Option::None;
      b.if_(&yes, |h| {
        let one = h.number(1.0);
        escaped = std::option::Option::Some(h.constant("inner", &one)?);
        std::result::Result::Ok(())
      })?;
      let std::option::Option::Some(inner) = escaped else {
        return std::result::Result::Ok(());
      };
      let zero = b.number(0.0);
      let two = b.number(2.0);
      let read = if escaped_as == "element" {
        b.array(&inner, &[])?.index(&zero)
      } else {
        b.array(&two, &[])?.index(&inner)
      };
      b.constant("read", &read)?;
      std::result::Result::Ok(())
    });
    std::assert_eq!(
      built,
      std::result::Result::Err(typewright::error::build_error::BuildError::OutOfScope {
        ident: std::string::String::from("inner"),
      }),
      "{escaped_as}"
    );
  }
}

#[test]
fn a_record_value_or_a_record_read_that_reads_a_name_out_of_scope_is_refused() {
  // Test: a record whose value is a constant from a closed `if` body is refused when it is declared; a read of a
  // record declared in a closed `if` body, and a read at a key declared in one, are refused when the read is
  // declared. Each refusal is `OutOfScope` naming `inner`.
  // Justification: the record's values, the record and the key carry the names they read, so the declaration that
  // holds them checks them. One that dropped them would print a read of a name that is not in scope there.
  for escaped_as in ["value", "record", "key"] {
    let built = script_of(|b| {
      let yes = b.boolean(true);
      let mut number = std::option::Option::None;
      let mut record = std::option::Option::None;
      let mut key = std::option::Option::None;
      b.if_(&yes, |h| {
        let one = h.number(1.0);
        let a = h.string("a");
        match escaped_as {
          "value" => number = std::option::Option::Some(h.constant("inner", &one)?),
          "record" => record = std::option::Option::Some(h.record("inner", &[("a", &one)])?),
          _ => key = std::option::Option::Some(h.constant("inner", &a)?),
        }
        std::result::Result::Ok(())
      })?;
      if let std::option::Option::Some(inner) = number {
        b.record("outer", &[("a", &inner)])?;
        return std::result::Result::Ok(());
      }
      let two = b.number(2.0);
      let outer = b.record("outer", &[("a", &two)])?;
      let a = b.string("a");
      let outer_key = b.constant("key", &a)?;
      let read = match (&record, &key) {
        (std::option::Option::Some(inner), _) => b.record_get(inner, &outer_key)?,
        (_, std::option::Option::Some(inner)) => b.record_get(&outer, inner)?,
        _ => return std::result::Result::Ok(()),
      };
      b.constant("read", &read)?;
      std::result::Result::Ok(())
    });
    std::assert_eq!(
      built,
      std::result::Result::Err(typewright::error::build_error::BuildError::OutOfScope {
        ident: std::string::String::from("inner"),
      }),
      "{escaped_as}"
    );
  }
}

#[test]
fn a_map_write_or_read_that_reads_a_name_out_of_scope_is_refused() {
  // Test: a `set` whose key, or whose value, is a constant from a closed `if` body, and a `has` or a `get` whose key
  // is one, are each refused as `OutOfScope` naming `inner` when the statement that holds them is built.
  // Justification: each method carries the names its arguments read, so the statement that holds the call checks
  // them. One that dropped them would print a read of a name that is not in scope there.
  for escaped_as in ["set key", "set value", "has key", "get key"] {
    let built = script_of(|b| {
      let scores = b.map::<typewright::rust::ts_string::TsString>("scores")?;
      let yes = b.boolean(true);
      let mut escaped = std::option::Option::None;
      b.if_(&yes, |h| {
        let a = h.string("a");
        escaped = std::option::Option::Some(h.constant("inner", &a)?);
        std::result::Result::Ok(())
      })?;
      let std::option::Option::Some(inner) = escaped else {
        return std::result::Result::Ok(());
      };
      let a = b.string("a");
      match escaped_as {
        "set key" => b.run(&scores.set(&inner, &a)?)?,
        "set value" => b.run(&scores.set(&a, &inner)?)?,
        "has key" => b.run(&scores.has(&inner)?)?,
        _ => b.run(&scores.get(&inner)?)?,
      }
      std::result::Result::Ok(())
    });
    std::assert_eq!(
      built,
      std::result::Result::Err(typewright::error::build_error::BuildError::OutOfScope {
        ident: std::string::String::from("inner"),
      }),
      "{escaped_as}"
    );
  }
}

#[test]
fn a_slot_check_write_or_push_that_reads_a_name_out_of_scope_is_refused() {
  // Test: a checked slot over an array, or at an index, declared in a closed `if` body is refused when the check is
  // built; a slot write of such a value, and a push of one, are refused when the statement is built. Each refusal is
  // `OutOfScope` naming `inner`.
  // Justification: the check, the write and the push each carry the names they read, so the statement that holds
  // them checks them. One that dropped them would print a read of a name that is not in scope there.
  for escaped_as in ["array", "index", "written", "pushed"] {
    let built = script_of(|b| {
      let yes = b.boolean(true);
      let mut array = std::option::Option::None;
      let mut text = std::option::Option::None;
      let mut number = std::option::Option::None;
      b.if_(&yes, |h| {
        let a = h.string("a");
        let zero = h.number(0.0);
        match escaped_as {
          "array" => array = std::option::Option::Some(h.constant("inner", &h.array(&a, &[])?)?),
          "index" => number = std::option::Option::Some(h.constant("inner", &zero)?),
          _ => text = std::option::Option::Some(h.constant("inner", &a)?),
        }
        std::result::Result::Ok(())
      })?;
      let a = b.string("a");
      let list = b.array(&a, &[])?;
      let items = b.constant("items", &list)?;
      let zero = b.number(0.0);
      let index = b.constant("index", &zero)?;
      match (escaped_as, &array, &number, &text) {
        ("array", std::option::Option::Some(inner), _, _) => {
          b.if_slot(inner, &index, |_, _| std::result::Result::Ok(()))?
        }
        ("index", _, std::option::Option::Some(inner), _) => {
          b.if_slot(&items, inner, |_, _| std::result::Result::Ok(()))?
        }
        ("written", _, _, std::option::Option::Some(inner)) => {
          b.if_slot(&items, &index, |c, slot| c.set_slot(slot, inner))?
        }
        (_, _, _, std::option::Option::Some(inner)) => b.run(&items.push(inner)?)?,
        _ => {}
      }
      std::result::Result::Ok(())
    });
    std::assert_eq!(
      built,
      std::result::Result::Err(typewright::error::build_error::BuildError::OutOfScope {
        ident: std::string::String::from("inner"),
      }),
      "{escaped_as}"
    );
  }
}

#[test]
fn a_keyed_record_value_key_choice_or_write_that_reads_a_name_out_of_scope_is_refused() {
  // Test: a keyed record whose value, a key whose record, a choice whose test, or a write whose value was declared
  // in a closed `if` body is refused when the record, the read, the choice's write or the write is built, each
  // `OutOfScope` naming `inner`.
  // Justification: a key carries its record's name and its test's names, and the record and the write carry their
  // values' names, so the statement that holds them checks them. One that dropped them would print a read of a
  // name that is not in scope there.
  for escaped_as in ["value", "record", "test", "written"] {
    let built = script_of(|b| {
      let yes = b.boolean(true);
      let mut number = std::option::Option::None;
      let mut record = std::option::Option::None;
      let mut flag = std::option::Option::None;
      b.if_(&yes, |h| {
        let one = h.number(1.0);
        match escaped_as {
          "record" => {
            record =
              std::option::Option::Some(h.keyed_record("inner", |key: Single| match key {
                Single::A => one.clone(),
              })?)
          }
          "test" => {
            let t = h.boolean(true);
            flag = std::option::Option::Some(h.constant("inner", &t)?)
          }
          _ => number = std::option::Option::Some(h.constant("inner", &one)?),
        }
        std::result::Result::Ok(())
      })?;
      let one = b.number(1.0);
      match (escaped_as, &number, &record, &flag) {
        ("value", std::option::Option::Some(inner), _, _) => {
          b.keyed_record("scores", |key: Single| match key {
            Single::A => (**inner).clone(),
          })?;
        }
        ("record", _, std::option::Option::Some(inner), _) => {
          b.constant("copy", &inner.key(Single::A).get())?;
        }
        ("test", _, _, std::option::Option::Some(inner)) => {
          let scores = b.keyed_record("scores", |key: Pair| match key {
            Pair::A => one.clone(),
            Pair::B => one.clone(),
          })?;
          b.set_key(&scores.choose(inner, Pair::A, Pair::B), &one)?;
        }
        (_, std::option::Option::Some(inner), _, _) => {
          let scores = b.keyed_record("scores", |key: Single| match key {
            Single::A => one.clone(),
          })?;
          b.set_key(&scores.key(Single::A), inner)?;
        }
        _ => {}
      }
      std::result::Result::Ok(())
    });
    std::assert_eq!(
      built,
      std::result::Result::Err(typewright::error::build_error::BuildError::OutOfScope {
        ident: std::string::String::from("inner"),
      }),
      "{escaped_as}"
    );
  }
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
      typewright::rust::click::Click,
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
      typewright::rust::click::Click,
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
  let program = click_script()?;
  let artifact = typewright::domain::compile_native::compile_native(program.module());
  let (typescript, javascript) = crate::corpus_typed::emit_typed("click", program.module())?;
  std::assert_eq!(std::fs::read_to_string(typescript)?, artifact.ts());
  std::assert_eq!(std::fs::read_to_string(javascript)?, artifact.js());
  std::result::Result::Ok(())
}

#[test]
fn an_array_read_by_a_run_time_index_is_emitted_for_the_oracle()
-> std::result::Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: a script that reads an array of two strings at a declared index, guards the read with `guard_defined`
  // and uses the element is emitted to the corpus as `typed_index`, and the pair on disk is the artifact's two
  // projections.
  // Justification: the oracle reads this pair with oxc and compares its digest with the model's, so the run-time
  // key and the `undefined` test are checked by a parser that is not ours.
  let program = script_of(|b| {
    let a = b.string("a");
    let second = b.string("b");
    let list = b.array(&a, &[&second])?;
    let items = b.constant("items", &list)?;
    let one = b.number(1.0);
    let index = b.constant("index", &one)?;
    let read = items.index(&index);
    let item = b.constant("item", &read)?;
    let present = b.guard_defined(&item)?;
    b.constant("copy", &present)?;
    std::result::Result::Ok(())
  })?;
  let artifact = typewright::domain::compile_native::compile_native(program.module());
  let (typescript, javascript) = crate::corpus_typed::emit_typed("typed_index", program.module())?;
  std::assert_eq!(std::fs::read_to_string(typescript)?, artifact.ts());
  std::assert_eq!(std::fs::read_to_string(javascript)?, artifact.js());
  std::assert!(artifact.js().contains("const item = items[index];"));
  std::result::Result::Ok(())
}

#[test]
fn a_record_read_by_a_run_time_key_is_emitted_for_the_oracle()
-> std::result::Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: a script that declares a record of two numbers, reads it at a declared string key through the own-property
  // guard, guards the read with `guard_defined` and uses the value is emitted to the corpus as `typed_record`, and the
  // pair on disk is the artifact's two projections.
  // Justification: the oracle reads this pair with oxc and compares its digest with the model's, so the annotated
  // record, the guard's call and the conditional read are checked by a parser that is not ours.
  let program = script_of(|b| {
    let one = b.number(1.0);
    let two = b.number(2.0);
    let scores = b.record("scores", &[("a", &one), ("b", &two)])?;
    let a = b.string("a");
    let key = b.constant("key", &a)?;
    let read = b.record_get(&scores, &key)?;
    let score = b.constant("score", &read)?;
    let present = b.guard_defined(&score)?;
    b.constant("copy", &present)?;
    std::result::Result::Ok(())
  })?;
  let artifact = typewright::domain::compile_native::compile_native(program.module());
  let (typescript, javascript) = crate::corpus_typed::emit_typed("typed_record", program.module())?;
  std::assert_eq!(std::fs::read_to_string(typescript)?, artifact.ts());
  std::assert_eq!(std::fs::read_to_string(javascript)?, artifact.js());
  std::assert!(
    artifact
      .ts()
      .contains("const scores: Record< string, number> = { a: 1, b: 2 };")
  );
  std::assert!(artifact.js().contains(
    "const score = Object.prototype.hasOwnProperty.call(scores, key) ? scores[key] : undefined;"
  ));
  std::result::Result::Ok(())
}

#[test]
fn a_map_written_and_read_by_a_run_time_key_is_emitted_for_the_oracle()
-> std::result::Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: a script that declares a map of numbers, sets it at a declared key, reads it back with `get`, guards the
  // read and uses the value is emitted to the corpus as `typed_map`, and the pair on disk is the artifact's two
  // projections.
  // Justification: the oracle reads this pair with oxc and compares its digest with the model's, so the annotated
  // `Map<string, number>`, the `new Map()` and the two method calls are checked by a parser that is not ours.
  let program = script_of(|b| {
    let scores = b.map::<typewright::rust::ts_number::TsNumber>("scores")?;
    let a = b.string("a");
    let key = b.constant("key", &a)?;
    let one = b.number(1.0);
    b.run(&scores.set(&key, &one)?)?;
    let read = scores.get(&key)?;
    let score = b.constant("score", &read)?;
    let present = b.guard_defined(&score)?;
    b.constant("copy", &present)?;
    std::result::Result::Ok(())
  })?;
  let artifact = typewright::domain::compile_native::compile_native(program.module());
  let (typescript, javascript) = crate::corpus_typed::emit_typed("typed_map", program.module())?;
  std::assert_eq!(std::fs::read_to_string(typescript)?, artifact.ts());
  std::assert_eq!(std::fs::read_to_string(javascript)?, artifact.js());
  std::assert!(
    artifact
      .ts()
      .contains("const scores: Map< string, number> = new Map();")
  );
  std::assert!(artifact.js().contains("const score = scores.get(key);"));
  std::result::Result::Ok(())
}

#[test]
fn a_checked_slot_write_and_a_push_are_emitted_for_the_oracle()
-> std::result::Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: a script that writes an array element through a checked slot and then pushes a value is emitted to the
  // corpus as `typed_slot`, and the pair on disk is the artifact's two projections.
  // Justification: the oracle reads this pair with oxc and compares its digest with the model's, so the bounds
  // check, the element assignment and the push are checked by a parser that is not ours.
  let program = script_of(|b| {
    let a = b.string("a");
    let second = b.string("b");
    let list = b.array(&a, &[&second])?;
    let items = b.constant("items", &list)?;
    let one = b.number(1.0);
    let index = b.constant("index", &one)?;
    b.if_slot(&items, &index, |inner, slot| {
      let c = inner.string("c");
      inner.set_slot(slot, &c)
    })?;
    let d = b.string("d");
    b.run(&items.push(&d)?)?;
    std::result::Result::Ok(())
  })?;
  let artifact = typewright::domain::compile_native::compile_native(program.module());
  let (typescript, javascript) = crate::corpus_typed::emit_typed("typed_slot", program.module())?;
  std::assert_eq!(std::fs::read_to_string(typescript)?, artifact.ts());
  std::assert_eq!(std::fs::read_to_string(javascript)?, artifact.js());
  std::assert!(artifact.js().contains("    items[index] = 'c';"));
  std::result::Result::Ok(())
}

#[test]
fn a_keyed_record_written_and_read_by_a_typed_key_is_emitted_for_the_oracle()
-> std::result::Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: a script that declares a keyed record, writes it at a key chosen at run time and reads it at a fixed key
  // is emitted to the corpus as `typed_keyed_record`, and the pair on disk is the artifact's two projections.
  // Justification: the oracle reads this pair with oxc and compares its digest with the model's, so the object
  // type annotation, its erasure and the computed write and read are checked by a parser that is not ours.
  let program = script_of(|b| {
    let one = b.number(1.0);
    let two = b.number(2.0);
    let scores = b.keyed_record("scores", |key: Pair| match key {
      Pair::A => one.clone(),
      Pair::B => two.clone(),
    })?;
    let yes = b.boolean(true);
    let flag = b.constant("flag", &yes)?;
    let three = b.number(3.0);
    b.set_key(&scores.choose(&flag, Pair::A, Pair::B), &three)?;
    b.constant("copy", &scores.key(Pair::A).get())?;
    std::result::Result::Ok(())
  })?;
  let artifact = typewright::domain::compile_native::compile_native(program.module());
  let (typescript, javascript) =
    crate::corpus_typed::emit_typed("typed_keyed_record", program.module())?;
  std::assert_eq!(std::fs::read_to_string(typescript)?, artifact.ts());
  std::assert_eq!(std::fs::read_to_string(javascript)?, artifact.js());
  std::assert!(
    artifact
      .ts()
      .contains("  const scores: { a: number; b: number } = { a: 1, b: 2 };")
  );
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
  let classic = typewright::domain::compile_native::compile_native(click_script()?.module());
  let program = click_script_of(typewright::domain::artifact::script_kind::ScriptKind::Module)?;
  let module = typewright::domain::compile_native::compile_native(program.module());
  std::assert_eq!(
    module.kind(),
    typewright::domain::artifact::script_kind::ScriptKind::Module
  );
  std::assert_eq!(module.ts(), classic.ts());
  std::assert_eq!(module.js(), classic.js());
  let (typescript, javascript) = crate::corpus_typed::emit_typed("click", program.module())?;
  std::assert!(typescript.ends_with("click.module.ts"));
  std::assert!(javascript.ends_with("click.module.js"));
  std::result::Result::Ok(())
}

/// A page script and a content script that read the document, and a service worker and a worker that do not:
/// each built by its own environment's constructor, with the environment it was built for.
fn a_script_of_each_environment() -> std::result::Result<
  std::vec::Vec<(
    &'static str,
    typewright::rust::program::Program,
    typewright::domain::environment::target_environment::Environment,
  )>,
  typewright::error::build_error::BuildError,
> {
  let classic = typewright::domain::artifact::script_kind::ScriptKind::Classic;
  let style = typewright::domain::ts_module::print_style::PrintStyle::SingleQuote;
  let page = typewright::rust::script::Script::iife(classic, style, |b| {
    let selector = b.string("[data-role=\"media\"]");
    let media = b.constant("MEDIA", &selector)?;
    let found = b.document().query_selector(&media)?;
    b.constant("found", &found)?;
    std::result::Result::Ok(())
  })?;
  let content_script =
    typewright::rust::script::Script::content_script_iife(classic, style, |b| {
      let selector = b.string("[data-role=\"media\"]");
      let media = b.constant("MEDIA", &selector)?;
      let found = b.document().query_selector(&media)?;
      b.constant("found", &found)?;
      std::result::Result::Ok(())
    })?;
  let service_worker =
    typewright::rust::script::Script::service_worker_iife(classic, style, |b| {
      let ready = b.boolean(true);
      b.constant("ready", &ready)?;
      std::result::Result::Ok(())
    })?;
  let worker = typewright::rust::script::Script::worker_iife(classic, style, |b| {
    let ready = b.boolean(true);
    b.constant("ready", &ready)?;
    std::result::Result::Ok(())
  })?;
  std::result::Result::Ok(std::vec![
    (
      "typed_page",
      page,
      typewright::domain::environment::target_environment::Environment::Page,
    ),
    (
      "typed_content_script",
      content_script,
      typewright::domain::environment::target_environment::Environment::ContentScript,
    ),
    (
      "typed_service_worker",
      service_worker,
      typewright::domain::environment::target_environment::Environment::ServiceWorker,
    ),
    (
      "typed_worker",
      worker,
      typewright::domain::environment::target_environment::Environment::Worker,
    ),
  ])
}

#[test]
fn a_script_of_each_environment_is_emitted_with_its_environment_label()
-> std::result::Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: a script of each of the four environments, built by that environment's constructor and written through
  // the audited writer, is on disk as the artifact's two projections with a `.environment` marker holding the
  // environment's name and a line break: `page`, `content-script`, `service-worker`, `worker`.
  // Justification: the label is what a type checker reads to choose the environment's library (a service worker
  // has `lib.webworker`, not `lib.dom`), so its bytes are pinned here; the oracle reads the same pairs.
  let port = typewright::adapters::chromium_scripting::ChromiumScripting;
  let mut labels = std::vec::Vec::new();
  for (name, module, environment) in a_script_of_each_environment()? {
    let artifact = typewright::domain::compile_native::compile_native(module.module());
    let (typescript, javascript) = crate::corpus_environment::emit_for_environment(
      name,
      module.module(),
      environment,
      &port,
      crate::corpus_typed::emit_typed,
    )?;
    std::assert_eq!(std::fs::read_to_string(&typescript)?, artifact.ts());
    std::assert_eq!(std::fs::read_to_string(javascript)?, artifact.js());
    labels.push(std::fs::read_to_string(
      typescript.with_extension("environment"),
    )?);
  }
  std::assert_eq!(
    labels,
    ["page\n", "content-script\n", "service-worker\n", "worker\n"]
  );
  std::result::Result::Ok(())
}

#[test]
fn a_script_its_environment_refuses_is_not_written()
-> std::result::Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: the page script, which reads `document`, written through the audited writer for a service worker, is the
  // audit's refusal (`Global`, the DOM, `document`), and no file of its name is on disk.
  // Justification: a label says the pair passed its environment's audit; a writer that labelled a refused module
  // would hand a type checker a program the environment cannot run. This is the writer's must-fail arm.
  let port = typewright::adapters::chromium_scripting::ChromiumScripting;
  let (_, page, _) = a_script_of_each_environment()?.swap_remove(0);
  let worker = typewright::domain::environment::target_environment::Environment::ServiceWorker;
  let refused = crate::corpus_environment::emit_for_environment(
    "typed_refused",
    page.module(),
    worker,
    &port,
    crate::corpus_typed::emit_typed,
  )
  .err()
  .ok_or("the page script was written for a service worker")?;
  std::assert_eq!(
    refused
      .downcast_ref::<typewright::domain::environment::environment_refusal::EnvironmentRefusal>(),
    std::option::Option::Some(
      &typewright::domain::environment::environment_refusal::EnvironmentRefusal::Global {
        environment: worker,
        capability: typewright::domain::environment::capability::Capability::Dom,
        name: std::string::String::from("document"),
      }
    )
  );
  for extension in ["ts", "js", "digest", "shipped", "environment"] {
    let path = crate::corpus::directory().join(["typed_refused.classic.", extension].concat());
    std::assert!(!path.exists(), "{}", path.display());
  }
  std::result::Result::Ok(())
}

#[test]
fn a_pair_written_again_with_no_environment_loses_its_label()
-> std::result::Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: a worker script written through the audited writer has a `.environment` marker, and the same name written
  // again by `emit_typed`, which names no environment, has none.
  // Justification: the corpus directory outlives a run, so a label an earlier run wrote would otherwise stay on a
  // pair that no longer names its environment, and a type checker would choose a library for it.
  let port = typewright::adapters::chromium_scripting::ChromiumScripting;
  let (_, worker, environment) = a_script_of_each_environment()?.swap_remove(3);
  let (labelled, _) = crate::corpus_environment::emit_for_environment(
    "typed_relabelled",
    worker.module(),
    environment,
    &port,
    crate::corpus_typed::emit_typed,
  )?;
  std::assert!(labelled.with_extension("environment").is_file());
  let (unlabelled, _) = crate::corpus_typed::emit_typed("typed_relabelled", worker.module())?;
  std::assert_eq!(unlabelled, labelled);
  std::assert!(!unlabelled.with_extension("environment").exists());
  std::result::Result::Ok(())
}

#[test]
fn a_readonly_array_read_by_a_run_time_index_is_emitted_for_the_oracle()
-> std::result::Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: a script whose arrow takes a `readonly string[]`, reads it at index 0 and guards the read with
  // `guard_defined` is emitted to the corpus as `typed_readonly_index`, and the pair on disk is the artifact's two
  // projections.
  // Justification: the oracle reads this pair with oxc and compares its digest with the model's, so `readonly T[]` in
  // a parameter and the index read on a readonly array are checked by a parser that is not ours.
  let program = script_of(|b| {
    let read = b.void_arrow1::<typewright::rust::ts_readonly_array::TsReadonlyArray<
      typewright::rust::ts_string::TsString,
    >, _>("items", |inner, items| {
      let zero = inner.number(0.0);
      let item = inner.constant("item", &items.index(&zero))?;
      let present = inner.guard_defined(&item)?;
      inner.constant("copy", &present)?;
      std::result::Result::Ok(())
    })?;
    b.constant("read", &read)?;
    std::result::Result::Ok(())
  })?;
  let artifact = typewright::domain::compile_native::compile_native(program.module());
  let (typescript, javascript) =
    crate::corpus_typed::emit_typed("typed_readonly_index", program.module())?;
  std::assert_eq!(std::fs::read_to_string(typescript)?, artifact.ts());
  std::assert_eq!(std::fs::read_to_string(javascript)?, artifact.js());
  std::assert!(
    artifact
      .ts()
      .contains("const read = (items: readonly string[]): void => {")
  );
  std::assert!(artifact.js().contains("const item = items[0];"));
  std::result::Result::Ok(())
}

#[test]
fn a_readonly_array_or_its_index_that_reads_a_name_out_of_scope_is_refused() {
  // Test: a read of an arrow's `readonly string[]` parameter declared after the arrow, and a read inside the arrow at
  // an index that is a constant from a closed `if` body, are each refused as `OutOfScope`, naming the escaped name.
  // Justification: the readonly array and the index carry the names they read, as `TsArray`'s do, so the declaration
  // that holds the read checks them; one that dropped them would print a read of a name that is not in scope there.
  type Strings =
    typewright::rust::ts_readonly_array::TsReadonlyArray<typewright::rust::ts_string::TsString>;
  let array_escapes = script_of(|b| {
    let mut escaped = std::option::Option::None;
    let arrow = b.void_arrow1::<Strings, _>("items", |inner, items| {
      let zero = inner.number(0.0);
      escaped = std::option::Option::Some(items.index(&zero));
      std::result::Result::Ok(())
    })?;
    b.constant("arrow", &arrow)?;
    let std::option::Option::Some(read) = escaped else {
      return std::result::Result::Ok(());
    };
    b.constant("read", &read)?;
    std::result::Result::Ok(())
  });
  std::assert_eq!(
    array_escapes,
    std::result::Result::Err(typewright::error::build_error::BuildError::OutOfScope {
      ident: std::string::String::from("items"),
    })
  );
  let index_escapes = script_of(|b| {
    let arrow = b.void_arrow1::<Strings, _>("items", |inner, items| {
      let yes = inner.boolean(true);
      let mut escaped = std::option::Option::None;
      inner.if_(&yes, |h| {
        let one = h.number(1.0);
        escaped = std::option::Option::Some(h.constant("inner", &one)?);
        std::result::Result::Ok(())
      })?;
      let std::option::Option::Some(index) = escaped else {
        return std::result::Result::Ok(());
      };
      inner.constant("read", &items.index(&index))?;
      std::result::Result::Ok(())
    })?;
    b.constant("arrow", &arrow)?;
    std::result::Result::Ok(())
  });
  std::assert_eq!(
    index_escapes,
    std::result::Result::Err(typewright::error::build_error::BuildError::OutOfScope {
      ident: std::string::String::from("inner"),
    })
  );
}

// The typed program also executed by the Boa harness.
#[path = "../fixtures/array_iteration.rs"]
mod array_iteration;

#[test]
fn array_iteration_prints_both_projections_and_emits_the_pair()
-> std::result::Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: pin the TypeScript and JavaScript built with all seven methods and both value body forms.
  // Justification: the checked Rust signatures must describe the actual calls the independent parser reads.
  let module = array_iteration::program()?;
  let artifact = typewright::domain::compile_native::compile_native(module.module());
  std::assert_eq!(
    artifact.ts(),
    r#"(function () {
  const xs = [2, 1, 3];
  const keep = (item: number): boolean => item !== 1;
  const mapped = xs.map(keep);
  const filtered = xs.filter(keep);
  const present = (item: number | undefined): boolean => item === undefined === false;
  const found = xs.find(present);
  if (found === undefined) {
    return;
  }
  const first = found;
  const any = xs.some(keep);
  const all = xs.every(keep);
  const fold = (seen: boolean, item: number): boolean => {
    const hit = item === 2;
    return seen || hit;
  };
  const reduced = xs.reduce(fold, false);
  const empty = xs.filter((n: number): boolean => n === 9);
  const missing = empty.find(present);
  const seed = empty.reduce(fold, true);
  const visited = [0];
  xs.forEach((item: number): void => {
    visited.push(item);
  });
})();
"#
  );
  std::assert_eq!(
    artifact.js(),
    r#"(function () {
  const xs = [2, 1, 3];
  const keep = (item) => item !== 1;
  const mapped = xs.map(keep);
  const filtered = xs.filter(keep);
  const present = (item) => item === undefined === false;
  const found = xs.find(present);
  if (found === undefined) {
    return;
  }
  const first = found;
  const any = xs.some(keep);
  const all = xs.every(keep);
  const fold = (seen, item) => {
    const hit = item === 2;
    return seen || hit;
  };
  const reduced = xs.reduce(fold, false);
  const empty = xs.filter((n) => n === 9);
  const missing = empty.find(present);
  const seed = empty.reduce(fold, true);
  const visited = [0];
  xs.forEach((item) => {
    visited.push(item);
  });
})();
"#
  );
  crate::corpus_typed::emit_typed("array-iteration", module.module())?;
  std::result::Result::Ok(())
}

#[cfg(feature = "dom-core")]
#[test]
fn a_literal_match_widens_the_subject_and_emits_every_variant()
-> std::result::Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: both ShadowRootMode variants bind the same local name in distinct scopes.
  // Justification: even a const narrowed to 'open' must admit every case of its Rust type.
  type Mode = typewright::rust::dom::core::shadow_root_mode::ShadowRootMode;
  let module = script_of(|b| {
    let mode = b.constant("mode", &b.literal(Mode::Open))?;
    b.match_literal(&mode, |arm, value| {
      let number = match value {
        Mode::Closed => 1.0,
        Mode::Open => 2.0,
      };
      arm.constant("result", &arm.number(number))?;
      Ok(())
    })
  })?;
  let artifact = typewright::domain::compile_native::compile_native(module.module());
  let js = "(function () {\n  const mode = 'open';\n  switch ((mode)) {\n    case 'closed': {\n      const result = 1;\n      break;\n    }\n    case 'open': {\n      const result = 2;\n      break;\n    }\n  }\n})();\n";
  std::assert_eq!(artifact.js(), js);
  std::assert_eq!(
    artifact.ts(),
    js.replace("((mode))", "((mode as ShadowRootMode))")
  );
  crate::corpus_typed::emit_typed("typed_match", module.module())?;
  Ok(())
}

#[cfg(feature = "dom-core")]
#[test]
fn a_nested_exhaustive_match_can_return_from_every_arm()
-> std::result::Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: every inner literal returns. The enclosing arm has no break after that switch.
  // Justification: TypeScript recognizes the exhaustive return. JavaScript must also exit on a missed value.
  type Mode = typewright::rust::dom::core::shadow_root_mode::ShadowRootMode;
  let module = script_of(|b| {
    let mode = b.literal(Mode::Open);
    b.match_literal(&mode, |arm, outer| match outer {
      Mode::Closed => arm.bail(),
      Mode::Open => arm.match_literal(&mode, |inner, value| match value {
        Mode::Closed | Mode::Open => inner.bail(),
      }),
    })
  })?;
  let js = "(function () {\n  switch (('open')) {\n    case 'closed': {\n      return;\n    }\n    case 'open': {\n      try {\n        break;\n      } finally {\n        switch (('open')) {\n          case 'closed': {\n            return;\n          }\n          case 'open': {\n            return;\n          }\n        }\n      }\n    }\n  }\n})();\n";
  let artifact = typewright::domain::compile_native::compile_native(module.module());
  std::assert_eq!(artifact.js(), js);
  std::assert_eq!(
    artifact.ts(),
    js.replace("(('open'))", "(('open' as ShadowRootMode))")
  );
  crate::corpus_typed::emit_typed("nested_typed_match", module.module())?;
  Ok(())
}

// The same async program is executed in Boa.
#[path = "../fixtures/typed_async.rs"]
mod typed_async;

#[test]
fn typed_async_projections() -> std::result::Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: both projections preserve adoption, await, the order of calls and the return value.
  // Justification: only the TypeScript has annotations, including a single Promise around the adopted value.
  let module = typed_async::program()?;
  let artifact = typewright::domain::compile_native::compile_native(module.module());
  std::assert_eq!(
    artifact.ts(),
    r#"(function () {
  const pending = (async (): Promise< number> => 7)();
  const adopted = (async (input: Promise< number>): Promise< number> => input)(pending);
  const result = (async (job: Promise< number>): Promise< boolean> => {
    const value = await job;
    return value === 7;
  })(adopted);
  (async (): Promise< void> => {
    await result;
  })();
})();
"#
  );
  std::assert_eq!(
    artifact.js(),
    r#"(function () {
  const pending = (async () => 7)();
  const adopted = (async (input) => input)(pending);
  const result = (async (job) => {
    const value = await job;
    return value === 7;
  })(adopted);
  (async () => {
    await result;
  })();
})();
"#
  );
  let digest = crate::corpus::digest::digest(module.module(), true);
  std::assert!(digest.contains("(asyncvaluearrow (params (bind input (ty promise (ty number)))) (returns (ty promise (ty number))) (name input))"));
  crate::corpus_typed::emit_typed("typed-async", module.module())?;
  Ok(())
}

#[test]
fn typed_async_checks_free_reads() {
  // Test: lose the frame declaring a promise, an argument, a callee or an async closure capture.
  // Justification: every path to an emitted call or await must still name a visible declaration.
  for route in 0..7 {
    let result = script_of(|b| {
      let mut escaped = None;
      b.if_(&b.boolean(true), |child| {
        let inner = child.constant("local", &child.number(7.0))?;
        let read = || (*inner).clone();
        let zero = child.async_arrow(|_| Ok(read()))?;
        let one = child
          .async_arrow1::<typewright::rust::ts_number::TsNumber, _, _>("x", |_, _| Ok(read()))?;
        let job = child.constant("job", &zero.call0())?;
        let value = match route {
          0 => zero.call0(),
          1 => one.call1(&child.number(1.0)),
          2 => {
            let plain = child
              .async_arrow1::<typewright::rust::ts_number::TsNumber, _, _>("x", |ctx, _| {
                Ok(ctx.body().number(1.0))
              })?;
            plain.call1(&inner)
          }
          3 => child
            .async_arrow(|ctx| Ok((*ctx.await_const("v", &job)?).clone()))?
            .call0(),
          4 => child
            .async_arrow(|ctx| {
              let bound = ctx.body().constant("inside", &inner)?;
              Ok((*bound).clone())
            })?
            .call0(),
          6 => {
            let effect = child.async_void_arrow(|ctx| ctx.wait(&job))?;
            let fired = effect.call0();
            child
              .async_arrow(|inner| {
                inner.wait(&fired)?;
                Ok(inner.body().number(0.0))
              })?
              .call0()
          }
          _ => {
            let delayed = child
              .async_arrow1::<typewright::rust::ts_number::TsNumber, _, _>("x", |ctx, _| {
                Ok((*ctx.await_const("v", &job)?).clone())
              })?;
            delayed.call1(&child.number(1.0))
          }
        };
        escaped = Some(value);
        Ok(())
      })?;
      b.run(&escaped.unwrap())
    });
    let name = if matches!(route, 3 | 5 | 6) {
      "job"
    } else {
      "local"
    };
    std::assert_eq!(
      result,
      Err(typewright::error::build_error::BuildError::OutOfScope { ident: name.into() })
    );
  }
}

#[test]
fn unicode_bindings_preserve_spelling_and_scope()
-> std::result::Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: bind and call a typed arrow, mixing checked names and ordinary ASCII.
  // Justification: every handle must read the same UTF-8 bytes as its declaration in both projections.
  type Unicode = typewright::domain::js_literal::unicode_ident::UnicodeIdent;
  let module = script_of(|b| {
    let n = b.constant(&Unicode::new("𐐀_$9")?, &b.number(3.0))?;
    let param: typewright::domain::js_literal::name::Name = Unicode::new("é")?.into();
    let equal = b.arrow1(&param, |_, x| Ok(x.strict_eq(&n)))?;
    b.constant(&Unicode::new("一致")?, &equal.call1(&n))?;
    Ok(())
  })?;
  let artifact = typewright::domain::compile_native::compile_native(module.module());
  std::assert_eq!(
    artifact.ts(),
    "(function () {\n  const 𐐀_$9 = 3;\n  const 一致 = ((é: number): boolean => é === 𐐀_$9)(𐐀_$9);\n})();\n"
  );
  std::assert_eq!(
    artifact.js(),
    "(function () {\n  const 𐐀_$9 = 3;\n  const 一致 = ((é) => é === 𐐀_$9)(𐐀_$9);\n})();\n"
  );
  crate::corpus_typed::emit_typed("typed-unicode-bindings", module.module())?;
  Ok(())
}

#[test]
fn ascii_and_unicode_names_collide_in_one_scope() {
  // Test: collide with an outer binding through each name form, including a different script.
  // Justification: changing representation must never shadow a declaration with the same emitted text.
  type Unicode = typewright::domain::js_literal::unicode_ident::UnicodeIdent;
  for (text, first_checked) in [("outer", true), ("outer", false), ("数", true)] {
    let built = script_of(|b| {
      let name = Unicode::new(text)?;
      if first_checked {
        b.constant(&name, &b.number(0.0))?;
      } else {
        b.constant(text, &b.number(0.0))?;
      }
      b.if_(&b.boolean(true), |inner| {
        if first_checked && text.is_ascii() {
          inner.constant(text, &inner.number(1.0))?;
        } else {
          inner.constant(&name, &inner.number(1.0))?;
        }
        Ok(())
      })
    });
    std::assert_eq!(
      built,
      Err(typewright::error::build_error::BuildError::Redeclared { ident: text.into() })
    );
  }
}

#[test]
fn typed_async_refusals_close_the_body_frame()
-> std::result::Result<(), typewright::error::build_error::BuildError> {
  // Test: preserve a redeclaration error from each async body and reuse its local name afterwards.
  // Justification: a callback failure must close the frame and leave the parent able to continue.
  type N = typewright::rust::ts_number::TsNumber;
  script_of(|b| {
    let duplicate = || typewright::error::build_error::BuildError::Redeclared {
      ident: "local".into(),
    };
    let unary = b.async_arrow1::<N, N, _>("local", |ctx, arg| {
      ctx.body().constant("local", arg)?;
      Ok((**arg).clone())
    });
    std::assert_eq!(unary.err(), Some(duplicate()));
    let zero = b.async_arrow::<N, _>(|ctx| {
      let value = ctx.body().number(1.0);
      ctx.body().constant("local", &value)?;
      ctx.body().constant("local", &value)?;
      Ok(value)
    });
    std::assert_eq!(zero.err(), Some(duplicate()));
    let effect = b.async_void_arrow(|ctx| {
      let value = ctx.body().number(1.0);
      ctx.body().constant("local", &value)?;
      ctx.body().constant("local", &value)?;
      Ok(())
    });
    std::assert_eq!(effect.err(), Some(duplicate()));
    b.constant("local", &b.number(2.0))?;
    Ok(())
  })?;
  Ok(())
}

#[cfg(feature = "dom-webrtc")]
#[test]
fn an_ice_server_without_a_username_can_read_its_optional_member()
-> std::result::Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: build a server with only urls, bind it, then read the optional username.
  // Justification: TypeScript must know the dictionary's optional members when an initializer omits them.
  let module = script_of(|b| {
    let built = typewright::rust::dom::webrtc::rtc_ice_server::RtcIceServer::new(
      &b.string("stun:example.org"),
    )
    .build()?;
    let server = b.constant("server", &built)?;
    let user =
      typewright::rust::dom::webrtc::rtc_ice_server::RtcIceServerMembers::username(&*server)?;
    b.constant("user", &user)?;
    let direct =
      typewright::rust::dom::webrtc::rtc_ice_server::RtcIceServerMembers::username(&built)?;
    b.constant("direct", &direct)?;
    Ok(())
  })?;
  let artifact = typewright::domain::compile_native::compile_native(module.module());
  std::assert_eq!(
    artifact.ts(),
    "(function () {\n  const server = ({ urls: 'stun:example.org' } as RTCIceServer);\n  const user = server.username;\n  const direct = ({ urls: 'stun:example.org' } as RTCIceServer).username;\n})();\n"
  );
  crate::corpus_typed::emit_typed("member_optional_ice_username", module.module())?;
  Ok(())
}

#[test]
fn a_unicode_binding_is_readable_by_the_pinned_typescript() {
  // Test: U+1C89 is an NFC letter outside TypeScript 6.0.3's identifier-start table.
  // Justification: the JavaScript identifier check also admits names to the TypeScript printer.
  let built = script_of(|b| {
    let name = typewright::domain::js_literal::unicode_ident::UnicodeIdent::new("\u{1c89}")?;
    b.constant(&name, &b.number(1.0))?;
    Ok(())
  });
  if let Ok(module) = built {
    let artifact = typewright::domain::compile_native::compile_native(module.module());
    assert!(!artifact.ts().contains('\u{1c89}'), "{}", artifact.ts());
  }
}

#[cfg(feature = "dom-core")]
#[test]
fn a_fresh_literal_enum_array_keeps_its_callback_element_type()
-> std::result::Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: call map directly on the array of one DOM enum member.
  // Justification: a bare literal receiver widens to string[], which rejects the narrower callback.
  type Mode = typewright::rust::dom::core::request_mode::RequestMode;
  let module = script_of(|b| {
    let modes = b.array(&b.literal(Mode::Cors), &[])?;
    let callback = b.arrow1::<Mode, _, _>("mode", |_, mode| Ok((**mode).clone()))?;
    b.constant("modes", &modes.map(&callback)?)?;
    let pred =
      b.arrow1::<Mode, _, _>("mode", |b, mode| Ok(mode.strict_eq(&b.literal(Mode::Cors))))?;
    let maybe = b
      .arrow1::<typewright::rust::or_undefined::OrUndefined<Mode>, _, _>("mode", |_, mode| {
        Ok(mode.is_undefined())
      })?;
    let action = b.void_arrow1::<Mode, _>("mode", |_, _| Ok(()))?;
    let fold = b.arrow2::<Mode, Mode, _, _>(["acc", "item"], |_, _, item| Ok((**item).clone()))?;
    b.run(&modes.filter(&pred)?)?;
    b.run(&modes.some(&pred)?)?;
    b.run(&modes.every(&pred)?)?;
    b.run(&modes.find(&maybe)?)?;
    b.run(&modes.for_each(&action)?)?;
    b.run(&modes.reduce(&fold, &b.literal(Mode::Cors))?)?;
    let bound = b.constant("bound", &modes)?;
    b.run(&bound.map(&callback)?)?;
    let plain = b.array(&b.number(1.0), &[])?;
    let identity =
      b.arrow1::<typewright::rust::ts_number::TsNumber, _, _>("n", |_, n| Ok((**n).clone()))?;
    b.run(&plain.map(&identity)?)?;
    Ok(())
  })?;
  let artifact = typewright::domain::compile_native::compile_native(module.module());
  assert!(
    !artifact.ts().contains("['cors'].map((mode: RequestMode)"),
    "{}",
    artifact.ts()
  );
  for method in [
    "map", "filter", "some", "every", "find", "forEach", "reduce",
  ] {
    assert!(
      artifact
        .ts()
        .contains(&format!("(['cors'] as RequestMode[]).{method}(")),
      "{}",
      artifact.ts()
    );
    assert!(
      artifact.js().contains(&format!("(['cors']).{method}(")),
      "{}",
      artifact.js()
    );
  }
  assert!(artifact.ts().contains("bound.map("), "{}", artifact.ts());
  assert!(artifact.ts().contains("[1].map("), "{}", artifact.ts());
  crate::corpus_typed::emit_typed("fresh-array-combinators", module.module())?;
  Ok(())
}

#[test]
fn audit_const_bytes_reach_the_corpus()
-> std::result::Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: read all three files for a typed numeric const.
  // Justification: the third filename and its contents are part of the compiler recipe's input.
  let module = script_of(|block| {
    block.constant("count", &block.number(7.0))?;
    Ok(())
  })?;
  let audit = crate::corpus::directory().join("audit_number.classic.audit.ts");
  if audit.exists() {
    std::fs::remove_file(&audit)?;
  }
  let (ts, js) = crate::corpus_typed::emit_typed("audit_number", module.module())?;
  let shipped = "(function () {\n  const count = 7;\n})();\n";
  std::assert_eq!(std::fs::read_to_string(&ts)?, shipped);
  std::assert_eq!(std::fs::read_to_string(js)?, shipped);
  std::assert_eq!(
    std::fs::read_to_string(audit)?,
    "(function () {\n  const count: number = 7;\n})();\n"
  );
  Ok(())
}

#[test]
fn audit_environment_and_async_bytes()
-> std::result::Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: pin an audited DOM lookup, worker binding and async callback signatures.
  // Justification: each spelling comes from the Rust environment or return marker.
  for (_, module, env) in a_script_of_each_environment()? {
    let artifact = typewright::domain::compile_for_environment::compile_for_environment(
      module.module(),
      env,
      &typewright::adapters::chromium_scripting::ChromiumScripting,
    )?;
    let expected = match env {
      typewright::domain::environment::target_environment::Environment::Page
      | typewright::domain::environment::target_environment::Environment::ContentScript => {
        r#"(function () {
  const MEDIA: string = '[data-role="media"]';
  const found: Element | null = document.querySelector(MEDIA);
})();
"#
      }
      _ => {
        r#"(function () {
  const ready: boolean = true;
})();
"#
      }
    };
    std::assert_eq!(artifact.audit_ts(), expected);
  }
  std::assert_eq!(
    typewright::domain::compile_native::compile_native(typed_async::program()?.module()).audit_ts(),
    r#"(function () {
  const pending: Promise< number> = (async (): Promise< number> => 7)();
  const adopted: Promise< number> = (async (input: Promise< number>): Promise< number> => input)(pending);
  const result: Promise< boolean> = (async (job: Promise< number>): Promise< boolean> => {
    const value: number = await job;
    return value === 7;
  })(adopted);
  (async (): Promise< void> => {
    await result;
  })();
})();
"#
  );
  Ok(())
}

#[cfg(feature = "dom-webrtc")]
#[test]
fn audit_dictionary_bytes() -> std::result::Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: the generated dictionary's binding carries its interface type.
  // Justification: omitted optional properties still belong to the Rust marker.
  let module = script_of(|b| {
    let server = typewright::rust::dom::webrtc::rtc_ice_server::RtcIceServer::new(
      &b.string("stun:example.org"),
    )
    .build()?;
    b.constant("server", &server)?;
    Ok(())
  })?;
  std::assert_eq!(
    typewright::domain::compile_native::compile_native(module.module()).audit_ts(),
    "(function () {\n  const server: RTCIceServer = ({ urls: 'stun:example.org' } as RTCIceServer);\n})();\n"
  );
  Ok(())
}

#[test]
fn audit_listener_keeps_the_event_key_type()
-> std::result::Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: the click key supplies the callback parameter type.
  // Justification: audit printing must preserve the signature chosen by the listener builder.
  let module = script_of(|b| {
    b.add_event_listener(
      &b.document(),
      typewright::rust::click::Click,
      "event",
      false,
      |_, _| Ok(()),
    )
  })?;
  std::assert_eq!(
    typewright::domain::compile_native::compile_native(module.module()).audit_ts(),
    "(function () {\n  document.addEventListener('click', (event: MouseEvent): void => {}, false);\n})();\n"
  );
  Ok(())
}

#[test]
fn a_typed_layer_pair_carries_the_layer_label_on_one_line()
-> std::result::Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: a typed-layer program written by `corpus_typed::emit_typed` has a `<stem>.layer` marker beside its pair
  // holding exactly `typed` and a newline, and no `.environment` marker.
  // Justification: the label is the input the strict type check (`verify.sh` step 13) selects by, so its file name
  // and its one line are part of the corpus contract; a missing or misspelled label would leave the zero-diagnostic
  // verdict off this stem.
  let module = script_of(|block| {
    block.constant("labelled", &block.boolean(true))?;
    Ok(())
  })?;
  let (typescript, _) = crate::corpus_typed::emit_typed("typed_layer_label", module.module())?;
  std::assert!(typescript.ends_with("typed_layer_label.classic.ts"));
  std::assert_eq!(
    std::fs::read_to_string(typescript.with_extension("layer"))?,
    "typed\n"
  );
  std::assert!(!typescript.with_extension("environment").exists());
  std::result::Result::Ok(())
}

#[test]
fn the_unlabelled_writer_refuses_a_typed_layer_program_and_writes_nothing()
-> std::result::Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: `corpus::emit`, the writer of an unlabelled pair, given a program holding a constant the typed layer
  // declared, refuses it as invalid input, and no file of its name is on disk.
  // Justification: forgetting the label must fail, not write an unlabelled typed-layer pair that the verdict would
  // never select; this is the check's must-fail arm (a model-layer pair passes it in every other corpus test).
  let module = script_of(|block| {
    block.constant("unlabelled", &block.number(1.0))?;
    Ok(())
  })?;
  let extensions = [
    "ts",
    "js",
    "audit.ts",
    "digest",
    "shipped",
    "environment",
    "layer",
  ];
  for extension in extensions {
    let path = crate::corpus::directory().join(["typed_unlabelled.classic.", extension].concat());
    if path.exists() {
      std::fs::remove_file(path)?;
    }
  }
  let refused = crate::corpus::emit("typed_unlabelled", module.module())
    .err()
    .ok_or("a typed-layer program was written without its label")?;
  std::assert_eq!(refused.kind(), std::io::ErrorKind::InvalidInput);
  std::assert!(refused.to_string().contains("corpus_typed::emit_typed"));
  for extension in extensions {
    let path = crate::corpus::directory().join(["typed_unlabelled.classic.", extension].concat());
    std::assert!(!path.exists(), "{}", path.display());
  }
  std::result::Result::Ok(())
}

#[test]
fn a_model_layer_pair_written_under_a_labelled_name_loses_the_layer_label()
-> std::result::Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: a typed-layer program written by `emit_typed` has a `.layer` marker, and a model-layer program (built from
  // the raw model, `TsModule::iife`) written again under the same name by `corpus::emit` has none.
  // Justification: the corpus directory outlives a run, so a label an earlier run wrote would otherwise stay on a pair
  // that the typed layer no longer built, and the verdict would select a model-layer program.
  let typed = script_of(|block| {
    block.constant("relabelled", &block.boolean(false))?;
    Ok(())
  })?;
  let (labelled, _) = crate::corpus_typed::emit_typed("layer_relabelled", typed.module())?;
  std::assert!(labelled.with_extension("layer").is_file());
  let model = typewright::domain::ts_module::module::TsModule::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    std::vec::Vec::new(),
  );
  let (unlabelled, _) = crate::corpus::emit("layer_relabelled", &model)?;
  std::assert_eq!(unlabelled, labelled);
  std::assert!(!unlabelled.with_extension("layer").exists());
  std::result::Result::Ok(())
}

#[test]
fn an_environment_labelled_typed_layer_pair_carries_both_labels()
-> std::result::Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: the worker script written through the audited writer with `corpus_typed::emit_typed` has a `.environment`
  // marker naming `worker` and a `.layer` marker naming `typed`, each on one line.
  // Justification: the two labels answer two questions (which library, and whether the verdict applies), so a
  // typed-layer pair that names its environment must carry both; the audited writer must call the writer it is given.
  let port = typewright::adapters::chromium_scripting::ChromiumScripting;
  let (_, worker, environment) = a_script_of_each_environment()?.swap_remove(3);
  let (typescript, _) = crate::corpus_environment::emit_for_environment(
    "typed_both_labels",
    worker.module(),
    environment,
    &port,
    crate::corpus_typed::emit_typed,
  )?;
  std::assert_eq!(
    std::fs::read_to_string(typescript.with_extension("environment"))?,
    "worker\n"
  );
  std::assert_eq!(
    std::fs::read_to_string(typescript.with_extension("layer"))?,
    "typed\n"
  );
  std::result::Result::Ok(())
}

#[test]
fn a_chosen_value_prints_a_conditional_in_both_projections_and_the_corpus()
-> std::result::Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: a theme compared with `strict_eq` chooses a pressed state and a count; the TypeScript and JavaScript are
  // pinned, the audit projection types each choice as its arms' type, and the pair is a typed-layer corpus stem.
  // Justification: the oracle digests the printed conditional against the model's tree and the pinned compiler checks
  // the audit projection, so a choice is shown to print the conditional the builder made, typed as both arms are.
  let module = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let theme = b.constant("theme", &b.string("dark"))?;
      let dark = theme.strict_eq(&b.string("dark"));
      b.constant(
        "pressed",
        &dark.choose(&b.string("true"), &b.string("false")),
      )?;
      b.constant("count", &dark.choose(&b.number(2.0), &b.number(1.0)))?;
      std::result::Result::Ok(())
    },
  )?;
  let artifact = typewright::domain::compile_native::compile_native(module.module());
  std::assert_eq!(
    artifact.ts(),
    "(function () {\n  const theme = 'dark';\n  const pressed = theme === 'dark' ? 'true' : 'false';\n  const count = theme === 'dark' ? 2 : 1;\n})();\n"
  );
  std::assert_eq!(artifact.js(), artifact.ts());
  let audit = artifact.audit_ts();
  for line in [
    "  const pressed: string = theme === 'dark' ? 'true' : 'false';\n",
    "  const count: number = theme === 'dark' ? 2 : 1;\n",
  ] {
    std::assert!(
      audit.contains(line),
      "the audit projection lacks {line:?}:\n{audit}"
    );
  }
  crate::corpus_typed::emit_typed("typed_choose", module.module())?;
  std::result::Result::Ok(())
}

#[test]
fn the_unlabelled_writer_refuses_a_typed_layer_program_with_no_constant()
-> std::result::Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: `corpus::emit` refuses, as invalid input, a typed-layer program that declares no constant, so its audit
  // projection equals its TypeScript, and no file of its name is on disk.
  // Justification: the audit check alone saw only a program holding a constant the typed layer declared; the flag
  // `Script` sets closes that blind spot, so no typed-layer program reaches the corpus without the label its verdict
  // selects by.
  let module = script_of(|block| {
    block.if_(&block.boolean(true), |_| Ok(()))?;
    Ok(())
  })?;
  let artifact = typewright::domain::compile_native::compile_native(module.module());
  std::assert_eq!(artifact.audit_ts(), artifact.ts());
  let extensions = [
    "ts",
    "js",
    "audit.ts",
    "digest",
    "shipped",
    "environment",
    "layer",
  ];
  for extension in extensions {
    let path = crate::corpus::directory().join(["typed_no_constant.classic.", extension].concat());
    if path.exists() {
      std::fs::remove_file(path)?;
    }
  }
  let refused = crate::corpus::emit("typed_no_constant", module.module())
    .err()
    .ok_or("a typed-layer program with no constant was written without its label")?;
  std::assert_eq!(refused.kind(), std::io::ErrorKind::InvalidInput);
  std::assert!(refused.to_string().contains("corpus_typed::emit_typed"));
  for extension in extensions {
    let path = crate::corpus::directory().join(["typed_no_constant.classic.", extension].concat());
    std::assert!(!path.exists(), "{}", path.display());
  }
  std::result::Result::Ok(())
}

#[test]
fn the_labelled_writer_refuses_a_model_layer_program_and_writes_nothing()
-> std::result::Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: `corpus_typed::emit_typed` refuses, as invalid input, a model-layer program (`TsModule::iife`), and no file
  // of its name is on disk.
  // Justification: the `.layer` label selects the zero-diagnostic verdict, which only a program the typed layer built
  // is owed; labelling a hand-built model program would claim a guarantee no Rust type made.
  let model = typewright::domain::ts_module::module::TsModule::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    std::vec::Vec::new(),
  );
  let extensions = [
    "ts",
    "js",
    "audit.ts",
    "digest",
    "shipped",
    "environment",
    "layer",
  ];
  for extension in extensions {
    let path = crate::corpus::directory().join(["model_labelled.classic.", extension].concat());
    if path.exists() {
      std::fs::remove_file(path)?;
    }
  }
  let refused = crate::corpus_typed::emit_typed("model_labelled", &model)
    .err()
    .ok_or("a model-layer program was written with the typed-layer label")?;
  std::assert_eq!(refused.kind(), std::io::ErrorKind::InvalidInput);
  std::assert!(refused.to_string().contains("corpus::emit"));
  for extension in extensions {
    let path = crate::corpus::directory().join(["model_labelled.classic.", extension].concat());
    std::assert!(!path.exists(), "{}", path.display());
  }
  std::result::Result::Ok(())
}

#[test]
fn the_unlabelled_writer_refuses_a_model_layer_program_holding_a_typed_layer_constant()
-> std::result::Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: a model-layer program (`TsModule::iife`) whose body is the body of a typed-layer program declaring a
  // constant carries no provenance flag, and `corpus::emit` refuses it as invalid input, saying it holds a constant the
  // typed layer declared; no file of its name is on disk.
  // Justification: the flag marks only a module `Script` built, so typed statements copied into a hand-built module
  // reach the writer unflagged; the audit check (its audit projection differs from its TypeScript) must still refuse
  // them, or a typed-layer constant would enter the corpus without the label its verdict selects by.
  let typed = script_of(|block| {
    block.constant("copied", &block.number(1.0))?;
    Ok(())
  })?;
  let model = typewright::domain::ts_module::module::TsModule::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    typed.module().body().to_vec(),
  );
  std::assert!(!model.from_typed_layer());
  let extensions = [
    "ts",
    "js",
    "audit.ts",
    "digest",
    "shipped",
    "environment",
    "layer",
  ];
  for extension in extensions {
    let path =
      crate::corpus::directory().join(["model_copied_constant.classic.", extension].concat());
    if path.exists() {
      std::fs::remove_file(path)?;
    }
  }
  let refused = crate::corpus::emit("model_copied_constant", &model)
    .err()
    .ok_or("a model-layer program holding a typed-layer constant was written without its label")?;
  std::assert_eq!(refused.kind(), std::io::ErrorKind::InvalidInput);
  std::assert!(
    refused
      .to_string()
      .contains("holds a constant the typed layer declared"),
    "{refused}"
  );
  for extension in extensions {
    let path =
      crate::corpus::directory().join(["model_copied_constant.classic.", extension].concat());
    std::assert!(!path.exists(), "{}", path.display());
  }
  std::result::Result::Ok(())
}

#[test]
fn a_joined_string_prints_a_plus_in_both_projections_and_the_corpus()
-> std::result::Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: a greeting joined from a literal and a declared visitor, and a line joined from three strings, print `+` in
  // both projections, the audit projection types each as `string`, and the pair is a typed-layer corpus stem.
  // Justification: the oracle digests the printed join against the model's tree and the pinned compiler checks the
  // audit projection, so a join is shown to print the strings in the order the builder gave, typed `string`.
  let module = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let visitor = b.constant("visitor", &b.string("Ada"))?;
      let greeting = b.constant("greeting", &b.string("Hello, ").concat(&visitor))?;
      b.constant("line", &greeting.concat(&b.string("! ")).concat(&visitor))?;
      std::result::Result::Ok(())
    },
  )?;
  let artifact = typewright::domain::compile_native::compile_native(module.module());
  std::assert_eq!(
    artifact.ts(),
    "(function () {\n  const visitor = 'Ada';\n  const greeting = 'Hello, ' + visitor;\n  const line = greeting + '! ' + visitor;\n})();\n"
  );
  std::assert_eq!(artifact.js(), artifact.ts());
  let audit = artifact.audit_ts();
  for line in [
    "  const greeting: string = 'Hello, ' + visitor;\n",
    "  const line: string = greeting + '! ' + visitor;\n",
  ] {
    std::assert!(
      audit.contains(line),
      "the audit projection lacks {line:?}:\n{audit}"
    );
  }
  crate::corpus_typed::emit_typed("typed_concat", module.module())?;
  std::result::Result::Ok(())
}

#[test]
fn calls_of_two_to_five_arguments_print_each_argument_in_its_place()
-> std::result::Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: `examples::fn_calls` prints `join('a', 'b')`, `three('x', 'y', 'z')`, `four('w', 'x', 'y', 'z')` and
  // `five('v', 'w', 'x', 'y', 'z')`, each callee and every argument in the order given, in both projections, and the
  // pair is a typed-layer corpus stem.
  // Justification: each call is a callee and its arguments in order; an argument dropped, repeated or moved would
  // print another call, and the oracle digests the printed calls against the model's tree.
  let module = typewright::examples::fn_calls::program()?;
  let artifact = typewright::domain::compile_native::compile_native(module.module());
  std::assert_eq!(
    artifact.ts(),
    "declare var report: (a: string, b: string) => void;\n(function () {\n  const join = (head: string, tail: string): string => head + tail;\n  const joined = join('a', 'b');\n  report('two', joined);\n  const three = (first: string, second: string, third: string): void => {\n    report('three', first + second + third);\n  };\n  three('x', 'y', 'z');\n  const four = (first: string, second: string, third: string, fourth: string): void => {\n    report('four', first + second + third + fourth);\n  };\n  four('w', 'x', 'y', 'z');\n  const five = (first: string, second: string, third: string, fourth: string, fifth: string): void => {\n    report('five', first + second + third + fourth + fifth);\n  };\n  five('v', 'w', 'x', 'y', 'z');\n})();\n"
  );
  std::assert_eq!(
    artifact.js(),
    "(function () {\n  const join = (head, tail) => head + tail;\n  const joined = join('a', 'b');\n  report('two', joined);\n  const three = (first, second, third) => {\n    report('three', first + second + third);\n  };\n  three('x', 'y', 'z');\n  const four = (first, second, third, fourth) => {\n    report('four', first + second + third + fourth);\n  };\n  four('w', 'x', 'y', 'z');\n  const five = (first, second, third, fourth, fifth) => {\n    report('five', first + second + third + fourth + fifth);\n  };\n  five('v', 'w', 'x', 'y', 'z');\n})();\n"
  );
  crate::corpus_typed::emit_typed("typed_fn_calls", module.module())?;
  std::result::Result::Ok(())
}

#[test]
fn a_call_of_two_to_five_arguments_keeps_the_reads_of_its_callee_and_every_argument() {
  // Test: for each arity from two to five and each place (the callee, then each argument), a call whose value at that
  // place reads a name declared in an `if` body, kept and run after the body closed, is `OutOfScope` naming it.
  // Justification: the call prints the callee and every argument, so it must carry each one's reads to the statement
  // it reaches; a call that dropped the reads of one place would print a name that statement cannot see.
  type Text = typewright::rust::ts_string::TsString;
  for arity in 2..=5usize {
    for place in 0..=arity {
      let result = script_of(|b| {
        let f2 = b.void_arrow2::<Text, Text, _>(["a", "b"], |_, _, _| Ok(()))?;
        let f2 = b.constant("f2", &f2)?;
        let f3 = b.void_arrow3::<Text, Text, Text, _>(["a", "b", "c"], |_, _, _, _| Ok(()))?;
        let f3 = b.constant("f3", &f3)?;
        let f4 =
          b.void_arrow4::<Text, Text, Text, Text, _>(["a", "b", "c", "d"], |_, _, _, _, _| Ok(()))?;
        let f4 = b.constant("f4", &f4)?;
        let f5 = b.void_arrow5::<Text, Text, Text, Text, Text, _>(
          ["a", "b", "c", "d", "e"],
          |_, _, _, _, _, _| Ok(()),
        )?;
        let f5 = b.constant("f5", &f5)?;
        let mut escaped = None;
        b.if_(&b.boolean(true), |child| {
          let inner = child.constant("inner", &child.string("i"))?;
          let plain = child.string("p");
          let arg = |at: usize| {
            if at == place {
              (*inner).clone()
            } else {
              plain.clone()
            }
          };
          let value = match arity {
            2 => {
              let callee = match place {
                0 => (*child.constant("callee", &f2)?).clone(),
                _ => (*f2).clone(),
              };
              callee.call2(&arg(1), &arg(2))
            }
            3 => {
              let callee = match place {
                0 => (*child.constant("callee", &f3)?).clone(),
                _ => (*f3).clone(),
              };
              callee.call3(&arg(1), &arg(2), &arg(3))
            }
            4 => {
              let callee = match place {
                0 => (*child.constant("callee", &f4)?).clone(),
                _ => (*f4).clone(),
              };
              callee.call4(&arg(1), &arg(2), &arg(3), &arg(4))
            }
            _ => {
              let callee = match place {
                0 => (*child.constant("callee", &f5)?).clone(),
                _ => (*f5).clone(),
              };
              callee.call5(&arg(1), &arg(2), &arg(3), &arg(4), &arg(5))
            }
          };
          escaped = Some(value);
          Ok(())
        })?;
        b.run(&escaped.unwrap())
      });
      let name = if place == 0 { "callee" } else { "inner" };
      std::assert_eq!(
        result,
        Err(typewright::error::build_error::BuildError::OutOfScope { ident: name.into() }),
        "arity {arity}, place {place}"
      );
    }
  }
}

#[test]
fn a_negation_prints_a_bang_and_keeps_a_compound_operand_grouped_in_the_corpus()
-> std::result::Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: `examples::negation` prints `!yes`, `!(yes && no)`, `!(no || yes)` and `!!no` in both projections, and the
  // pair is a typed-layer corpus stem.
  // Justification: `!` binds tighter than `&&` and `||`, so a group dropped from a compound operand would negate only
  // its first operand; the oracle digests the printed negations against the model's tree.
  let module = typewright::examples::negation::program()?;
  let artifact = typewright::domain::compile_native::compile_native(module.module());
  std::assert_eq!(
    artifact.ts(),
    "declare var report: (a: string, b: string) => void;\n(function () {\n  const yes = true;\n  const no = false;\n  report('plain', String(!yes));\n  report('both', String(!(yes && no)));\n  report('either', String(!(no || yes)));\n  report('twice', String(!!no));\n})();\n"
  );
  std::assert_eq!(
    artifact.js(),
    "(function () {\n  const yes = true;\n  const no = false;\n  report('plain', String(!yes));\n  report('both', String(!(yes && no)));\n  report('either', String(!(no || yes)));\n  report('twice', String(!!no));\n})();\n"
  );
  crate::corpus_typed::emit_typed("typed_negation", module.module())?;
  std::result::Result::Ok(())
}

#[test]
fn a_runtime_port_is_an_arrow_parameter_and_a_map_value_spelled_chrome_runtime_port()
-> std::result::Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: `examples::port_map` prints the map annotated `Map< string, chrome.runtime.Port>` and the arrow's parameter
  // annotated `chrome.runtime.Port` in TypeScript, neither in JavaScript; the audit projection types the read-back
  // `held` as `chrome.runtime.Port | undefined`; and the pair is a typed-layer corpus stem.
  // Justification: a port had no spelling, so it could be neither; the annotations are derived from the marker's one
  // qualified name, which `@types/chrome` declares, and the oracle digests them against the model's tree.
  let module = typewright::examples::port_map::program()?;
  let artifact = typewright::domain::compile_native::compile_native(module.module());
  std::assert_eq!(
    artifact.ts(),
    "(function () {\n  const ports: Map< string, chrome.runtime.Port> = new Map();\n  const remember = (port: chrome.runtime.Port): void => {\n    ports.set('popup', port);\n  };\n  remember(chrome.runtime.connect({ name: 'popup' }));\n  const held = ports.get('popup');\n  if (held === undefined) {\n    return;\n  }\n  held.postMessage('ready');\n})();\n"
  );
  std::assert_eq!(
    artifact.js(),
    "(function () {\n  const ports = new Map();\n  const remember = (port) => {\n    ports.set('popup', port);\n  };\n  remember(chrome.runtime.connect({ name: 'popup' }));\n  const held = ports.get('popup');\n  if (held === undefined) {\n    return;\n  }\n  held.postMessage('ready');\n})();\n"
  );
  let audit = artifact.audit_ts();
  std::assert!(
    audit.contains("  const held: chrome.runtime.Port | undefined = ports.get('popup');\n"),
    "{audit}"
  );
  crate::corpus_typed::emit_typed("typed_port_map", module.module())?;
  std::result::Result::Ok(())
}

#[test]
fn a_run_time_key_reads_an_own_json_field_and_a_guard_narrows_it_to_a_boolean()
-> std::result::Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: `examples::toggle_read` prints the stored items' field at the run-time `key` behind the same own-property
  // test `json_field` writes, `null` when it is absent, then `if (typeof raw !== "boolean") { return; }`, in both
  // projections, and the pair is a typed-layer corpus stem.
  // Justification: a key from outside could name `__proto__` or `constructor`, so the read must take only an own
  // property, and the guard must return on anything that is not a boolean; the oracle digests both.
  let module = typewright::examples::toggle_read::program("stc.toggle.", "https://a.test")?;
  let artifact = typewright::domain::compile_native::compile_native(module.module());
  std::assert_eq!(
    artifact.ts(),
    "declare var report: (a: string, b: string) => void;\n(function () {\n  const origin = \"https://a.test\";\n  const key = \"stc.toggle.\" + origin;\n  (chrome.storage.local.get([key]) as Promise< unknown>).then((items: unknown): void => {\n    const raw = ((typeof items === \"object\" && items !== null && Object.prototype.hasOwnProperty.call(items, key) ? Reflect.get(items, key) : null) as unknown);\n    report(\"seen\", JSON.stringify(raw));\n    if (typeof raw !== \"boolean\") {\n      return;\n    }\n    report(\"enabled\", String(raw));\n  });\n})();\n"
  );
  std::assert_eq!(
    artifact.js(),
    "(function () {\n  const origin = \"https://a.test\";\n  const key = \"stc.toggle.\" + origin;\n  (chrome.storage.local.get([key])).then((items) => {\n    const raw = ((typeof items === \"object\" && items !== null && Object.prototype.hasOwnProperty.call(items, key) ? Reflect.get(items, key) : null));\n    report(\"seen\", JSON.stringify(raw));\n    if (typeof raw !== \"boolean\") {\n      return;\n    }\n    report(\"enabled\", String(raw));\n  });\n})();\n"
  );
  crate::corpus_typed::emit_typed("typed_toggle_read", module.module())?;
  std::result::Result::Ok(())
}

#[test]
fn a_run_time_key_read_and_a_boolean_guard_keep_and_check_their_reads() {
  // Test: a read of an own field whose JSON value (place 0) or key (place 1) is declared in an `if` body, kept and
  // declared after the body closed, is `OutOfScope` naming it; a read given a value (place 2) or a key (place 3) from a
  // closed body, and a boolean guard of a value from one (place 4), are refused at once, naming it.
  // Justification: the read prints the value and the key, so it carries both reads to every statement it reaches; and a
  // read or a guard of a name no longer in scope must be refused where it is asked for, not printed.
  type Json = typewright::rust::json_value::JsonValue;
  type Text = typewright::rust::ts_string::TsString;
  for place in 0..5 {
    let mut refused = None;
    let result = script_of(|b| {
      let text = b.string("{}");
      let parsed = b.json_parse(&text)?;
      let data = b.constant("data", &parsed)?;
      let name = b.constant("name", &b.string("k"))?;
      let mut kept_read = None;
      let mut kept_value: Option<typewright::rust::var::Var<'_, Json>> = None;
      let mut kept_key: Option<typewright::rust::var::Var<'_, Text>> = None;
      b.if_(&b.boolean(true), |child| {
        let text = child.string("{}");
        let parsed = child.json_parse(&text)?;
        match place {
          0 => {
            let inner = child.constant("inner", &parsed)?;
            kept_read = Some(child.json_field_at(&inner, &name)?);
          }
          1 => {
            let inner = child.constant("inner", &child.string("k"))?;
            kept_read = Some(child.json_field_at(&data, &inner)?);
          }
          3 => kept_key = Some(child.constant("inner", &child.string("k"))?),
          _ => kept_value = Some(child.constant("inner", &parsed)?),
        }
        Ok(())
      })?;
      match place {
        0 | 1 => {
          b.constant("read", &kept_read.unwrap())?;
        }
        2 => refused = b.json_field_at(&kept_value.unwrap(), &name).err(),
        3 => refused = b.json_field_at(&data, &kept_key.unwrap()).err(),
        _ => refused = b.guard_boolean(&kept_value.unwrap()).err(),
      }
      Ok(())
    });
    let out_of_scope = typewright::error::build_error::BuildError::OutOfScope {
      ident: "inner".into(),
    };
    match place {
      0 | 1 => std::assert_eq!(result.err(), Some(out_of_scope), "place {place}"),
      _ => std::assert_eq!(refused, Some(out_of_scope), "place {place}"),
    }
  }
}

typewright::record_keys! {
  /// The key set of a keyed record of one key, `a`.
  enum Single {
    /// `a`.
    A = "a",
  }
}

typewright::record_keys! {
  /// The key set of a keyed record of two keys, `a` and `b`.
  enum Pair {
    /// `a`.
    A = "a",
    /// `b`.
    B = "b",
  }
}

#[test]
fn a_map_entry_deleted_by_a_run_time_key_is_emitted_for_the_oracle()
-> std::result::Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: a script that declares a map of numbers, sets it at a declared key and then deletes that key, holding the
  // answer, is emitted to the corpus as `typed_map_delete`, and the pair on disk is the artifact's two projections.
  // Justification: the oracle reads this pair with oxc and compares its digest with the model's, and the strict check
  // compiles it, so `delete`'s call and its `boolean` are checked by a parser and a compiler that are not ours.
  let program = script_of(|b| {
    let scores = b.map::<typewright::rust::ts_number::TsNumber>("scores")?;
    let a = b.string("a");
    let key = b.constant("key", &a)?;
    let one = b.number(1.0);
    b.run(&scores.set(&key, &one)?)?;
    let removed = scores.delete(&key)?;
    b.constant("removed", &removed)?;
    std::result::Result::Ok(())
  })?;
  let artifact = typewright::domain::compile_native::compile_native(program.module());
  let (typescript, javascript) =
    crate::corpus_typed::emit_typed("typed_map_delete", program.module())?;
  std::assert_eq!(std::fs::read_to_string(typescript)?, artifact.ts());
  std::assert_eq!(std::fs::read_to_string(javascript)?, artifact.js());
  std::assert!(
    artifact
      .js()
      .contains("const removed = scores.delete(key);")
  );
  std::result::Result::Ok(())
}

#[test]
fn a_weak_set_of_ports_is_emitted_for_the_oracle()
-> std::result::Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: a script that declares a weak set of ports, opens a port, adds it, asks about it and deletes it is emitted
  // to the corpus as `typed_weak_set`, and the pair on disk is the artifact's two projections.
  // Justification: `RuntimePort` is a `WeakKey` by an impl written by hand, so this pair is its proof: the strict check
  // compiles `WeakSet<chrome.runtime.Port>` against `@types/chrome` and the ES2022 lib's `WeakSet<T extends WeakKey>`,
  // and the oracle reads the three calls with a parser that is not ours.
  let program = script_of(|b| {
    let ports = b.weak_set_of::<typewright::rust::runtime_port::RuntimePort>("ports")?;
    let name = b.string("p");
    let opened = b.runtime_connect(&name)?;
    let port = b.constant("port", &opened)?;
    b.run(&ports.add(&port)?)?;
    let known = ports.has(&port)?;
    b.constant("known", &known)?;
    let removed = ports.delete(&port)?;
    b.constant("removed", &removed)?;
    std::result::Result::Ok(())
  })?;
  let artifact = typewright::domain::compile_native::compile_native(program.module());
  let (typescript, javascript) =
    crate::corpus_typed::emit_typed("typed_weak_set", program.module())?;
  std::assert_eq!(std::fs::read_to_string(typescript)?, artifact.ts());
  std::assert_eq!(std::fs::read_to_string(javascript)?, artifact.js());
  std::assert!(artifact.js().contains("const ports = new WeakSet();"));
  std::result::Result::Ok(())
}
