//! The generated members of lib.dom.d.ts (TW-7 (c)-2): a member trait's read, write and calls print the member
//! they name, and a type two owners offer one name on gets an inherent method that settles which one is meant.
//! (c)-3: an argument is any value `Assignable` to its parameter, a subtype or a non-null value where `T | null` is
//! wanted. (c)-4: a hand type reaches the traits of its generated lib ancestors and passes where one is wanted.
//! FnN: a member that takes or returns a function takes a typed arrow of its exact type. Dictionaries: a dictionary a
//! member returns is read through its read trait and its ancestors', an optional member as `T | undefined`; and a
//! dictionary's builder makes one, printed as an object literal in declaration order whatever order it was set in.
//! Literal enums: a string-literal type is a Rust enum whose variant prints its literal, read, compared, passed
//! where a string is wanted, and set in a dictionary; and a `const` holding a dictionary or an array that holds one is
//! annotated, so TypeScript does not widen it.
//! Constants: a constant is read by name, from its owner's class or from a value whose type extends the owner.
//! Optional and rest arguments: an optional argument is `&value` or `None`, `undefined` holding the place of one left
//! out before a later one, and a rest argument a slice. Index reads: `[index: number]: T` is `index(&i)`, read as
//! `T | undefined`.
//! Promise: a member that gives a promise is read, and its `then` takes a handler of the promise's value. Class reads:
//! a class's statics are read and called off `Block::class_of`. Globals: a global is a `Block` method that asks
//! `Has<Dom>` unless every place has it, and a worker's script reaches the ones it has.
//! EventIn/listen: `listen` takes any target lib.dom.d.ts keys by an event map, and its handler's event is the
//! one that map delivers for the key. TagKey: `createElement` makes the element of its map's tag, and a lookup finds
//! the element of the first map that declares its tag, or null. Arrays: a member typed `T[]` is a `TsArray<T>` and one
//! typed `ReadonlyArray<T>` a `TsReadonlyArray<T>`, each read by index, and an array of exactly `T` passes where a
//! readonly one is wanted.
//!
//! The member traits exist only with their area's feature on, so this module is gated on `dom-all` and runs on
//! the `--all-features` leg of `scripts/verify.sh`. Each member is called by its trait's full path, as this
//! repository calls them; the prelude is for consumers. The pinned text was read against the program it should
//! print before it was pinned, not blessed from the output.
//!
//! Revision History
//! - 2026-11-21T22:51:49Z @AI(typewright-v1 TW-7 (c)-2, on the owner's rulings "Traits + prelude", "Exclude them too" and "Generated pub use file"): NEW.
//! - 2026-11-22T01:03:12Z @AI(typewright-v1 TW-7 (c)-3, the plan's "`Assignable` and `T <: T|null`" mechanism): the argument rule's test, appended LAST.
//! - 2026-11-22T02:01:21Z @AI(typewright-v1 TW-7 (c)-4, the hand markers' generated ancestors): the hand `Element`'s test, appended LAST.
//! - 2026-11-22T22:30:59Z @AI(typewright-v1 TW-7 (c) FnN, on the owner's rulings "Exact type only", "Fn1 through Fn5 now", "Void returns only" and "Map structurally"): the function members' tests, appended LAST, each writing its program to the oracle's corpus (`mod corpus`, with `dom-all`).
//! - 2026-11-23T00:12:16Z @AI(typewright-v1 TW-7 (c)-2..(c)-4, the plan's "oracle pins for each"): the four earlier member tests also write their programs to the oracle's corpus (`member_traits`, `member_shared`, `member_assignable`, `member_hand`), as the FnN tests do; no expected text changes.
//! - 2026-11-23T00:58:46Z @AI(typewright-v1 TW-7 (c) dictionaries, on the owner's rulings "Read trait" and "Extends edges"): the returned dictionary's test, appended LAST.
//! - 2026-11-23T07:01:26Z @AI(typewright-v1 TW-7 (c) dictionaries, piece 2, on the owner's ruling "Plan's builder"): the builder's two tests, appended LAST, writing `member_builder` and `member_builder_order` to the oracle's corpus.
//! - 2026-11-23T14:37:56Z @AI(typewright-v1 TW-7 (c) literal enums, on the owner's rulings "Enum is the marker" and "N prefix, Empty"): the literal types' test, appended LAST, writing `member_literal` to the oracle's corpus.
//! - 2026-11-23T17:59:38Z @AI(typewright-v1 TW-7 (c) literal enums, on the owner's ruling "Annotate the const"): the annotated `const`s' test, appended LAST, writing `member_literal_const` to the oracle's corpus.
//! - 2026-11-24T16:08:33Z @AI(typewright-v1 TW-7 (c) constants, on the owner's rulings "Read by name" and "Upper-case it"): the constants' test, appended LAST, writing `member_constants` to the oracle's corpus.
//! - 2026-11-25T03:53:57Z @AI(typewright-v1 TW-7 (c) optional and rest arguments and index reads, on the owner's rulings "Given or None", "Exact rest slice" and "Plain Ex, like TsArray"): the optional, rest and index tests, appended LAST, writing `member_optional`, `member_rest` and `member_index` to the oracle's corpus.
//! - 2026-11-25T16:58:35Z @AI(typewright-v1 TW-7 (c) Promise spelling and `then`, class reads and gated globals): the promise, class read and global tests, appended LAST, writing `member_promise`, `member_promise_call`, `member_class_reads`, `member_globals` and (labelled `worker`) `member_globals_worker` to the oracle's corpus.
//! - 2026-11-25T20:09:15Z @AI(typewright-v1 TW-7 (c) EventIn/listen, on the owner's rulings "Two new traits", "Block::listen + ListenTarget", "capture: bool now", "Checked ledger" and "Skip them"): the listen test, appended LAST, writing `member_listen` to the oracle's corpus.
//! - 2026-11-25T20:09:15Z @AI(typewright-v1 TW-7 (c) TagKey, on the owner's rulings "`TagIn<M>` + first-wins TagKey", "Checked ledger" and "Required-parameter shapes"): the tag keys' test, appended LAST, writing `member_tags` to the oracle's corpus.
//! - 2026-11-26T15:47:32Z @AI(typewright-v1 TW-7 arrays, on the owner's rulings "New TsReadonlyArray<T>", "Exact element only" and "Refuse for now"): the array members' test, appended LAST, writing `member_arrays` to the oracle's corpus.
//! - 2026-11-27T23:50:33Z @AI(typewright-v1 SPD-4, on the owner's ruling "Root tests into one binary"): moved from `tests/dom_members.rs` into the one suite (`tests/suite/main.rs`) as a module; the dependency markers are in `main.rs` once, the `mod` lines of the shared corpus modules are gone (`main.rs` declares each once) and each call names its module by path (`crate::corpus`, `crate::corpus_environment`); no test body or expected value changes otherwise. The per-item feature gates are gone: `main.rs` gates the module.
//! - 2026-11-28T22:15:57Z @AI(typewright-v1 TW-7 unions, on the owner's ruling "All of §2, arrays first (Recommended)"): pin both ICE server URL arguments and their shared annotation in the oracle corpus.
//! - 2026-11-29T02:58:35Z @AI(typewright-v1 TW-7 general unions, on the owner's ruling "Structural name (Recommended)"): pin the primitive, dictionary and CSS union calls and their annotations.
//! - 2026-11-29T17:34:38Z @AI(typewright-v1 FD, on the owner's ruling "as D at construction (Recommended)"): re-pin dictionary expressions with their lib type at construction.
//! - 2026-11-29T18:17:35Z @AI(typewright-v1 TW-7 string or URL, on the owner's ruling "Structural name (Recommended)"): pin URL parsing and the beacon destination in the corpus.
//! - 2026-11-29T19:27:07Z @AI(typewright-v1 TW-7 collections, on the owner's ruling "One tree, checked"): pin collection method calls and scope checks.
//! - 2026-11-29T20:12:32Z @AI(typewright-v1 TW-7 string or Algorithm, on the owner's ruling "Structural name (Recommended)"): pin the four hash dictionaries and the page certificate call.
//! - 2026-11-29T20:13:25Z @AI(typewright-v1 TW-7 overloads, on the owner's ruling "Supplied JS arguments (Recommended)"): pin calls through both branches and their exact result types.
//! - 2026-11-29T21:43:31Z @AI(typewright-v1 TW-7 string or URLPatternInit, on the owner's ruling "Structural name (Recommended)"): pin `URLPattern.test` with both input arms and a base in the corpus, appended LAST.
//! - 2026-11-29T21:47:31Z @AI(typewright-v1 the typed-layer label, on the owner's ruling "Typed-layer stems (Recommended)"): every member pair is built through the typed layer and written by `corpus_typed::emit_typed` (the worker pair passes it to the audited writer), so each carries the `.layer` label. No expected value changes.
//! - 2026-11-29T21:57:46Z @AI(typewright-v1 TW-7 overloads slice 2, on the owner's ruling "Checked args to Block::construct (Recommended)"): the constructors' test, appended LAST, writing `member_constructors` to the oracle's corpus.
//! - 2026-11-30T01:20:47Z @AI(typewright-v1 take-in of TW-7 string or URLPatternInit and overloads slice 2, on the owner's ruling "Typed-layer stems (Recommended)"): the two new corpus pins, `member_url_pattern_input` and `member_constructors`, are written through `corpus_typed::emit_typed`, as every typed-layer pin is.
//! - 2026-11-30T01:30:12Z @AI(typewright-v1 take-in of TW-7 string or URLPatternInit and overloads slice 2, on the owner's ruling "Stable type suffix each (Recommended)"): pin the four `URLPattern` constructors its mapped input opened, both width-two ties by their labels; the test, appended LAST.
//! - 2026-12-01T01:56:23Z @AI(typewright-v1 tour gap G3, on the owner's ruling "Typed text door (Recommended)"): the typed text door's program (`tests/fixtures/plain_text.rs`), pinned byte for byte with its audit projection and written to the oracle's corpus as `typed_text_door`; the fixture module and the test, appended LAST.
//! - 2026-12-03T20:38:38Z @AI(typewright-v1 tour gap G3, on the owner's rulings "Type Range now" and "Typed content model (Recommended)"): the typed range's program (`tests/fixtures/text_range.rs`), pinned byte for byte with its audit projection and written to the oracle's corpus as `typed_text_range`; the fixture module and the test, appended LAST.
//! - 2026-12-03T20:38:38Z @AI(typewright-v1 G3, on the owner's ruling "Typed content model (Recommended)"): Integrate content-model checks.
//! - 2026-12-03T20:33:56Z @AI(typewright-v1 G8, on the owner's ruling "Refuse an all-null array (Recommended)"): Check the numeric guard and array construction contract.
//! - 2026-12-03T23:20:03Z @AI(typewright-v1 02, on the owner's ruling "Check before insert (Recommended)"): Pin the guard and emit the two-insert program.
//! - 2026-12-05T02:28:42Z @AI(typewright-v1 14-stc-consumer, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"; and "Typed content model (Recommended)"): the content-model door `insert_before`'s program (`tests/fixtures/insert_before.rs`), pinned byte for byte and written to the oracle's corpus as `typed_insert_before`; the fixture module and the test, appended LAST.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-24T17:58:30Z @AI(typewright-v1 0.2.0 Phase D door, on the owner's ruling "Opaque output (Recommended)"): a `Script` constructor returns a `Program`, so this file reads one (a test that still needs the body model reads it through the transitional `module()`).
//! - 2026-12-30T16:02:33Z @AI(typewright-v1 0.2.0 Phase D step (b), .hidden, on the owner's ruling "Generated, with duration (Recommended)"): `hidden_is_written_as_a_boolean`, appended last: the narrowed write of `hidden`, in the corpus as `typed_hidden`.

/// The member trait program's TypeScript projection, byte for byte.
const MEMBERS_TS: &str = r#"(function () {
  document.addEventListener('click', (event: MouseEvent): void => {
    const target = event.target;
    if (!(target instanceof HTMLDivElement)) {
      return;
    }
    const name = target.className;
    target.id = 'main';
    const bare = target.hasAttributes();
    const titled = target.hasAttribute('title');
  }, true);
})();
"#;

/// The argument rule's program, byte for byte.
const ASSIGNABLE_TS: &str = r#"(function () {
  document.addEventListener('click', (event: MouseEvent): void => {
    const target = event.target;
    if (!(target instanceof HTMLDivElement)) {
      return;
    }
    const sent = target.dispatchEvent(event);
    const same = target.isEqualNode(target);
    const shadow = target.shadowRoot;
    const again = target.isEqualNode(shadow);
  }, true);
})();
"#;

/// The shared method program's TypeScript projection, byte for byte.
const SHARED_TS: &str = r#"(function () {
  document.addEventListener('click', (event: MouseEvent): void => {
    const target = event.target;
    if (!(target instanceof SVGPathElement)) {
      return;
    }
    const length = target.getTotalLength();
  }, true);
})();
"#;

#[test]
fn a_member_traits_read_write_and_calls_print_the_members_they_name()
-> std::result::Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: on a click target narrowed to the generated `HtmlDivElement`, `ElementMembers` (the trait of the hand
  // `Element`, reached through `Extends<Element>`) reads `className`, writes `id`, and calls `hasAttributes()` with
  // no argument and `hasAttribute('title')` with one, each printing the member it names. A full-path call takes the
  // `Ex` the narrowed `Var` derefs to (`&*div`); a method call derefs it itself.
  // Justification: a generated member is one primitive call; if its DOM name, its access or its argument list were
  // wrong, the program would compile and print a different script.
  let module = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let document = b.document();
      b.add_event_listener(
        &document,
        typewright::rust::click::Click,
        "event",
        true,
        |h, event| {
          let raw = event.target()?;
          let target = h.constant("target", &raw)?;
          let div = h
            .guard_instance_of::<_, typewright::rust::dom::html::html_div_element::HtmlDivElement>(
              &target,
            )?;
          let name = typewright::rust::dom::core::element::ElementMembers::class_name(&*div)?;
          h.constant("name", &name)?;
          let main = h.string("main");
          typewright::rust::dom::core::element::ElementMembers::set_id(&*div, h, &main)?;
          let bare = typewright::rust::dom::core::element::ElementMembers::has_attributes(&*div)?;
          h.constant("bare", &bare)?;
          let title = h.string("title");
          let titled =
            typewright::rust::dom::core::element::ElementMembers::has_attribute(&*div, &title)?;
          h.constant("titled", &titled)?;
          std::result::Result::Ok(())
        },
      )
    },
  )?;
  let artifact = typewright::domain::compile_native::compile_native(module.module());
  std::assert_eq!(artifact.ts(), MEMBERS_TS);
  let (typescript, javascript) = crate::corpus_typed::emit_typed("member_traits", module.module())?;
  std::assert_eq!(std::fs::read_to_string(typescript)?, artifact.ts());
  std::assert_eq!(std::fs::read_to_string(javascript)?, artifact.js());
  std::result::Result::Ok(())
}

#[test]
fn a_name_two_owners_offer_is_an_inherent_method_of_the_type_that_reaches_both()
-> std::result::Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: `SVGPathElement` and `SVGGeometryElement` both declare `getTotalLength`, so a narrowed `SvgPathElement`
  // calls it as a plain method (no trait in scope) and prints `target.getTotalLength()`.
  // Justification: with both traits in scope through the prelude, the method call would be ambiguous; the inherent
  // method is what settles it, and it must print the same member either trait does.
  let module = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let document = b.document();
      b.add_event_listener(
        &document,
        typewright::rust::click::Click,
        "event",
        true,
        |h, event| {
          let raw = event.target()?;
          let target = h.constant("target", &raw)?;
          let path = h
            .guard_instance_of::<_, typewright::rust::dom::svg::svg_path_element::SvgPathElement>(
              &target,
            )?;
          let length = path.get_total_length()?;
          h.constant("length", &length)?;
          std::result::Result::Ok(())
        },
      )
    },
  )?;
  let artifact = typewright::domain::compile_native::compile_native(module.module());
  std::assert_eq!(artifact.ts(), SHARED_TS);
  let (typescript, javascript) = crate::corpus_typed::emit_typed("member_shared", module.module())?;
  std::assert_eq!(std::fs::read_to_string(typescript)?, artifact.ts());
  std::assert_eq!(std::fs::read_to_string(javascript)?, artifact.js());
  std::result::Result::Ok(())
}

#[test]
fn an_argument_is_any_value_assignable_to_its_parameter()
-> std::result::Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: `dispatchEvent(event: Event)` takes the click's `MouseEvent`; `isEqualNode(otherNode: Node | null)` takes
  // the non-null `HTMLDivElement` and the `ShadowRoot | null` its `shadowRoot` reads; each prints the argument as
  // written.
  // Justification: these are the three rules `Assignable` adds (a subtype, `T <: T | null`, and a nullable subtype
  // for a nullable ancestor); without them each call would need a cast TypeScript does not.
  let module = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let document = b.document();
      b.add_event_listener(
        &document,
        typewright::rust::click::Click,
        "event",
        true,
        |h, event| {
          let raw = event.target()?;
          let target = h.constant("target", &raw)?;
          let div = h
            .guard_instance_of::<_, typewright::rust::dom::html::html_div_element::HtmlDivElement>(
              &target,
            )?;
          let sent = typewright::rust::dom::core::event_target::EventTargetMembers::dispatch_event(
            &*div, &**event,
          )?;
          h.constant("sent", &sent)?;
          let same = typewright::rust::dom::core::node::NodeMembers::is_equal_node(&*div, &*div)?;
          h.constant("same", &same)?;
          let read = typewright::rust::dom::core::element::ElementMembers::shadow_root(&*div)?;
          let shadow = h.constant("shadow", &read)?;
          let again =
            typewright::rust::dom::core::node::NodeMembers::is_equal_node(&*div, &*shadow)?;
          h.constant("again", &again)?;
          std::result::Result::Ok(())
        },
      )
    },
  )?;
  let artifact = typewright::domain::compile_native::compile_native(module.module());
  std::assert_eq!(artifact.ts(), ASSIGNABLE_TS);
  let (typescript, javascript) =
    crate::corpus_typed::emit_typed("member_assignable", module.module())?;
  std::assert_eq!(std::fs::read_to_string(typescript)?, artifact.ts());
  std::assert_eq!(std::fs::read_to_string(javascript)?, artifact.js());
  std::result::Result::Ok(())
}

/// The hand `Element`'s program, byte for byte.
const HAND_TS: &str = r#"(function () {
  document.addEventListener('click', (event: MouseEvent): void => {
    const target = event.target;
    if (!(target instanceof Element)) {
      return;
    }
    const name = target.nodeName;
    const found = document.querySelector('p');
    const again = target.isEqualNode(found);
  }, true);
})();
"#;

#[test]
fn a_hand_type_reaches_its_generated_ancestors_and_passes_where_one_is_wanted()
-> std::result::Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: on a click target narrowed to the hand `Element`, `NodeMembers` (the trait of the generated `Node`) reads
  // `nodeName`, and `isEqualNode(otherNode: Node | null)` takes the `Element | null` the hand `querySelector`
  // returns; each prints the member and the argument as written.
  // Justification: `Element` is written by hand, so its `Extends<Node>` is generated beside its members; without it a
  // hand value would reach no generated ancestor's trait and pass nowhere a `Node` is wanted, as TypeScript lets it.
  let module = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let document = b.document();
      b.add_event_listener(
        &document,
        typewright::rust::click::Click,
        "event",
        true,
        |h, event| {
          let raw = event.target()?;
          let target = h.constant("target", &raw)?;
          let element = h.guard_instance_of::<_, typewright::rust::element::Element>(&target)?;
          let read = typewright::rust::dom::core::node::NodeMembers::node_name(&*element)?;
          h.constant("name", &read)?;
          let selector = h.string("p");
          let lookup = h.document().query_selector(&selector)?;
          let found = h.constant("found", &lookup)?;
          let again =
            typewright::rust::dom::core::node::NodeMembers::is_equal_node(&*element, &*found)?;
          h.constant("again", &again)?;
          std::result::Result::Ok(())
        },
      )
    },
  )?;
  let artifact = typewright::domain::compile_native::compile_native(module.module());
  std::assert_eq!(artifact.ts(), HAND_TS);
  let (typescript, javascript) = crate::corpus_typed::emit_typed("member_hand", module.module())?;
  std::assert_eq!(std::fs::read_to_string(typescript)?, artifact.ts());
  std::assert_eq!(std::fs::read_to_string(javascript)?, artifact.js());
  std::result::Result::Ok(())
}

/// The handler property's program, byte for byte.
const HANDLER_TS: &str = r#"(function () {
  document.addEventListener('click', (event: MouseEvent): void => {
    const target = event.target;
    if (!(target instanceof HTMLDivElement)) {
      return;
    }
    const old = target.onclick;
    target.onclick = (ev: PointerEvent): void => {
      const kind = ev.pointerType;
    };
  }, true);
})();
"#;

#[test]
fn a_handler_property_is_read_and_written_with_a_typed_arrow()
-> std::result::Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: on a click target narrowed to the generated `HtmlDivElement`, `GlobalEventHandlersMembers` reads
  // `onclick` and writes it with a `void_arrow1` over `PointerEvent`, whose body reads the event's `pointerType`; the
  // arrow prints annotated and `void`, as the assignment's value.
  // Justification: `onclick` is `((this: GlobalEventHandlers, ev: PointerEvent) => any) | null`; with `this:`
  // dropped and `any` narrowed to `void` it is `Nullable<Fn1<PointerEvent, TsVoid>>`, and a non-null arrow of exactly
  // that type is what the write takes.
  let module = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let document = b.document();
      b.add_event_listener(
        &document,
        typewright::rust::click::Click,
        "event",
        true,
        |h, event| {
          let raw = event.target()?;
          let target = h.constant("target", &raw)?;
          let div = h
            .guard_instance_of::<_, typewright::rust::dom::html::html_div_element::HtmlDivElement>(
              &target,
            )?;
          let read =
            typewright::rust::dom::core::global_event_handlers::GlobalEventHandlersMembers::onclick(
              &*div,
            )?;
          h.constant("old", &read)?;
          let handler = h
            .void_arrow1::<typewright::rust::dom::ui_events::pointer_event::PointerEvent, _>(
              "ev",
              |inner, ev| {
                let kind =
                  typewright::rust::dom::ui_events::pointer_event::PointerEventMembers::pointer_type(
                    &**ev,
                  )?;
                inner.constant("kind", &kind)?;
                std::result::Result::Ok(())
              },
            )?;
          typewright::rust::dom::core::global_event_handlers::GlobalEventHandlersMembers::set_onclick(
            &*div, h, &handler,
          )?;
          std::result::Result::Ok(())
        },
      )
    },
  )?;
  let artifact = typewright::domain::compile_native::compile_native(module.module());
  std::assert_eq!(artifact.ts(), HANDLER_TS);
  let (typescript, javascript) =
    crate::corpus_typed::emit_typed("member_handler", module.module())?;
  std::assert_eq!(std::fs::read_to_string(typescript)?, artifact.ts());
  std::assert_eq!(std::fs::read_to_string(javascript)?, artifact.js());
  std::result::Result::Ok(())
}

/// The callback parameter's program, byte for byte.
const CALLBACK_TS: &str = r#"(function () {
  document.addEventListener('click', (event: MouseEvent): void => {
    const target = event.target;
    if (!(target instanceof Window)) {
      return;
    }
    const frame = target.requestAnimationFrame((time: number): void => {
      const now = time;
    });
  }, true);
})();
"#;

#[test]
fn a_callback_parameter_takes_an_arrow_of_its_call_signature()
-> std::result::Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: on a click target narrowed to the generated `Window`, `AnimationFrameProviderMembers` calls
  // `requestAnimationFrame` with a `void_arrow1` over `TsNumber`, whose body reads its parameter; the arrow prints as
  // the call's argument.
  // Justification: the parameter is the callback interface `FrameRequestCallback`, `(time: DOMHighResTimeStamp):
  // void`; mapped structurally it is `Fn1<TsNumber, TsVoid>`, so any arrow of that shape passes, as in TypeScript.
  let module = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let document = b.document();
      b.add_event_listener(
        &document,
        typewright::rust::click::Click,
        "event",
        true,
        |h, event| {
          let raw = event.target()?;
          let target = h.constant("target", &raw)?;
          let window = h.guard_instance_of::<_, typewright::rust::dom::window::Window>(&target)?;
          let tick = h.void_arrow1::<typewright::rust::ts_number::TsNumber, _>(
            "time",
            |inner, time| {
              inner.constant("now", time)?;
              std::result::Result::Ok(())
            },
          )?;
          let frame = typewright::rust::dom::core::animation_frame_provider::AnimationFrameProviderMembers::request_animation_frame(
            &*window, &tick,
          )?;
          h.constant("frame", &frame)?;
          std::result::Result::Ok(())
        },
      )
    },
  )?;
  let artifact = typewright::domain::compile_native::compile_native(module.module());
  std::assert_eq!(artifact.ts(), CALLBACK_TS);
  let (typescript, javascript) =
    crate::corpus_typed::emit_typed("member_callback", module.module())?;
  std::assert_eq!(std::fs::read_to_string(typescript)?, artifact.ts());
  std::assert_eq!(std::fs::read_to_string(javascript)?, artifact.js());
  std::result::Result::Ok(())
}

/// The returned dictionary's program, byte for byte.
const DICTIONARY_TS: &str = r#"(function () {
  document.addEventListener('click', (event: MouseEvent): void => {
    const target = event.target;
    if (!(target instanceof Animation)) {
      return;
    }
    const effect = target.effect;
    if (effect === null) {
      return;
    }
    const timing = effect.getComputedTiming();
    const delay = timing.delay;
    if (delay === undefined) {
      return;
    }
    const wait = delay;
  }, true);
})();
"#;

#[test]
fn a_returned_dictionary_reads_its_ancestors_members_and_an_optional_one_as_maybe_undefined()
-> std::result::Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: on a click target narrowed to `Animation`, `effect` is guarded non-null and `getComputedTiming()` returns
  // the dictionary `ComputedEffectTiming`; `EffectTimingMembers::delay`, the read trait of the dictionary it extends,
  // reads `delay`, typed `number | undefined` because it is optional, and `guard_defined` narrows it to a `number`.
  // Justification: a dictionary's members are optional unless required, so reading one as its own type would claim a
  // value that may be absent; and `ComputedEffectTiming` has `delay` only through `extends`, as TypeScript sees it.
  let module = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let document = b.document();
      b.add_event_listener(
        &document,
        typewright::rust::click::Click,
        "event",
        true,
        |h, event| {
          let raw = event.target()?;
          let target = h.constant("target", &raw)?;
          let animation =
            h.guard_instance_of::<_, typewright::rust::dom::animation::Animation>(&target)?;
          let read = typewright::rust::dom::animation::AnimationMembers::effect(&*animation)?;
          let maybe = h.constant("effect", &read)?;
          let effect = h.guard_not_null(&maybe)?;
          let computed =
            typewright::rust::dom::animation::animation_effect::AnimationEffectMembers::get_computed_timing(
              &*effect,
            )?;
          let timing = h.constant("timing", &computed)?;
          let read_delay =
            typewright::rust::dom::core::effect_timing::EffectTimingMembers::delay(&*timing)?;
          let maybe_delay = h.constant("delay", &read_delay)?;
          let delay = h.guard_defined(&maybe_delay)?;
          h.constant("wait", &*delay)?;
          std::result::Result::Ok(())
        },
      )
    },
  )?;
  let artifact = typewright::domain::compile_native::compile_native(module.module());
  std::assert_eq!(artifact.ts(), DICTIONARY_TS);
  let (typescript, javascript) =
    crate::corpus_typed::emit_typed("member_dictionary", module.module())?;
  std::assert_eq!(std::fs::read_to_string(typescript)?, artifact.ts());
  std::assert_eq!(std::fs::read_to_string(javascript)?, artifact.js());
  std::result::Result::Ok(())
}

/// The built dictionary's program, byte for byte.
const BUILDER_TS: &str = r#"(function () {
  document.addEventListener('click', (event: MouseEvent): void => {
    const target = event.target;
    if (!(target instanceof AudioDecoder)) {
      return;
    }
    const rate = 48000;
    target.configure(({ codec: 'opus', numberOfChannels: 2, sampleRate: rate } as AudioDecoderConfig));
  }, true);
})();
"#;

#[test]
fn a_dictionary_built_from_its_required_members_is_passed_where_it_is_wanted()
-> std::result::Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: on a click target narrowed to `AudioDecoder`, `AudioDecoderConfig::new` takes `codec`, `numberOfChannels`
  // and `sampleRate`, the last read from the constant `rate`, and `build` gives the value `configure` takes, printed
  // as the object literal of the three.
  // Justification: `configure` needs an `AudioDecoderConfig`, which a script could not make before; the builder's
  // `new` asks for exactly the members TypeScript requires, and the literal reads `rate` as the program does.
  let module = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let document = b.document();
      b.add_event_listener(
        &document,
        typewright::rust::click::Click,
        "event",
        true,
        |h, event| {
          let raw = event.target()?;
          let target = h.constant("target", &raw)?;
          let decoder = h
            .guard_instance_of::<_, typewright::rust::dom::webcodecs::audio_decoder::AudioDecoder>(
              &target,
            )?;
          let rate = h.constant("rate", &h.number(48000.0))?;
          let config =
            typewright::rust::dom::webcodecs::audio_decoder_config::AudioDecoderConfig::new(
              &h.string("opus"),
              &h.number(2.0),
              &*rate,
            )
            .build()?;
          let configured =
            typewright::rust::dom::webcodecs::audio_decoder::AudioDecoderMembers::configure(
              &*decoder, &config,
            )?;
          h.run(&configured)?;
          std::result::Result::Ok(())
        },
      )
    },
  )?;
  let artifact = typewright::domain::compile_native::compile_native(module.module());
  std::assert_eq!(artifact.ts(), BUILDER_TS);
  let (typescript, javascript) =
    crate::corpus_typed::emit_typed("member_builder", module.module())?;
  std::assert_eq!(std::fs::read_to_string(typescript)?, artifact.ts());
  std::assert_eq!(std::fs::read_to_string(javascript)?, artifact.js());
  std::result::Result::Ok(())
}

/// The program of a dictionary set out of order, byte for byte.
const BUILDER_ORDER_TS: &str = r#"(function () {
  document.addEventListener('click', (event: MouseEvent): void => {
    const target = event.target;
    if (!(target instanceof GPUDevice)) {
      return;
    }
    const buffer = target.createBuffer(({ label: 'staging', mappedAtCreation: true, size: 4, usage: 1 } as GPUBufferDescriptor));
  }, true);
})();
"#;

#[test]
fn a_dictionary_prints_in_declaration_order_with_its_ancestors_setters_and_the_last_value_set()
-> std::result::Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: `GPUBufferDescriptor` extends `GPUObjectDescriptorBase`, whose only member is the optional `label`. Built
  // from `size` and `usage`, then `label` ('first'), `mappedAtCreation` and `label` again ('staging'), it prints
  // `label`, `mappedAtCreation`, `size` and `usage`: the ancestor's member first, then the dictionary's own, in
  // declaration order, with the last `label` only. `createBuffer` takes it.
  // Justification: one dictionary must print one way whatever order a script sets it in; a derived dictionary
  // holds its ancestors' members, so its builder must set them; and a member set twice is one property, so the
  // first value must not print.
  let module = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let document = b.document();
      b.add_event_listener(
        &document,
        typewright::rust::click::Click,
        "event",
        true,
        |h, event| {
          let raw = event.target()?;
          let target = h.constant("target", &raw)?;
          let device = h
            .guard_instance_of::<_, typewright::rust::dom::webgpu::gpu_device::GpuDevice>(
              &target,
            )?;
          let descriptor =
            typewright::rust::dom::webgpu::gpu_buffer_descriptor::GpuBufferDescriptor::new(
              &h.number(4.0),
              &h.number(1.0),
            )
            .label(&h.string("first"))
            .mapped_at_creation(&h.boolean(true))
            .label(&h.string("staging"))
            .build()?;
          let buffer = typewright::rust::dom::webgpu::gpu_device::GpuDeviceMembers::create_buffer(
            &*device,
            &descriptor,
          )?;
          h.constant("buffer", &buffer)?;
          std::result::Result::Ok(())
        },
      )
    },
  )?;
  let artifact = typewright::domain::compile_native::compile_native(module.module());
  std::assert_eq!(artifact.ts(), BUILDER_ORDER_TS);
  let (typescript, javascript) =
    crate::corpus_typed::emit_typed("member_builder_order", module.module())?;
  std::assert_eq!(std::fs::read_to_string(typescript)?, artifact.ts());
  std::assert_eq!(std::fs::read_to_string(javascript)?, artifact.js());
  std::result::Result::Ok(())
}

/// The literal types' program, byte for byte.
const LITERAL_TS: &str = r#"(function () {
  document.addEventListener('click', (event: MouseEvent): void => {
    const target = event.target;
    if (!(target instanceof Element)) {
      return;
    }
    const state = document.visibilityState;
    const hidden = state === 'hidden';
    target.id = state;
    const shadow = target.attachShadow(({ mode: 'open', slotAssignment: 'manual' } as ShadowRootInit));
  }, true);
})();
"#;

#[test]
fn a_literal_type_is_an_enum_whose_variant_prints_its_literal()
-> std::result::Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: `document.visibilityState` reads a `DocumentVisibilityState`, compared with its `Hidden` variant, which
  // prints 'hidden'; the read is set as the clicked element's `id`, a string; and `attachShadow` takes a
  // `ShadowRootInit` built from `ShadowRootMode::Open` and set to `SlotAssignmentMode::Manual`.
  // Justification: a literal type is a closed set of strings, so a script names one of its values by variant and
  // TypeScript sees the literal; a literal is a string, so it passes where one is wanted; and a dictionary whose
  // required member is a literal type is one a script can build only now.
  let module = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let document = b.document();
      b.add_event_listener(
        &document,
        typewright::rust::click::Click,
        "event",
        true,
        |h, event| {
          let raw = event.target()?;
          let target = h.constant("target", &raw)?;
          let element = h.guard_instance_of::<_, typewright::rust::element::Element>(&target)?;
          let read = typewright::rust::dom::core::document::DocumentMembers::visibility_state(
            &*h.document(),
          )?;
          let state = h.constant("state", &read)?;
          let hidden = state.strict_eq(&h.literal(
            typewright::rust::dom::core::document_visibility_state::DocumentVisibilityState::Hidden,
          ));
          h.constant("hidden", &hidden)?;
          typewright::rust::dom::core::element::ElementMembers::set_id(&*element, h, &*state)?;
          let init =
            typewright::rust::dom::core::shadow_root_init::ShadowRootInit::new(
              &h.literal(typewright::rust::dom::core::shadow_root_mode::ShadowRootMode::Open),
            )
            .slot_assignment(&h.literal(
              typewright::rust::dom::core::slot_assignment_mode::SlotAssignmentMode::Manual,
            ))
            .build()?;
          let shadow =
            typewright::rust::dom::core::element::ElementMembers::attach_shadow(&*element, &init)?;
          h.constant("shadow", &shadow)?;
          std::result::Result::Ok(())
        },
      )
    },
  )?;
  let artifact = typewright::domain::compile_native::compile_native(module.module());
  std::assert_eq!(artifact.ts(), LITERAL_TS);
  let (typescript, javascript) =
    crate::corpus_typed::emit_typed("member_literal", module.module())?;
  std::assert_eq!(std::fs::read_to_string(typescript)?, artifact.ts());
  std::assert_eq!(std::fs::read_to_string(javascript)?, artifact.js());
  std::result::Result::Ok(())
}

/// The annotated `const`s' program, byte for byte.
const LITERAL_CONST_TS: &str = r#"(function () {
  document.addEventListener('click', (event: MouseEvent): void => {
    const target = event.target;
    if (!(target instanceof Element)) {
      return;
    }
    const modes: ShadowRootMode[] = ['open', 'closed'];
    const init: ShadowRootInit = ({ mode: 'open' } as ShadowRootInit);
    const shadow = target.attachShadow(init);
  }, true);
})();
"#;

#[test]
fn a_const_holding_a_literal_in_an_object_or_array_is_annotated()
-> std::result::Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: `modes` holds the array of `ShadowRootMode::Open` and `Closed`, and `init` the `ShadowRootInit` built from
  // `Open`; each `const` is annotated with its type, and `attachShadow` takes `init`.
  // Justification: TypeScript infers `string[]` and `{ mode: string }` for the unannotated literals, and
  // `attachShadow` refuses the second, though Rust typed it `ShadowRootInit`; the annotation, derived from the
  // marker, keeps the literal types (the owner's ruling "Annotate the const").
  let module = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let document = b.document();
      b.add_event_listener(
        &document,
        typewright::rust::click::Click,
        "event",
        true,
        |h, event| {
          let raw = event.target()?;
          let target = h.constant("target", &raw)?;
          let element = h.guard_instance_of::<_, typewright::rust::element::Element>(&target)?;
          let modes = h.array(
            &h.literal(typewright::rust::dom::core::shadow_root_mode::ShadowRootMode::Open),
            &[&h.literal(typewright::rust::dom::core::shadow_root_mode::ShadowRootMode::Closed)],
          )?;
          h.constant("modes", &modes)?;
          let built = typewright::rust::dom::core::shadow_root_init::ShadowRootInit::new(
            &h.literal(typewright::rust::dom::core::shadow_root_mode::ShadowRootMode::Open),
          )
          .build()?;
          let init = h.constant("init", &built)?;
          let shadow =
            typewright::rust::dom::core::element::ElementMembers::attach_shadow(&*element, &*init)?;
          h.constant("shadow", &shadow)?;
          std::result::Result::Ok(())
        },
      )
    },
  )?;
  let artifact = typewright::domain::compile_native::compile_native(module.module());
  std::assert_eq!(artifact.ts(), LITERAL_CONST_TS);
  let (typescript, javascript) =
    crate::corpus_typed::emit_typed("member_literal_const", module.module())?;
  std::assert_eq!(std::fs::read_to_string(typescript)?, artifact.ts());
  std::assert_eq!(std::fs::read_to_string(javascript)?, artifact.js());
  std::result::Result::Ok(())
}

/// The constants' program, byte for byte.
const CONSTANTS_TS: &str = r#"(function () {
  document.addEventListener('click', (event: MouseEvent): void => {
    const target = event.target;
    if (!(target instanceof Element)) {
      return;
    }
    const kind = target.nodeType;
    const isElement = kind === Node.ELEMENT_NODE;
    const text = target.TEXT_NODE;
    const atTarget = event.eventPhase === Event.AT_TARGET;
    const mat = WebGL2RenderingContext.FLOAT_MAT2x3;
  }, true);
})();
"#;

#[test]
fn a_constant_is_read_by_name_from_its_class_or_from_a_value_of_its_type()
-> std::result::Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: on a click target narrowed to the hand `Element`, `nodeType` is compared with the class read
  // `Node.ELEMENT_NODE`; `Node::TEXT_NODE` is read from the target itself (`target.TEXT_NODE`), which reaches `Node`
  // through its generated `Extends`; the click's `eventPhase` is compared with the hand `Event`'s
  // `Event.AT_TARGET`; and `WebGl2RenderingContext::FLOAT_MAT2X3`, a constant only the class declares, prints the
  // file's `FLOAT_MAT2x3`.
  // Justification: a constant is one name read two ways, and each must print the class or the value and the exact
  // name the file declares, or the script would read `undefined` and compare a number with it; the lower-case `x`
  // is the one place the Rust name and the printed name differ.
  let module = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let document = b.document();
      b.add_event_listener(
        &document,
        typewright::rust::click::Click,
        "event",
        true,
        |h, event| {
          let raw = event.target()?;
          let target = h.constant("target", &raw)?;
          let element = h.guard_instance_of::<_, typewright::rust::element::Element>(&target)?;
          let read = typewright::rust::dom::core::node::NodeMembers::node_type(&*element)?;
          let kind = h.constant("kind", &read)?;
          let named = h.class_constant(typewright::rust::dom::core::node::Node::ELEMENT_NODE)?;
          h.constant("isElement", &kind.strict_eq(&named))?;
          let text = typewright::rust::dom::core::node::Node::TEXT_NODE.of(&*element)?;
          h.constant("text", &text)?;
          let phase = typewright::rust::dom::core::event::EventMembers::event_phase(&**event)?;
          let at = h.class_constant(typewright::rust::event::Event::AT_TARGET)?;
          h.constant("atTarget", &phase.strict_eq(&at))?;
          let mat = h.class_constant(
            typewright::rust::dom::webgl::web_gl_2_rendering_context::WebGl2RenderingContext::FLOAT_MAT2X3,
          )?;
          h.constant("mat", &mat)?;
          std::result::Result::Ok(())
        },
      )
    },
  )?;
  let artifact = typewright::domain::compile_native::compile_native(module.module());
  std::assert_eq!(artifact.ts(), CONSTANTS_TS);
  let (typescript, javascript) =
    crate::corpus_typed::emit_typed("member_constants", module.module())?;
  std::assert_eq!(std::fs::read_to_string(typescript)?, artifact.ts());
  std::assert_eq!(std::fs::read_to_string(javascript)?, artifact.js());
  std::result::Result::Ok(())
}

/// The optional arguments' program, byte for byte.
const OPTIONAL_TS: &str = r#"(function () {
  document.addEventListener('click', (event: MouseEvent): void => {
    const target = event.target;
    if (!(target instanceof HTMLCanvasElement)) {
      return;
    }
    const plain = target.toDataURL();
    const png = target.toDataURL('image/png');
    const half = target.toDataURL(undefined, 0.5);
    const copy = target.cloneNode(true);
    target.scrollIntoView();
  }, true);
})();
"#;

#[test]
fn an_optional_argument_left_out_at_the_end_prints_nothing_and_before_a_given_one_prints_undefined()
-> std::result::Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: on a click target narrowed to `HTMLCanvasElement`, `toDataURL(type?, quality?)` is called with both left
  // out, with `type` given, and with only `quality` given, printing `()`, `('image/png')` and `(undefined, 0.5)`;
  // `cloneNode(subtree?)` takes `true`; and `scrollIntoView(arg?: boolean | ScrollIntoViewOptions)`, with its optional
  // union argument omitted, prints an empty argument list.
  // Justification: an optional parameter is passed by position, so one left out before a given one must hold its
  // place with `undefined`, while one left out at the end prints nothing, as a script would write the call; including
  // the omitted boolean-or-dictionary argument.
  let module = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let document = b.document();
      b.add_event_listener(
        &document,
        typewright::rust::click::Click,
        "event",
        true,
        |h, event| {
          let raw = event.target()?;
          let target = h.constant("target", &raw)?;
          let canvas = h.guard_instance_of::<
            _,
            typewright::rust::dom::html::html_canvas_element::HtmlCanvasElement,
          >(&target)?;
          let plain =
            typewright::rust::dom::html::html_canvas_element::HtmlCanvasElementMembers::to_data_url(
              &*canvas,
              std::option::Option::None,
              std::option::Option::None,
            )?;
          h.constant("plain", &plain)?;
          let png =
            typewright::rust::dom::html::html_canvas_element::HtmlCanvasElementMembers::to_data_url(
              &*canvas,
              &h.string("image/png"),
              std::option::Option::None,
            )?;
          h.constant("png", &png)?;
          let half =
            typewright::rust::dom::html::html_canvas_element::HtmlCanvasElementMembers::to_data_url(
              &*canvas,
              std::option::Option::None,
              &h.number(0.5),
            )?;
          h.constant("half", &half)?;
          let copy =
            typewright::rust::dom::core::node::NodeMembers::clone_node(&*canvas, &h.boolean(true))?;
          h.constant("copy", &copy)?;
          let scrolled = typewright::rust::dom::core::element::ElementMembers::scroll_into_view(
            &*canvas,
            std::option::Option::None,
          )?;
          h.run(&scrolled)?;
          std::result::Result::Ok(())
        },
      )
    },
  )?;
  let artifact = typewright::domain::compile_native::compile_native(module.module());
  std::assert_eq!(artifact.ts(), OPTIONAL_TS);
  let (typescript, javascript) =
    crate::corpus_typed::emit_typed("member_optional", module.module())?;
  std::assert_eq!(std::fs::read_to_string(typescript)?, artifact.ts());
  std::assert_eq!(std::fs::read_to_string(javascript)?, artifact.js());
  std::result::Result::Ok(())
}

/// The rest arguments' program, byte for byte.
const REST_TS: &str = r#"(function () {
  document.addEventListener('click', (event: MouseEvent): void => {
    const target = event.target;
    if (!(target instanceof HTMLButtonElement)) {
      return;
    }
    const tokens = target.classList;
    tokens.add('busy', 'sent');
    tokens.add();
    const opened = tokens.toggle('open', true);
    const owner = target.form;
    if (owner === null) {
      return;
    }
    owner.requestSubmit(target);
  }, true);
})();
"#;

#[test]
fn a_rest_argument_is_a_slice_and_an_optional_argument_is_any_value_assignable_to_it()
-> std::result::Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: on a click target narrowed to `HTMLButtonElement`, `classList.add(...tokens)` takes two strings and then an
  // empty slice, printing `('busy', 'sent')` and `()`; `toggle(token, force?)` takes `force`; and the button's
  // `form`, guarded non-null, takes the button itself for `requestSubmit(submitter?: HTMLElement | null)`.
  // Justification: a rest argument prints each item in order, and an empty one prints none, which a script may
  // write; and an optional argument follows the argument rule of a required one, so a non-null subtype passes where
  // `HTMLElement | null` is wanted, as TypeScript accepts it.
  let module = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let document = b.document();
      b.add_event_listener(
        &document,
        typewright::rust::click::Click,
        "event",
        true,
        |h, event| {
          let raw = event.target()?;
          let target = h.constant("target", &raw)?;
          let button = h.guard_instance_of::<
            _,
            typewright::rust::dom::html::html_button_element::HtmlButtonElement,
          >(&target)?;
          let read_tokens =
            typewright::rust::dom::core::element::ElementMembers::class_list(&*button)?;
          let tokens = h.constant("tokens", &read_tokens)?;
          let added = typewright::rust::dom::core::dom_token_list::DomTokenListMembers::add(
            &*tokens,
            &[&h.string("busy"), &h.string("sent")],
          )?;
          h.run(&added)?;
          let none =
            typewright::rust::dom::core::dom_token_list::DomTokenListMembers::add(&*tokens, &[])?;
          h.run(&none)?;
          let toggled = typewright::rust::dom::core::dom_token_list::DomTokenListMembers::toggle(
            &*tokens,
            &h.string("open"),
            &h.boolean(true),
          )?;
          h.constant("opened", &toggled)?;
          let read_form =
            typewright::rust::dom::html::html_button_element::HtmlButtonElementMembers::form(
              &*button,
            )?;
          let maybe = h.constant("owner", &read_form)?;
          let owner = h.guard_not_null(&maybe)?;
          let submitted =
            typewright::rust::dom::html::html_form_element::HtmlFormElementMembers::request_submit(
              &*owner, &*button,
            )?;
          h.run(&submitted)?;
          std::result::Result::Ok(())
        },
      )
    },
  )?;
  let artifact = typewright::domain::compile_native::compile_native(module.module());
  std::assert_eq!(artifact.ts(), REST_TS);
  let (typescript, javascript) = crate::corpus_typed::emit_typed("member_rest", module.module())?;
  std::assert_eq!(std::fs::read_to_string(typescript)?, artifact.ts());
  std::assert_eq!(std::fs::read_to_string(javascript)?, artifact.js());
  std::result::Result::Ok(())
}

/// The index reads' program, byte for byte (piece 2, index reads).
const INDEX_TS: &str = r#"(function () {
  document.addEventListener('click', (event: MouseEvent): void => {
    const target = event.target;
    if (!(target instanceof HTMLFormElement)) {
      return;
    }
    const field = target[0];
    if (field === undefined) {
      return;
    }
    const name = field.nodeName;
    const tokens = target.classList;
    const first = tokens[0];
    if (first === undefined) {
      return;
    }
    const token = first;
  }, true);
})();
"#;

#[test]
fn an_index_read_is_maybe_undefined_until_guarded()
-> std::result::Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: on a click target narrowed to `HTMLFormElement`, `[index: number]: Element` read at `0` prints `target[0]`,
  // typed `Element | undefined`, and `guard_defined` narrows it to an `Element` whose `nodeName` is read; its
  // `classList`, a `DOMTokenList` whose `[index: number]: string`, is read at `0` the same way.
  // Justification: a form's controls and a token list are indexed by position, and a position past the end reads
  // `undefined`, so the read must be guarded before it is used, as `TsArray::index`'s is.
  let module = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let document = b.document();
      b.add_event_listener(
        &document,
        typewright::rust::click::Click,
        "event",
        true,
        |h, event| {
          let raw = event.target()?;
          let target = h.constant("target", &raw)?;
          let form = h.guard_instance_of::<
            _,
            typewright::rust::dom::html::html_form_element::HtmlFormElement,
          >(&target)?;
          let zero = h.number(0.0);
          let read_field =
            typewright::rust::dom::html::html_form_element::HtmlFormElementMembers::index(
              &*form, &zero,
            );
          let maybe_field = h.constant("field", &read_field)?;
          let field = h.guard_defined(&maybe_field)?;
          let name = typewright::rust::dom::core::node::NodeMembers::node_name(&*field)?;
          h.constant("name", &name)?;
          let read_tokens =
            typewright::rust::dom::core::element::ElementMembers::class_list(&*form)?;
          let tokens = h.constant("tokens", &read_tokens)?;
          let read_first = typewright::rust::dom::core::dom_token_list::DomTokenListMembers::index(
            &*tokens, &zero,
          );
          let maybe_first = h.constant("first", &read_first)?;
          let first = h.guard_defined(&maybe_first)?;
          h.constant("token", &*first)?;
          std::result::Result::Ok(())
        },
      )
    },
  )?;
  let artifact = typewright::domain::compile_native::compile_native(module.module());
  std::assert_eq!(artifact.ts(), INDEX_TS);
  let (typescript, javascript) = crate::corpus_typed::emit_typed("member_index", module.module())?;
  std::assert_eq!(std::fs::read_to_string(typescript)?, artifact.ts());
  std::assert_eq!(std::fs::read_to_string(javascript)?, artifact.js());
  std::result::Result::Ok(())
}

/// The promise member's program, byte for byte.
const PROMISE_TS: &str = r#"(function () {
  document.addEventListener('click', (event: MouseEvent): void => {
    const target = event.target;
    if (!(target instanceof Animation)) {
      return;
    }
    target.finished.then((done: Animation): void => {
      const name = done.id;
    }).catch((): void => {});
  }, true);
})();
"#;

#[test]
fn a_promise_member_is_read_and_its_then_takes_a_handler_of_its_value()
-> std::result::Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: on a click target narrowed to the generated `Animation`, `AnimationMembers::finished` reads `finished`, a
  // `Promise<Animation>`. Its `then` takes a `void_arrow1` over `Animation` whose body reads the value's `id`, and
  // `catch` handles the `Promise<void>` that `then` gives; the chain prints as one statement.
  // Justification: `finished` is `Promise<Animation>` in lib.dom.d.ts and maps to `Promise<Animation>` (the owner's
  // ruling "Spell it"). `then` hands its handler that value, so the handler is exactly `Fn1<Animation, TsVoid>`
  // (the owner's ruling "Exact `then`"), and its result is the promise the swallow handler is offered on.
  let module = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let document = b.document();
      b.add_event_listener(
        &document,
        typewright::rust::click::Click,
        "event",
        true,
        |h, event| {
          let raw = event.target()?;
          let target = h.constant("target", &raw)?;
          let animation =
            h.guard_instance_of::<_, typewright::rust::dom::animation::Animation>(&target)?;
          let finished = typewright::rust::dom::animation::AnimationMembers::finished(&*animation)?;
          let done = h.void_arrow1::<typewright::rust::dom::animation::Animation, _>(
            "done",
            |inner, done| {
              let name = typewright::rust::dom::animation::AnimationMembers::id(&**done)?;
              inner.constant("name", &name)?;
              std::result::Result::Ok(())
            },
          )?;
          let swallow = h.void_arrow(|_| std::result::Result::Ok(()))?;
          h.run(&finished.then(&done)?.catch(&swallow)?)
        },
      )
    },
  )?;
  let artifact = typewright::domain::compile_native::compile_native(module.module());
  std::assert_eq!(artifact.ts(), PROMISE_TS);
  let (typescript, javascript) =
    crate::corpus_typed::emit_typed("member_promise", module.module())?;
  std::assert_eq!(std::fs::read_to_string(typescript)?, artifact.ts());
  std::assert_eq!(std::fs::read_to_string(javascript)?, artifact.js());
  std::result::Result::Ok(())
}

/// The promise call's program, byte for byte.
const PROMISE_CALL_TS: &str = r#"(function () {
  document.hasStorageAccess().then((granted: boolean): void => {
    const allowed = granted;
  }).catch((): void => {});
})();
"#;

#[test]
fn a_call_that_gives_a_promise_is_settled_with_then_and_catch()
-> std::result::Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: `DocumentMembers::has_storage_access`, a call giving `Promise<boolean>`, is settled with `then` over a
  // `void_arrow1` of `TsBoolean` and `catch`, printing the chain as one statement.
  // Justification: a call's return maps as a read's type does, so `Promise<boolean>` is `Promise<TsBoolean>` and its
  // handler is annotated `boolean`, the type TypeScript infers for the value.
  let module = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let document = b.document();
      let access =
        typewright::rust::dom::core::document::DocumentMembers::has_storage_access(&*document)?;
      let granted = b.void_arrow1::<typewright::rust::ts_boolean::TsBoolean, _>(
        "granted",
        |inner, granted| {
          inner.constant("allowed", granted)?;
          std::result::Result::Ok(())
        },
      )?;
      let swallow = b.void_arrow(|_| std::result::Result::Ok(()))?;
      b.run(&access.then(&granted)?.catch(&swallow)?)
    },
  )?;
  let artifact = typewright::domain::compile_native::compile_native(module.module());
  std::assert_eq!(artifact.ts(), PROMISE_CALL_TS);
  let (typescript, javascript) =
    crate::corpus_typed::emit_typed("member_promise_call", module.module())?;
  std::assert_eq!(std::fs::read_to_string(typescript)?, artifact.ts());
  std::assert_eq!(std::fs::read_to_string(javascript)?, artifact.js());
  std::result::Result::Ok(())
}

/// The class reads' program, byte for byte.
const CLASS_READS_TS: &str = r#"(function () {
  const signal = AbortSignal.timeout(5000);
  const playable = MediaRecorder.isTypeSupported('video/webm');
  const offWindow = MediaSource.canConstructInDedicatedWorker;
  URL.revokeObjectURL('blob:null/0');
})();
"#;

#[test]
fn a_classs_statics_are_read_and_called_off_its_class()
-> std::result::Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: in a page, `class_of` gives `AbortSignal`, `MediaRecorder`, `MediaSource` and `URL`. Their generated
  // statics `timeout(5000)`, `isTypeSupported('video/webm')`, `canConstructInDedicatedWorker` (a read) and
  // `revokeObjectURL(...)` (a `void` call, run as a statement) print as member reads and calls on the class's name.
  // Justification: a static is a member of the constructor object, so it must print on the class name and nowhere
  // else. `URL`'s marker is `Url`, so the class read must print the lib name, not the Rust one.
  let module = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let ms = b.number(5000.0);
      let signal = b
        .class_of::<typewright::rust::dom::core::abort_signal::AbortSignal>()?
        .timeout(&ms)?;
      b.constant("signal", &signal)?;
      let webm = b.string("video/webm");
      let playable = b
        .class_of::<typewright::rust::dom::media::media_recorder::MediaRecorder>()?
        .is_type_supported(&webm)?;
      b.constant("playable", &playable)?;
      let off_window = b
        .class_of::<typewright::rust::dom::media::media_source::MediaSource>()?
        .can_construct_in_dedicated_worker()?;
      b.constant("offWindow", &off_window)?;
      let blob = b.string("blob:null/0");
      let revoked = b
        .class_of::<typewright::rust::dom::net::url::Url>()?
        .revoke_object_url(&blob)?;
      b.run(&revoked)
    },
  )?;
  let artifact = typewright::domain::compile_native::compile_native(module.module());
  std::assert_eq!(artifact.ts(), CLASS_READS_TS);
  let (typescript, javascript) =
    crate::corpus_typed::emit_typed("member_class_reads", module.module())?;
  std::assert_eq!(std::fs::read_to_string(typescript)?, artifact.ts());
  std::assert_eq!(std::fs::read_to_string(javascript)?, artifact.js());
  std::result::Result::Ok(())
}

/// The page globals' program, byte for byte.
const GLOBALS_TS: &str = r#"(function () {
  const agent = navigator.userAgent;
  const wide = innerWidth;
  queueMicrotask((): void => {
    const encoded = btoa('typewright');
  });
})();
"#;

#[test]
fn a_global_is_a_block_method_that_reads_or_calls_its_name()
-> std::result::Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: in a page, `navigator` (a `Navigator`, whose `NavigatorIdMembers::user_agent` reads `userAgent`) and
  // `innerWidth` are read, and `queueMicrotask` is called with a `void_arrow` whose body calls `btoa`; each prints its
  // bare global name.
  // Justification: a global is its name, read or called, with no receiver. `navigator` is a DOM value and so asks
  // `Has<Dom>`, which a page has. `queueMicrotask`'s `VoidFunction` maps structurally to `Fn0<TsVoid>`, so the arrow
  // is its exact argument.
  let module = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let navigator = b.navigator()?;
      let agent =
        typewright::rust::dom::window::navigator_id::NavigatorIdMembers::user_agent(&navigator)?;
      b.constant("agent", &agent)?;
      let wide = b.inner_width()?;
      b.constant("wide", &wide)?;
      let task = b.void_arrow(|inner| {
        let text = inner.string("typewright");
        let encoded = inner.btoa(&text)?;
        inner.constant("encoded", &encoded)?;
        std::result::Result::Ok(())
      })?;
      let queued = b.queue_microtask(&task)?;
      b.run(&queued)
    },
  )?;
  let artifact = typewright::domain::compile_native::compile_native(module.module());
  std::assert_eq!(artifact.ts(), GLOBALS_TS);
  let (typescript, javascript) =
    crate::corpus_typed::emit_typed("member_globals", module.module())?;
  std::assert_eq!(std::fs::read_to_string(typescript)?, artifact.ts());
  std::assert_eq!(std::fs::read_to_string(javascript)?, artifact.js());
  std::result::Result::Ok(())
}

/// The worker globals' program, byte for byte.
const GLOBALS_WORKER_TS: &str = r#"(function () {
  const secure = isSecureContext;
  queueMicrotask((): void => {
    const decoded = atob('dHc=');
  });
})();
"#;

#[test]
fn a_workers_script_reaches_the_globals_every_place_has_and_the_audit_admits_them_everywhere()
-> std::result::Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: a `Script::worker_iife` reads `isSecureContext` and calls `queueMicrotask` with an arrow that calls `atob`,
  // all DOM-free members of `WindowOrWorkerGlobalScope`. The module passes the capability audit for a page, a
  // content script, a service worker and a worker, and is written with its `worker` label.
  // Justification: these globals ask no `Has<Dom>` (the owner's ruling "DOM unless shared"), so a worker's block, which
  // lacks it, compiles them. That is sound only if every place really has them: the audit admits them in all four,
  // and the labelled pair lets the oracle check them against `lib.webworker`.
  let module = typewright::rust::script::Script::worker_iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let secure = b.is_secure_context()?;
      b.constant("secure", &secure)?;
      let task = b.void_arrow(|inner| {
        let text = inner.string("dHc=");
        let decoded = inner.atob(&text)?;
        inner.constant("decoded", &decoded)?;
        std::result::Result::Ok(())
      })?;
      let queued = b.queue_microtask(&task)?;
      b.run(&queued)
    },
  )?;
  let artifact = typewright::domain::compile_native::compile_native(module.module());
  std::assert_eq!(artifact.ts(), GLOBALS_WORKER_TS);
  let port = typewright::adapters::chromium_scripting::ChromiumScripting;
  for environment in [
    typewright::domain::environment::target_environment::Environment::Page,
    typewright::domain::environment::target_environment::Environment::ContentScript,
    typewright::domain::environment::target_environment::Environment::ServiceWorker,
    typewright::domain::environment::target_environment::Environment::Worker,
  ] {
    std::assert!(
      typewright::domain::environment::audit::audit(module.module(), environment, &port).is_ok(),
      "{environment:?}"
    );
  }
  let (typescript, javascript) = crate::corpus_environment::emit_for_environment(
    "member_globals_worker",
    module.module(),
    typewright::domain::environment::target_environment::Environment::Worker,
    &port,
    crate::corpus_typed::emit_typed,
  )?;
  std::assert_eq!(std::fs::read_to_string(typescript)?, artifact.ts());
  std::assert_eq!(std::fs::read_to_string(javascript)?, artifact.js());
  std::result::Result::Ok(())
}

/// The listen program, byte for byte.
const LISTEN_TS: &str = r#"(function () {
  document.addEventListener('visibilitychange', (ev: Event): void => {
    const seen = ev;
  }, false);
  document.addEventListener('click', (event: MouseEvent): void => {
    const target = event.target;
    if (!(target instanceof HTMLDivElement)) {
      return;
    }
    target.addEventListener('click', (ev: PointerEvent): void => {
      const kind = ev.pointerType;
    }, false);
    target.addEventListener('keydown', (ev: KeyboardEvent): void => {
      const key = ev.key;
    }, true);
  }, true);
})();
"#;

#[test]
fn a_listener_on_any_keyed_target_takes_the_event_its_map_delivers_for_the_key()
-> std::result::Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: `listen` on `document` with `VisibilityChange` hands its handler an `Event`; on a click target narrowed to
  // the generated `HtmlDivElement`, `listen` with the hand `Click` hands it a `PointerEvent`, whose `pointerType` is
  // read, and with `KeyDown` (capture on) a `KeyboardEvent`, whose `key` is read; each prints its name, its annotated
  // handler and its flag.
  // Justification: lib.dom.d.ts keys a target's `addEventListener` by its event map, so the event is the map's for the
  // key: `click` is a `MouseEvent` on `document` (the hand `add_event_listener`, unchanged) but a `PointerEvent` on a
  // div, and `visibilitychange` is a key of `document` alone.
  let module = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let document = b.document();
      b.listen(
        &*document,
        typewright::rust::dom::events::VisibilityChange,
        "ev",
        false,
        |h, ev| {
          let _seen: typewright::rust::var::Var<'_, typewright::rust::event::Event> =
            h.constant("seen", &**ev)?;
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
          let target = h.constant("target", &raw)?;
          let div = h
            .guard_instance_of::<_, typewright::rust::dom::html::html_div_element::HtmlDivElement>(
              &target,
            )?;
          h.listen(
            &*div,
            typewright::rust::click::Click,
            "ev",
            false,
            |inner, ev| {
              let kind =
                typewright::rust::dom::ui_events::pointer_event::PointerEventMembers::pointer_type(
                  &**ev,
                )?;
              inner.constant("kind", &kind)?;
              std::result::Result::Ok(())
            },
          )?;
          h.listen(
            &*div,
            typewright::rust::dom::events::KeyDown,
            "ev",
            true,
            |inner, ev| {
              let key =
                typewright::rust::dom::ui_events::keyboard_event::KeyboardEventMembers::key(&**ev)?;
              inner.constant("key", &key)?;
              std::result::Result::Ok(())
            },
          )
        },
      )
    },
  )?;
  let artifact = typewright::domain::compile_native::compile_native(module.module());
  std::assert_eq!(artifact.ts(), LISTEN_TS);
  let (typescript, javascript) = crate::corpus_typed::emit_typed("member_listen", module.module())?;
  std::assert_eq!(std::fs::read_to_string(typescript)?, artifact.ts());
  std::assert_eq!(std::fs::read_to_string(javascript)?, artifact.js());
  std::result::Result::Ok(())
}

/// The tag keys' program, byte for byte.
const TAGS_TS: &str = r#"(function () {
  const made = document.createElement('div');
  const found = document.querySelector('video');
  if (found === null) {
    return;
  }
  const video = found;
  const circle = document.querySelector('circle');
  const near = made.closest('a');
})();
"#;

#[test]
fn a_tag_key_makes_its_maps_element_and_a_lookup_finds_the_first_maps()
-> std::result::Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: `createElement` with `DivTag` makes an `HtmlDivElement`; `querySelector` with `VideoTag` finds a
  // `Nullable` of the hand `HtmlVideoElement`, guarded non-null; with `CircleTag` it finds a `Nullable` of
  // `SvgCircleElement`; and `closest` on the made div with `ATag` finds a `Nullable` of `HtmlAnchorElement`, not
  // `SvgaElement`. Each prints the member with the tag as a string.
  // Justification: TypeScript types `createElement` by `HTMLElementTagNameMap` alone, and a lookup by its first
  // overload whose map has the tag (HTML, then SVG, then MathML), so `'circle'` is SVG's and `'a'`, which all three
  // maps declare, is HTML's; the element is derived from the key, never written by the script.
  let module = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let document = b.document();
      let create = typewright::rust::dom::core::document::DocumentMembers::create_element(
        &*document,
        typewright::rust::dom::tags::DivTag,
      )?;
      let made: typewright::rust::var::Var<
        '_,
        typewright::rust::dom::html::html_div_element::HtmlDivElement,
      > = b.constant("made", &create)?;
      let lookup = typewright::rust::dom::core::parent_node::ParentNodeMembers::query_selector(
        &*document,
        typewright::rust::dom::tags::VideoTag,
      )?;
      let found = b.constant("found", &lookup)?;
      let video: typewright::rust::var::Var<
        '_,
        typewright::rust::html_video_element::HtmlVideoElement,
      > = b.guard_not_null(&found)?;
      b.constant("video", &*video)?;
      let svg = typewright::rust::dom::core::parent_node::ParentNodeMembers::query_selector(
        &*document,
        typewright::rust::dom::tags::CircleTag,
      )?;
      let _circle: typewright::rust::var::Var<
        '_,
        typewright::rust::nullable::Nullable<
          typewright::rust::dom::svg::svg_circle_element::SvgCircleElement,
        >,
      > = b.constant("circle", &svg)?;
      let closest = typewright::rust::dom::core::element::ElementMembers::closest(
        &*made,
        typewright::rust::dom::tags::ATag,
      )?;
      let _near: typewright::rust::var::Var<
        '_,
        typewright::rust::nullable::Nullable<
          typewright::rust::dom::html::html_anchor_element::HtmlAnchorElement,
        >,
      > = b.constant("near", &closest)?;
      std::result::Result::Ok(())
    },
  )?;
  let artifact = typewright::domain::compile_native::compile_native(module.module());
  std::assert_eq!(artifact.ts(), TAGS_TS);
  let (typescript, javascript) = crate::corpus_typed::emit_typed("member_tags", module.module())?;
  std::assert_eq!(std::fs::read_to_string(typescript)?, artifact.ts());
  std::assert_eq!(std::fs::read_to_string(javascript)?, artifact.js());
  std::result::Result::Ok(())
}

/// The array members' program, byte for byte.
const ARRAYS_TS: &str = r#"(function () {
  document.addEventListener('click', (event: MouseEvent): void => {
    const target = event.target;
    if (!(target instanceof HTMLDivElement)) {
      return;
    }
    const names = target.getAttributeNames();
    const first = names[0];
    if (first === undefined) {
      return;
    }
    const controls = target.ariaControlsElements;
    if (controls === null) {
      return;
    }
    const control = controls[0];
    if (control === undefined) {
      return;
    }
    target.ariaControlsElements = [control];
    target.ariaControlsElements = controls;
    const init = ({ attributeFilter: names } as MutationObserverInit);
    navigator.serviceWorker.getRegistrations().then((registrations: readonly ServiceWorkerRegistration[]): void => {
      const registration = registrations[0];
    }).catch((): void => {});
  }, true);
})();
"#;

#[test]
fn an_array_member_is_read_by_index_and_takes_an_array_of_exactly_its_element()
-> std::result::Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: on a click target narrowed to `HTMLDivElement`, `getAttributeNames()` gives a `TsArray<TsString>` read at
  // `0` as `string | undefined`, then guarded; `ariaControlsElements`, a `ReadonlyArray<Element> | null`, is guarded non-null and
  // read at `0` as `Element | undefined`, then guarded; the setter takes `[control]`, a `TsArray<Element>`, and the
  // guarded readonly array itself; `MutationObserverInit`'s builder takes the names for `attributeFilter`; and
  // `getRegistrations()`, a `Promise<ReadonlyArray<ServiceWorkerRegistration>>`, is settled with `then` over a handler
  // annotated `readonly ServiceWorkerRegistration[]`, which reads its value at `0`.
  // Justification: lib.dom.d.ts gives `string[]`, `ReadonlyArray<T>` and `ReadonlyArray<T> | null` members and
  // takes them back. A mutable array of exactly the element passes where a readonly one is wanted, as TypeScript
  // allows (the owner's ruling "Exact element only"), and a handler of a readonly array is annotated with its own type
  // (the owner's ruling "New TsReadonlyArray<T>"), so the program type-checks as lib.dom.d.ts declares it.
  let module = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let document = b.document();
      b.add_event_listener(
        &document,
        typewright::rust::click::Click,
        "event",
        true,
        |h, event| {
          let raw = event.target()?;
          let target = h.constant("target", &raw)?;
          let div = h.guard_instance_of::<
            _,
            typewright::rust::dom::html::html_div_element::HtmlDivElement,
          >(&target)?;
          let zero = h.number(0.0);
          let read_names =
            typewright::rust::dom::core::element::ElementMembers::get_attribute_names(&*div)?;
          let names: typewright::rust::var::Var<
            '_,
            typewright::rust::ts_array::TsArray<typewright::rust::ts_string::TsString>,
          > = h.constant("names", &read_names)?;
          let read_first = names.index(&zero);
          let maybe_first: typewright::rust::var::Var<
            '_,
            typewright::rust::or_undefined::OrUndefined<typewright::rust::ts_string::TsString>,
          > = h.constant("first", &read_first)?;
          let _first: typewright::rust::var::Var<'_, typewright::rust::ts_string::TsString> =
            h.guard_defined(&maybe_first)?;
          let read_controls =
            typewright::rust::dom::core::aria_mixin::AriaMixinMembers::aria_controls_elements(
              &*div,
            )?;
          let maybe_controls = h.constant("controls", &read_controls)?;
          let controls: typewright::rust::var::Var<
            '_,
            typewright::rust::ts_readonly_array::TsReadonlyArray<
              typewright::rust::element::Element,
            >,
          > = h.guard_not_null(&maybe_controls)?;
          let read_control = controls.index(&zero);
          let maybe_control = h.constant("control", &read_control)?;
          let control = h.guard_defined(&maybe_control)?;
          let single = h.array(&*control, &[])?;
          typewright::rust::dom::core::aria_mixin::AriaMixinMembers::set_aria_controls_elements(
            &*div, h, &single,
          )?;
          typewright::rust::dom::core::aria_mixin::AriaMixinMembers::set_aria_controls_elements(
            &*div, h, &*controls,
          )?;
          let init = typewright::rust::dom::core::mutation_observer_init::MutationObserverInit::new()
            .attribute_filter(&*names)
            .build()?;
          h.constant("init", &init)?;
          let navigator = h.navigator()?;
          let container =
            typewright::rust::dom::window::navigator::NavigatorMembers::service_worker(&navigator)?;
          let registrations = typewright::rust::dom::workers_messaging::service_worker_container::ServiceWorkerContainerMembers::get_registrations(&container)?;
          let handler = h.void_arrow1::<
            typewright::rust::ts_readonly_array::TsReadonlyArray<
              typewright::rust::dom::workers_messaging::service_worker_registration::ServiceWorkerRegistration,
            >,
            _,
          >("registrations", |inner, registrations| {
            let first = inner.number(0.0);
            let read = registrations.index(&first);
            inner.constant("registration", &read)?;
            std::result::Result::Ok(())
          })?;
          let swallow = h.void_arrow(|_| std::result::Result::Ok(()))?;
          h.run(&registrations.then(&handler)?.catch(&swallow)?)
        },
      )
    },
  )?;
  let artifact = typewright::domain::compile_native::compile_native(module.module());
  std::assert_eq!(artifact.ts(), ARRAYS_TS);
  let (typescript, javascript) = crate::corpus_typed::emit_typed("member_arrays", module.module())?;
  std::assert_eq!(std::fs::read_to_string(typescript)?, artifact.ts());
  std::assert_eq!(std::fs::read_to_string(javascript)?, artifact.js());
  std::result::Result::Ok(())
}

#[test]
fn ice_server_urls_accept_both_arms_and_return_the_same_union()
-> std::result::Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: build ICE servers from a string, a string array and their union. Read the required URLs back.
  // Justification: a union parameter admits both arms and its read preserves both through a typed binding.
  type Urls = typewright::rust::value_or_array::ValueOrArray<typewright::rust::ts_string::TsString>;
  type Server = typewright::rust::dom::webrtc::rtc_ice_server::RtcIceServer;
  let module = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let mode = b.literal(typewright::rust::dom::core::request_mode::RequestMode::Cors);
      let constraint = typewright::rust::dom::core::constrain_dom_string_parameters::ConstrainDomStringParameters::new().exact(&mode).build()?;
      b.constant("constraint", &constraint)?;
      let url = b.string("stun:example.org");
      let urls = b.array(&url, &[])?;
      let single = Server::new(&url).build()?;
      let single = b.constant("single", &single)?;
      let listed = Server::new(&urls).build()?;
      b.constant("listed", &listed)?;
      let read: typewright::rust::ex::Ex<'_, Urls> =
        typewright::rust::dom::webrtc::rtc_ice_server::RtcIceServerMembers::urls(&*single)?;
      b.constant("copy", &Server::new(&read).build()?)?;
      let build = b.void_arrow1::<Urls, _>("urls", |h, urls| {
        h.constant("server", &Server::new(urls).build()?)?;
        std::result::Result::Ok(())
      })?;
      b.constant("build", &build)?;
      std::result::Result::Ok(())
    },
  )?;
  let artifact = typewright::domain::compile_native::compile_native(module.module());
  std::assert_eq!(
    artifact.ts(),
    "(function () {\n  const constraint = ({ exact: 'cors' } as ConstrainDOMStringParameters);\n  const single = ({ urls: 'stun:example.org' } as RTCIceServer);\n  const listed = ({ urls: ['stun:example.org'] } as RTCIceServer);\n  const copy = ({ urls: single.urls } as RTCIceServer);\n  const build = (urls: string | string[]): void => {\n    const server = ({ urls: urls } as RTCIceServer);\n  };\n})();\n"
  );
  crate::corpus_typed::emit_typed("member_value_or_array", module.module())?;
  std::result::Result::Ok(())
}

#[test]
fn mixed_primitive_dictionary_fields_keep_both_alternatives()
-> std::result::Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: build the two union fields from each arm and forward typed unions through a function and an array.
  // Justification: an author can pass either arm, and a typed read must retain every possible value.
  type Constraint = typewright::rust::dom::core::constrain_boolean_or_dom_string_parameters::ConstrainBooleanOrDomStringParameters;
  type Timing = typewright::rust::dom::animation::optional_effect_timing::OptionalEffectTiming;
  type Flag = typewright::rust::string_or_boolean::StringOrBoolean;
  type Duration = typewright::rust::string_or_number::StringOrNumber;
  let module = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let mode = b.literal(typewright::rust::dom::core::request_mode::RequestMode::Cors);
      let values = Constraint::new()
        .exact(&b.boolean(true))
        .ideal(&mode)
        .build()?;
      let values = b.constant("values", &values)?;
      let exact: typewright::rust::ex::Ex<'_, typewright::rust::or_undefined::OrUndefined<Flag>> =
        typewright::rust::dom::core::constrain_boolean_or_dom_string_parameters::ConstrainBooleanOrDomStringParametersMembers::exact(&*values)?;
      b.constant("exact", &exact)?;
      b.constant("fast", &Timing::new().duration(&b.number(12.0)).build()?)?;
      b.constant(
        "automatic",
        &Timing::new().duration(&b.string("auto")).build()?,
      )?;
      let forward =
        b.void_arrow2::<Flag, Duration, _>(["flag", "duration"], |h, flag, duration| {
          let caps =
            typewright::rust::dom::media::media_track_capabilities::MediaTrackCapabilities::new()
              .echo_cancellation(&h.array(flag, &[])?)
              .build()?;
          h.constant("caps", &caps)?;
          h.constant("timing", &Timing::new().duration(duration).build()?)?;
          std::result::Result::Ok(())
        })?;
      b.constant("forward", &forward)?;
      std::result::Result::Ok(())
    },
  )?;
  let artifact = typewright::domain::compile_native::compile_native(module.module());
  std::assert_eq!(
    artifact.ts(),
    "(function () {\n  const values = ({ exact: true, ideal: 'cors' } as ConstrainBooleanOrDOMStringParameters);\n  const exact = values.exact;\n  const fast: OptionalEffectTiming = ({ duration: 12 } as OptionalEffectTiming);\n  const automatic: OptionalEffectTiming = ({ duration: 'auto' } as OptionalEffectTiming);\n  const forward = (flag: string | boolean, duration: string | number): void => {\n    const caps = ({ echoCancellation: [flag] } as MediaTrackCapabilities);\n    const timing: OptionalEffectTiming = ({ duration: duration } as OptionalEffectTiming);\n  };\n})();\n"
  );
  crate::corpus_typed::emit_typed("member_mixed_primitives", module.module())?;
  std::result::Result::Ok(())
}

#[test]
fn boolean_dictionary_arguments_round_trip_through_media_constraints()
-> std::result::Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: set media constraints with booleans, dictionaries and a typed union read in an arrow.
  // Justification: a caller can give either alternative and forward a value that could be either.
  type Track = typewright::rust::dom::media::media_track_constraints::MediaTrackConstraints;
  type Stream = typewright::rust::dom::media::media_stream_constraints::MediaStreamConstraints;
  type Constraint =
    typewright::rust::dom::core::constrain_boolean_parameters::ConstrainBooleanParameters;
  type TrackOrFlag = typewright::rust::value_or_boolean::ValueOrBoolean<Track>;
  let module = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let filter = Constraint::new().ideal(&b.boolean(true)).build()?;
      let track = Track::new().noise_suppression(&filter).build()?;
      let stream = Stream::new()
        .audio(&track)
        .video(&b.boolean(false))
        .build()?;
      let stream = b.constant("stream", &stream)?;
      let audio: typewright::rust::ex::Ex<'_, typewright::rust::or_undefined::OrUndefined<TrackOrFlag>> =
        typewright::rust::dom::media::media_stream_constraints::MediaStreamConstraintsMembers::audio(&*stream)?;
      b.constant("audio", &audio)?;
      let forward = b.void_arrow1::<TrackOrFlag, _>("value", |h, value| {
        h.constant("copy", &Stream::new().audio(value).build()?)?;
        std::result::Result::Ok(())
      })?;
      b.constant("forward", &forward)?;
      std::result::Result::Ok(())
    },
  )?;
  let artifact = typewright::domain::compile_native::compile_native(module.module());
  std::assert_eq!(
    artifact.ts(),
    "(function () {\n  const stream = ({ audio: ({ noiseSuppression: ({ ideal: true } as ConstrainBooleanParameters) } as MediaTrackConstraints), video: false } as MediaStreamConstraints);\n  const audio = stream.audio;\n  const forward = (value: MediaTrackConstraints | boolean): void => {\n    const copy = ({ audio: value } as MediaStreamConstraints);\n  };\n})();\n"
  );
  crate::corpus_typed::emit_typed("member_boolean_dictionary", module.module())?;
  std::result::Result::Ok(())
}

#[test]
fn css_numeric_arms_and_their_subtypes_keep_the_css_type()
-> std::result::Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: set a timing field from a number, a CSSUnitValue and a union, then pass a union to a rest argument.
  // Justification: a CSS numeric subtype passes as a numeric value and its union keeps both alternatives in print.
  type Timing = typewright::rust::dom::animation::computed_effect_timing::ComputedEffectTiming;
  type Unit = typewright::rust::dom::css::css_unit_value::CssUnitValue;
  type Numeric = typewright::rust::number_or_css_numeric_value::NumberOrCssNumericValue;
  let module = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let measure = b.void_arrow2::<Unit, Numeric, _>(["unit", "value"], |h, unit, value| {
        let timing = Timing::new()
          .start_time(&h.number(1.0))
          .active_duration(unit)
          .local_time(value)
          .build()?;
        h.constant("timing", &timing)?;
        let sum = typewright::rust::dom::css::css_numeric_value::CssNumericValueMembers::add(
          &**unit,
          &[value],
        )?;
        h.constant("sum", &sum)?;
        std::result::Result::Ok(())
      })?;
      b.constant("measure", &measure)?;
      std::result::Result::Ok(())
    },
  )?;
  let artifact = typewright::domain::compile_native::compile_native(module.module());
  std::assert_eq!(
    artifact.ts(),
    "(function () {\n  const measure = (unit: CSSUnitValue, value: number | CSSNumericValue): void => {\n    const timing: ComputedEffectTiming = ({ activeDuration: unit, localTime: value, startTime: 1 } as ComputedEffectTiming);\n    const sum = unit.add(value);\n  };\n})();\n"
  );
  crate::corpus_typed::emit_typed("member_css_numeric_union", module.module())?;
  std::result::Result::Ok(())
}

#[test]
fn url_parsing_accepts_both_arms_and_a_string_literal()
-> std::result::Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: parse and test URLs with both argument orders, a forwarded union and an omitted base.
  // Justification: the URL parser accepts either arm without granting a script or navigation capability.
  type Url = typewright::rust::dom::net::url::Url;
  type Address = typewright::rust::string_or_url::StringOrUrl;
  let module = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let inspect = b.void_arrow2::<Url, Address, _>(["base", "address"], |h, base, address| {
        let class = h.class_of::<Url>()?;
        let parsed = class.parse(&h.string("path"), &**base)?;
        h.constant("parsed", &parsed)?;
        let valid = class.can_parse(base, &**address)?;
        h.constant("valid", &valid)?;
        let literal = h.literal(typewright::rust::dom::core::request_mode::RequestMode::Cors);
        h.constant(
          "relative",
          &class.can_parse(&literal, std::option::Option::None)?,
        )?;
        std::result::Result::Ok(())
      })?;
      b.constant("inspect", &inspect)?;
      std::result::Result::Ok(())
    },
  )?;
  let artifact = typewright::domain::compile_native::compile_native(module.module());
  std::assert_eq!(
    artifact.ts(),
    "(function () {\n  const inspect = (base: URL, address: string | URL): void => {\n    const parsed = URL.parse('path', base);\n    const valid = URL.canParse(base, address);\n    const relative = URL.canParse('cors');\n  };\n})();\n"
  );
  crate::corpus_typed::emit_typed("member_string_or_url", module.module())?;
  std::result::Result::Ok(())
}

#[test]
fn send_beacon_accepts_a_url_without_a_body()
-> std::result::Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: pass a URL object to the page navigator and read its boolean result.
  // Justification: the destination maps even though the optional BodyInit still waits for its marker.
  type Url = typewright::rust::dom::net::url::Url;
  let module = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let send = b.void_arrow1::<Url, _>("destination", |h, destination| {
        let queued = typewright::rust::dom::window::navigator::NavigatorMembers::send_beacon(
          &h.navigator()?,
          destination,
        )?;
        h.constant("queued", &queued)?;
        std::result::Result::Ok(())
      })?;
      b.constant("send", &send)?;
      std::result::Result::Ok(())
    },
  )?;
  let artifact = typewright::domain::compile_native::compile_native(module.module());
  std::assert_eq!(
    artifact.ts(),
    "(function () {\n  const send = (destination: URL): void => {\n    const queued = navigator.sendBeacon(destination);\n  };\n})();\n"
  );
  crate::corpus_typed::emit_typed("member_url_beacon", module.module())?;
  std::result::Result::Ok(())
}

#[test]
fn member_collections() -> Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: read generic members through base and derived traits, guard both missing values and consume a promised list.
  // Justification: exact callback parameters, method names and the distinction between null and undefined survive printing.
  type Children = typewright::rust::dom::core::node_list_of::NodeListOf<Child>;
  type Child = typewright::rust::dom::core::child_node::ChildNode;
  type Input = typewright::rust::dom::html::html_input_element::HtmlInputElement;
  type Select = typewright::rust::dom::html::html_select_element::HtmlSelectElement;
  let module = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let doc = b.document();
      let list = b.constant(
        "children",
        &typewright::rust::dom::core::node::NodeMembers::child_nodes(&*doc)?,
      )?;
      let visit = b.void_arrow3::<Child, typewright::rust::ts_number::TsNumber, Children, _>(
        ["node", "index", "parent"],
        |h, _, index, parent| {
          let item = h.constant("item", &parent.item(index)?)?;
          h.guard_not_null(&item)?;
          let slot = h.constant("slot", &parent.index(index))?;
          h.guard_defined(&slot)?;
          h.constant(
            "length",
            &typewright::rust::dom::core::node_list::NodeListMembers::length(&**parent)?,
          )?;
          Ok(())
        },
      )?;
      b.run(&list.for_each(&visit)?)?;
      let forms = typewright::rust::dom::core::document::DocumentMembers::forms(&*doc)?;
      let form =
        typewright::rust::dom::core::html_collection_of::HtmlCollectionOfMembers::named_item(
          &forms,
          &b.string("search"),
        )?;
      b.constant("form", &form)?;
      b.constant(
        "embeds",
        &typewright::rust::dom::core::document::DocumentMembers::embeds(&*doc)?,
      )?;
      b.constant(
        "images",
        &typewright::rust::dom::core::document::DocumentMembers::images(&*doc)?,
      )?;
      b.constant(
        "plugins",
        &typewright::rust::dom::core::document::DocumentMembers::plugins(&*doc)?,
      )?;
      b.constant(
        "scripts",
        &typewright::rust::dom::core::document::DocumentMembers::scripts(&*doc)?,
      )?;
      b.constant(
        "named",
        &typewright::rust::dom::core::document::DocumentMembers::get_elements_by_name(
          &*doc,
          &b.string("field"),
        )?,
      )?;
      b.constant(
        "matches",
        &typewright::rust::dom::core::document::DocumentMembers::get_elements_by_class_name(
          &*doc,
          &b.string("match"),
        )?,
      )?;
      let button = typewright::rust::dom::core::document::DocumentMembers::create_element(
        &*doc,
        typewright::rust::dom::tags::ButtonTag,
      )?;
      b.constant(
        "buttonLabels",
        &typewright::rust::dom::html::html_button_element::HtmlButtonElementMembers::labels(
          &button,
        )?,
      )?;
      let meter = typewright::rust::dom::core::document::DocumentMembers::create_element(
        &*doc,
        typewright::rust::dom::tags::MeterTag,
      )?;
      b.constant(
        "meterLabels",
        &typewright::rust::dom::html::html_meter_element::HtmlMeterElementMembers::labels(&meter)?,
      )?;
      let output = typewright::rust::dom::core::document::DocumentMembers::create_element(
        &*doc,
        typewright::rust::dom::tags::OutputTag,
      )?;
      b.constant(
        "outputLabels",
        &typewright::rust::dom::html::html_output_element::HtmlOutputElementMembers::labels(
          &output,
        )?,
      )?;
      let progress = typewright::rust::dom::core::document::DocumentMembers::create_element(
        &*doc,
        typewright::rust::dom::tags::ProgressTag,
      )?;
      b.constant(
        "progressLabels",
        &typewright::rust::dom::html::html_progress_element::HtmlProgressElementMembers::labels(
          &progress,
        )?,
      )?;
      let select = typewright::rust::dom::core::document::DocumentMembers::create_element(
        &*doc,
        typewright::rust::dom::tags::SelectTag,
      )?;
      b.constant(
        "selectLabels",
        &typewright::rust::dom::html::html_select_element::HtmlSelectElementMembers::labels(
          &select,
        )?,
      )?;
      let textarea = typewright::rust::dom::core::document::DocumentMembers::create_element(
        &*doc,
        typewright::rust::dom::tags::TextAreaTag,
      )?;
      b.constant(
        "textLabels",
        &typewright::rust::dom::html::html_text_area_element::HtmlTextAreaElementMembers::labels(
          &textarea,
        )?,
      )?;
      let datalist = typewright::rust::dom::core::document::DocumentMembers::create_element(
        &*doc,
        typewright::rust::dom::tags::DataListTag,
      )?;
      b.constant(
        "options",
        &typewright::rust::dom::html::html_data_list_element::HtmlDataListElementMembers::options(
          &datalist,
        )?,
      )?;
      let table = typewright::rust::dom::core::document::DocumentMembers::create_element(
        &*doc,
        typewright::rust::dom::tags::TableTag,
      )?;
      b.constant(
        "rows",
        &typewright::rust::dom::html::html_table_element::HtmlTableElementMembers::rows(&table)?,
      )?;
      b.constant(
        "bodies",
        &typewright::rust::dom::html::html_table_element::HtmlTableElementMembers::t_bodies(
          &table,
        )?,
      )?;
      let tr = typewright::rust::dom::core::document::DocumentMembers::create_element(
        &*doc,
        typewright::rust::dom::tags::TrTag,
      )?;
      b.constant(
        "cells",
        &typewright::rust::dom::html::html_table_row_element::HtmlTableRowElementMembers::cells(
          &tr,
        )?,
      )?;
      let tbody = typewright::rust::dom::core::document::DocumentMembers::create_element(
        &*doc,
        typewright::rust::dom::tags::TBodyTag,
      )?;
      b.constant("sectionRows", &typewright::rust::dom::html::html_table_section_element::HtmlTableSectionElementMembers::rows(&tbody)?)?;
      let div = typewright::rust::dom::core::document::DocumentMembers::create_element(
        &*doc,
        typewright::rust::dom::tags::DivTag,
      )?;
      b.constant(
        "descendants",
        &typewright::rust::dom::core::element::ElementMembers::get_elements_by_class_name(
          &div,
          &b.string("match"),
        )?,
      )?;
      type PromisedChildren = typewright::rust::promise::Promise<Children>;
      let inspect = b.void_arrow3::<Input, Select, PromisedChildren, _>(
        ["input", "select", "promised"],
        |h, input, select, promised| {
          let labels = typewright::rust::dom::html::html_input_element::HtmlInputElementMembers::labels(&**input)?;
          let labels = h.constant("labels", &labels)?;
          h.guard_not_null(&labels)?;
          let options = typewright::rust::dom::html::html_select_element::HtmlSelectElementMembers::selected_options(&**select)?;
          h.constant("first", &options.item(&h.number(0.0))?)?;
          h.constant("second", &options.index(&h.number(1.0)))?;
          let handler = h.void_arrow1::<Children, _>("resolved", |body, resolved| {
            body.run(&resolved.for_each(&visit)?)
          })?;
          h.run(&promised.then(&handler)?)
        },
      )?;
      b.constant("inspect", &inspect)?;
      Ok(())
    },
  )?;
  let artifact = typewright::domain::compile_native::compile_native(module.module());
  crate::corpus_typed::emit_typed("member_collections", module.module())?;
  assert_eq!(
    artifact.ts(),
    r#"(function () {
  const children = document.childNodes;
  children.forEach((node: ChildNode, index: number, parent: NodeListOf< ChildNode>): void => {
    const item = parent.item(index);
    if (item === null) {
      return;
    }
    const slot = parent[index];
    if (slot === undefined) {
      return;
    }
    const length = parent.length;
  });
  const form = document.forms.namedItem('search');
  const embeds = document.embeds;
  const images = document.images;
  const plugins = document.plugins;
  const scripts = document.scripts;
  const named = document.getElementsByName('field');
  const matches = document.getElementsByClassName('match');
  const buttonLabels = document.createElement('button').labels;
  const meterLabels = document.createElement('meter').labels;
  const outputLabels = document.createElement('output').labels;
  const progressLabels = document.createElement('progress').labels;
  const selectLabels = document.createElement('select').labels;
  const textLabels = document.createElement('textarea').labels;
  const options = document.createElement('datalist').options;
  const rows = document.createElement('table').rows;
  const bodies = document.createElement('table').tBodies;
  const cells = document.createElement('tr').cells;
  const sectionRows = document.createElement('tbody').rows;
  const descendants = document.createElement('div').getElementsByClassName('match');
  const inspect = (input: HTMLInputElement, select: HTMLSelectElement, promised: Promise< NodeListOf< ChildNode>>): void => {
    const labels = input.labels;
    if (labels === null) {
      return;
    }
    const first = select.selectedOptions.item(0);
    const second = select.selectedOptions[1];
    promised.then((resolved: NodeListOf< ChildNode>): void => {
      resolved.forEach((node: ChildNode, index: number, parent: NodeListOf< ChildNode>): void => {
        const item = parent.item(index);
        if (item === null) {
          return;
        }
        const slot = parent[index];
        if (slot === undefined) {
          return;
        }
        const length = parent.length;
      });
    });
  };
})();
"#
  );
  Ok(())
}

#[test]
fn a_collection_read_keeps_its_receiver_and_index_in_scope() {
  // Test: consume an item and an index read after the arrow that introduced the list or the index has closed.
  // Justification: each missing-value wrapper must carry all references used by the underlying read.
  type List = typewright::rust::dom::core::node_list_of::NodeListOf<
    typewright::rust::dom::core::child_node::ChildNode,
  >;
  for receiver in [true, false] {
    let result = typewright::rust::script::Script::iife(
      typewright::domain::artifact::script_kind::ScriptKind::Classic,
      typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
      |b| {
        let mut escaped_item = None;
        let mut escaped_slot = None;
        let outer = typewright::rust::dom::core::node::NodeMembers::child_nodes(&*b.document())?;
        let _arrow = b.void_arrow2::<List, typewright::rust::ts_number::TsNumber, _>(
          ["list", "index"],
          |h, list, index| {
            if receiver {
              escaped_item = Some(list.item(&h.number(0.0))?);
            } else {
              escaped_slot = Some(outer.index(index));
            }
            Ok(())
          },
        )?;
        if let Some(item) = escaped_item {
          b.constant("item", &item)?;
        }
        if let Some(slot) = escaped_slot {
          b.constant("slot", &slot)?;
        }
        Ok(())
      },
    );
    assert_eq!(
      result,
      Err(typewright::error::build_error::BuildError::OutOfScope {
        ident: if receiver { "list" } else { "index" }.to_owned()
      })
    );
  }
}

#[test]
fn algorithm_hash_dictionaries() -> Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: build all four newly reachable dictionaries, read each hash, and set and read both optional lengths.
  // Justification: both input arms, dictionary subtypes and a forwarded union must print with the declared field types.
  type Algorithm = typewright::rust::dom::crypto::algorithm::Algorithm;
  type Union = typewright::rust::string_or_algorithm::StringOrAlgorithm;
  type Import = typewright::rust::dom::crypto::hmac_import_params::HmacImportParams;
  type Gen = typewright::rust::dom::crypto::hmac_key_gen_params::HmacKeyGenParams;
  type Ec = typewright::rust::dom::crypto::ecdsa_params::EcdsaParams;
  type Rsa = typewright::rust::dom::crypto::rsa_hashed_import_params::RsaHashedImportParams;
  let module = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let inspect = b.void_arrow1::<Union, _>("identifier", |h, identifier| {
        let sha = h.string("SHA-256");
        let name = h.string("HMAC");
        let len = h.number(256.0);
        let base = h.constant("algorithm", &Algorithm::new(&sha).build()?)?;
        let rsa = h.constant("rsa", &Rsa::new(&h.string("RSA-PSS"), &sha).build()?)?;
        let ec = h.constant("ec", &Ec::new(&h.string("ECDSA"), &base).build()?)?;
        let import = h.constant("importParams", &Import::new(&name, identifier).length(&len).build()?)?;
        let key_gen = h.constant("gen", &Gen::new(&name, &rsa).length(&len).build()?)?;
        h.constant("rsaHash", &typewright::rust::dom::crypto::rsa_hashed_import_params::RsaHashedImportParamsMembers::hash(&*rsa)?)?;
        h.constant("ecHash", &typewright::rust::dom::crypto::ecdsa_params::EcdsaParamsMembers::hash(&*ec)?)?;
        h.constant("importHash", &typewright::rust::dom::crypto::hmac_import_params::HmacImportParamsMembers::hash(&*import)?)?;
        h.constant("importLength", &typewright::rust::dom::crypto::hmac_import_params::HmacImportParamsMembers::length(&*import)?)?;
        h.constant("genHash", &typewright::rust::dom::crypto::hmac_key_gen_params::HmacKeyGenParamsMembers::hash(&*key_gen)?)?;
        h.constant("genLength", &typewright::rust::dom::crypto::hmac_key_gen_params::HmacKeyGenParamsMembers::length(&*key_gen)?)?;
        Ok(())
      })?;
      b.constant("inspect", &inspect)?;
      Ok(())
    },
  )?;
  crate::corpus_typed::emit_typed("member_algorithm_hash", module.module())?;
  assert_eq!(
    typewright::domain::compile_native::compile_native(module.module()).ts(),
    r#"(function () {
  const inspect = (identifier: string | Algorithm): void => {
    const algorithm = ({ name: 'SHA-256' } as Algorithm);
    const rsa = ({ name: 'RSA-PSS', hash: 'SHA-256' } as RsaHashedImportParams);
    const ec = ({ name: 'ECDSA', hash: algorithm } as EcdsaParams);
    const importParams = ({ name: 'HMAC', hash: identifier, length: 256 } as HmacImportParams);
    const gen = ({ name: 'HMAC', hash: rsa, length: 256 } as HmacKeyGenParams);
    const rsaHash = rsa.hash;
    const ecHash = ec.hash;
    const importHash = importParams.hash;
    const importLength = importParams.length;
    const genHash = gen.hash;
    const genLength = gen.length;
  };
})();
"#
  );
  Ok(())
}

#[test]
fn algorithm_certificate() -> Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: pass a generated Algorithm descendant to the page-only static and bind its promised certificate.
  // Justification: the algorithm is platform data and the whole result has an exact Rust marker.
  type Peer = typewright::rust::dom::webrtc::rtc_peer_connection::RtcPeerConnection;
  type Ec = typewright::rust::dom::crypto::ec_key_gen_params::EcKeyGenParams;
  type Certificate = typewright::rust::dom::webrtc::rtc_certificate::RtcCertificate;
  let module = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let options = Ec::new(&b.string("ECDSA"), &b.string("P-256")).build()?;
      let options = b.constant("options", &options)?;
      let result: typewright::rust::ex::Ex<'_, typewright::rust::promise::Promise<Certificate>> =
        b.class_of::<Peer>()?.generate_certificate(&options)?;
      b.constant("certificate", &result)?;
      Ok(())
    },
  )?;
  crate::corpus_typed::emit_typed("member_algorithm_certificate", module.module())?;
  assert_eq!(
    typewright::domain::compile_native::compile_native(module.module()).ts(),
    r#"(function () {
  const options = ({ name: 'ECDSA', namedCurve: 'P-256' } as EcKeyGenParams);
  const certificate = RTCPeerConnection.generateCertificate(options);
})();
"#
  );
  Ok(())
}

#[test]
fn finite_overloads_print_only_the_supplied_tuple()
-> Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: send each supported range and scroll width, both connect destinations and both cookie inputs.
  // Justification: the Rust method selects the native signature, printed argument order and exact return.
  type Input = typewright::rust::dom::html::html_input_element::HtmlInputElement;
  type Node = typewright::rust::dom::webaudio::audio_node::AudioNode;
  type Param = typewright::rust::dom::webaudio::audio_param::AudioParam;
  type Store = typewright::rust::dom::net::cookie_store::CookieStore;
  let module = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let edit = b.void_arrow1::<Input,_>("input", |h,input| {
        let text=h.string("abc");
        let start=h.number(1.0);
        let end=h.number(4.0);
        let mode=h.literal(typewright::rust::dom::html::selection_mode::SelectionMode::Preserve);
        h.run(&typewright::rust::dom::html::html_input_element::HtmlInputElementMembers::set_range_text_1(&**input,&text)?)?;
        h.run(&typewright::rust::dom::html::html_input_element::HtmlInputElementMembers::set_range_text_3(&**input,&text,&start,&end)?)?;
        h.run(&typewright::rust::dom::html::html_input_element::HtmlInputElementMembers::set_range_text_4(&**input,&text,&start,&end,&mode)?)?;
        h.run(&typewright::rust::dom::core::element::ElementMembers::scroll_to_0(&**input)?)?;
        let options=typewright::rust::dom::core::scroll_to_options::ScrollToOptions::new().build()?;
        h.run(&typewright::rust::dom::core::element::ElementMembers::scroll_to_1(&**input,&options)?)?;
        h.run(&typewright::rust::dom::core::element::ElementMembers::scroll_to_2(&**input,&start,&end)?)?;
        Ok(())
      })?;
      b.constant("edit", &edit)?;
      let connect = b.void_arrow3::<Node, Node, Param, _>(
        ["source", "node", "param"],
        |h, source, node, param| {
          let connected: typewright::rust::ex::Ex<'_, Node> =
            typewright::rust::dom::webaudio::audio_node::AudioNodeMembers::connect_1_node(
              &**source, node,
            )?;
          h.constant("connected", &connected)?;
          let wired: typewright::rust::ex::Ex<'_, typewright::rust::ts_void::TsVoid> =
            typewright::rust::dom::webaudio::audio_node::AudioNodeMembers::connect_1_param(
              &**source, param,
            )?;
          h.run(&wired)?;
          Ok(())
        },
      )?;
      b.constant("connect", &connect)?;
      let remove = b.void_arrow1::<Store, _>("store", |h, store| {
        let name = h.string("sid");
        let options =
          typewright::rust::dom::net::cookie_store_delete_options::CookieStoreDeleteOptions::new(
            &name,
          )
          .build()?;
        h.run(
          &typewright::rust::dom::net::cookie_store::CookieStoreMembers::delete_1_string(
            &**store, &name,
          )?,
        )?;
        h.run(
          &typewright::rust::dom::net::cookie_store::CookieStoreMembers::delete_1_options(
            &**store, &options,
          )?,
        )?;
        Ok(())
      })?;
      b.constant("remove", &remove)?;
      Ok(())
    },
  )?;
  let artifact = typewright::domain::compile_native::compile_native(module.module());
  std::assert_eq!(
    artifact.ts(),
    r#"(function () {
  const edit = (input: HTMLInputElement): void => {
    input.setRangeText('abc');
    input.setRangeText('abc', 1, 4);
    input.setRangeText('abc', 1, 4, 'preserve');
    input.scrollTo();
    input.scrollTo(({} as ScrollToOptions));
    input.scrollTo(1, 4);
  };
  const connect = (source: AudioNode, node: AudioNode, param: AudioParam): void => {
    const connected = source.connect(node);
    source.connect(param);
  };
  const remove = (store: CookieStore): void => {
    store.delete('sid');
    store.delete(({ name: 'sid' } as CookieStoreDeleteOptions));
  };
})();
"#
  );
  crate::corpus_typed::emit_typed("member_finite_overloads", module.module())?;
  Ok(())
}

#[test]
fn url_pattern_test_accepts_both_input_arms_and_a_base()
-> std::result::Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: test a URL pattern against a string, a built URLPatternInit, a string-literal enum, a forwarded union with a
  // string base, a URL base with the input left out, and no argument.
  // Justification: either arm and the union pass where lib.dom declares `URLPatternInput`, an input left out before a
  // given base prints `undefined`, and a pattern only matches, so no navigation opens.
  type Pattern = typewright::rust::dom::net::url_pattern::UrlPattern;
  type Input = typewright::rust::string_or_url_pattern_init::StringOrUrlPatternInit;
  type Init = typewright::rust::dom::core::url_pattern_init::UrlPatternInit;
  type Url = typewright::rust::dom::net::url::Url;
  let module = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let check = b.void_arrow3::<Pattern, Input, Url, _>(
        ["pattern", "input", "base"],
        |h, pattern, input, base| {
          let parts = h.constant(
            "parts",
            &Init::new().pathname(&h.string("/books/:id")).build()?,
          )?;
          h.constant(
            "byText",
            &typewright::rust::dom::net::url_pattern::UrlPatternMembers::test(
              &**pattern,
              &h.string("https://example.com/books/1"),
              std::option::Option::None,
            )?,
          )?;
          h.constant(
            "byParts",
            &typewright::rust::dom::net::url_pattern::UrlPatternMembers::test(
              &**pattern,
              &*parts,
              std::option::Option::None,
            )?,
          )?;
          h.constant(
            "byLiteral",
            &typewright::rust::dom::net::url_pattern::UrlPatternMembers::test(
              &**pattern,
              &h.literal(typewright::rust::dom::core::request_mode::RequestMode::Cors),
              std::option::Option::None,
            )?,
          )?;
          h.constant(
            "forwarded",
            &typewright::rust::dom::net::url_pattern::UrlPatternMembers::test(
              &**pattern,
              &**input,
              &h.string("https://example.com"),
            )?,
          )?;
          h.constant(
            "baseOnly",
            &typewright::rust::dom::net::url_pattern::UrlPatternMembers::test(
              &**pattern,
              std::option::Option::None,
              &**base,
            )?,
          )?;
          h.constant(
            "bare",
            &typewright::rust::dom::net::url_pattern::UrlPatternMembers::test(
              &**pattern,
              std::option::Option::None,
              std::option::Option::None,
            )?,
          )?;
          std::result::Result::Ok(())
        },
      )?;
      b.constant("check", &check)?;
      std::result::Result::Ok(())
    },
  )?;
  let artifact = typewright::domain::compile_native::compile_native(module.module());
  std::assert_eq!(
    artifact.ts(),
    r#"(function () {
  const check = (pattern: URLPattern, input: string | URLPatternInit, base: URL): void => {
    const parts = ({ pathname: '/books/:id' } as URLPatternInit);
    const byText = pattern.test('https://example.com/books/1');
    const byParts = pattern.test(parts);
    const byLiteral = pattern.test('cors');
    const forwarded = pattern.test(input, 'https://example.com');
    const baseOnly = pattern.test(undefined, base);
    const bare = pattern.test();
  };
})();
"#
  );
  crate::corpus_typed::emit_typed("member_url_pattern_input", module.module())?;
  std::result::Result::Ok(())
}

#[test]
fn overloaded_constructors_print_new_of_the_supplied_tuple()
-> Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: construct through every width the generator offers: both of `OfflineAudioContext`, of `CSSRotate` and
  // of `MediaStream`, the two `size` widths of `ImageData` and the one mapped width of `KeyframeEffect`, the value's
  // type inferred or named, each held in a `const`; the audit projection types each `const` as its class.
  // Justification: a width prints `new` of its class with exactly the operands supplied, in declared order, so
  // TypeScript resolves the overload the Rust function names (the oracle's corpus and the pinned compiler check
  // that), and the value is the class's own type.
  type Context = typewright::rust::dom::webaudio::offline_audio_context::OfflineAudioContext;
  type Rotate = typewright::rust::dom::css::css_rotate::CssRotate;
  type Numeric = typewright::rust::dom::css::css_numeric_value::CssNumericValue;
  type Stream = typewright::rust::dom::media::media_stream::MediaStream;
  type Image = typewright::rust::dom::canvas::image_data::ImageData;
  type Effect = typewright::rust::dom::animation::keyframe_effect::KeyframeEffect;
  let module = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let length = b.constant("length", &b.number(44100.0))?;
      let context = b.construct(Context::new_3(&b.number(2.0), &length, &b.number(48000.0)))?;
      b.constant("context", &context)?;
      let options =
        typewright::rust::dom::webaudio::offline_audio_context_options::OfflineAudioContextOptions::new(
          &b.number(44100.0),
          &b.number(48000.0),
        )
        .build()?;
      let offline = b.construct::<Context>(Context::new_1(&options))?;
      b.constant("offline", &offline)?;
      let rotate = b.void_arrow1::<Numeric, _>("angle", |h, angle| {
        let turned = h.construct(Rotate::new_1(angle))?;
        h.constant("turned", &turned)?;
        let tilted = h.construct::<Rotate>(Rotate::new_4(
          &h.number(1.0),
          &h.number(2.0),
          &h.number(3.0),
          angle,
        ))?;
        h.constant("tilted", &tilted)?;
        Ok(())
      })?;
      b.constant("rotate", &rotate)?;
      let copy = b.void_arrow1::<Stream, _>("stream", |h, stream| {
        let cloned = h.construct(Stream::new_1_stream(stream))?;
        h.constant("cloned", &cloned)?;
        let tracks =
          typewright::rust::dom::media::media_stream::MediaStreamMembers::get_tracks(&**stream)?;
        let gathered = h.construct::<Stream>(Stream::new_1_tracks(&tracks))?;
        h.constant("gathered", &gathered)?;
        Ok(())
      })?;
      b.constant("copy", &copy)?;
      let pixels = b.construct(Image::new_2_size(&b.number(4.0), &b.number(3.0)))?;
      b.constant("pixels", &pixels)?;
      let settings =
        typewright::rust::dom::canvas::image_data_settings::ImageDataSettings::new().build()?;
      let settled =
        b.construct::<Image>(Image::new_3_size(&b.number(4.0), &b.number(3.0), &settings))?;
      b.constant("settled", &settled)?;
      let effect = b.void_arrow1::<Effect, _>("source", |h, source| {
        let copied = h.construct(Effect::new_1(source))?;
        h.constant("copied", &copied)?;
        Ok(())
      })?;
      b.constant("effect", &effect)?;
      Ok(())
    },
  )?;
  let artifact = typewright::domain::compile_native::compile_native(module.module());
  std::assert_eq!(
    artifact.ts(),
    r#"(function () {
  const length = 44100;
  const context = new OfflineAudioContext(2, length, 48000);
  const offline = new OfflineAudioContext(({ length: 44100, sampleRate: 48000 } as OfflineAudioContextOptions));
  const rotate = (angle: CSSNumericValue): void => {
    const turned = new CSSRotate(angle);
    const tilted = new CSSRotate(1, 2, 3, angle);
  };
  const copy = (stream: MediaStream): void => {
    const cloned = new MediaStream(stream);
    const gathered = new MediaStream(stream.getTracks());
  };
  const pixels = new ImageData(4, 3);
  const settled = new ImageData(4, 3, ({} as ImageDataSettings));
  const effect = (source: KeyframeEffect): void => {
    const copied = new KeyframeEffect(source);
  };
})();
"#
  );
  let audit = artifact.audit_ts();
  for line in [
    "  const context: OfflineAudioContext = new OfflineAudioContext(2, length, 48000);\n",
    "  const offline: OfflineAudioContext = new OfflineAudioContext(",
    "    const turned: CSSRotate = new CSSRotate(angle);\n",
    "    const tilted: CSSRotate = new CSSRotate(1, 2, 3, angle);\n",
    "    const cloned: MediaStream = new MediaStream(stream);\n",
    "    const gathered: MediaStream = new MediaStream(stream.getTracks());\n",
    "  const pixels: ImageData = new ImageData(4, 3);\n",
    "  const settled: ImageData = new ImageData(4, 3, ({} as ImageDataSettings));\n",
    "    const copied: KeyframeEffect = new KeyframeEffect(source);\n",
  ] {
    std::assert!(
      audit.contains(line),
      "the audit projection lacks {line:?}:\n{audit}"
    );
  }
  crate::corpus_typed::emit_typed("member_constructors", module.module())?;
  Ok(())
}

#[test]
fn url_pattern_constructors_print_new_of_each_supplied_width()
-> Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: construct a `URLPattern` through each width its mapped input opens: the input alone, the input and a base
  // URL, the input and options, and all three; each held in a `const`, typed as the class in the audit projection.
  // Justification: the two width-two constructors tie, so each carries its reviewed label (`url`, `options`); each
  // prints `new URLPattern` with exactly its operands, in declared order, so TypeScript resolves the overload the
  // Rust function names (the oracle's corpus and the pinned compiler check that).
  type Pattern = typewright::rust::dom::net::url_pattern::UrlPattern;
  let module = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let options = typewright::rust::dom::net::url_pattern_options::UrlPatternOptions::new()
        .ignore_case(&b.boolean(true))
        .build()?;
      let options = b.constant("options", &options)?;
      let only = b.construct(Pattern::new_1(&b.string("/books/*")))?;
      b.constant("only", &only)?;
      let based = b.construct(Pattern::new_2_url(
        &b.string("/books/*"),
        &b.string("https://example.com"),
      ))?;
      b.constant("based", &based)?;
      let folded = b.construct(Pattern::new_2_options(&b.string("/books/*"), &options))?;
      b.constant("folded", &folded)?;
      let all = b.construct::<Pattern>(Pattern::new_3(
        &b.string("/books/*"),
        &b.string("https://example.com"),
        &options,
      ))?;
      b.constant("all", &all)?;
      Ok(())
    },
  )?;
  let artifact = typewright::domain::compile_native::compile_native(module.module());
  std::assert_eq!(
    artifact.ts(),
    r#"(function () {
  const options = ({ ignoreCase: true } as URLPatternOptions);
  const only = new URLPattern('/books/*');
  const based = new URLPattern('/books/*', 'https://example.com');
  const folded = new URLPattern('/books/*', options);
  const all = new URLPattern('/books/*', 'https://example.com', options);
})();
"#
  );
  let audit = artifact.audit_ts();
  for line in [
    "  const only: URLPattern = new URLPattern('/books/*');\n",
    "  const based: URLPattern = new URLPattern('/books/*', 'https://example.com');\n",
    "  const folded: URLPattern = new URLPattern('/books/*', options);\n",
    "  const all: URLPattern = new URLPattern('/books/*', 'https://example.com', options);\n",
  ] {
    std::assert!(
      audit.contains(line),
      "the audit projection lacks {line:?}:\n{audit}"
    );
  }
  crate::corpus_typed::emit_typed("member_url_pattern_constructors", module.module())?;
  Ok(())
}

// The typed text door's program, shared with the Boa vector.
#[path = "../fixtures/plain_text.rs"]
mod plain_text;

#[test]
fn the_text_door_writes_text_to_a_paragraph_and_a_span()
-> Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: the shared program finds a `p` and a `span` by their tag keys, guards each non-null, and writes each one's
  // text with `set_text_content`; it prints `greeting.textContent = '<b>x</b>';` and `state.textContent = 'saved';`,
  // the JavaScript is the same text, and the audit projection types each lookup as its element or null.
  // Justification: the door must print lib.dom.d.ts's own assignment, once per write, on exactly the element it was
  // given, and the corpus pair lets the oracle and the pinned compiler check that text independently.
  let module = plain_text::program()?;
  let artifact = typewright::domain::compile_native::compile_native(module.module());
  let expected = r#"(function () {
  const greeting = document.querySelector('p');
  if (greeting === null) {
    return;
  }
  greeting.textContent = '<b>x</b>';
  const state = document.querySelector('span');
  if (state === null) {
    return;
  }
  state.textContent = 'saved';
})();
"#;
  std::assert_eq!(artifact.ts(), expected);
  std::assert_eq!(artifact.js(), expected);
  let audit = artifact.audit_ts();
  for line in [
    "  const greeting: HTMLParagraphElement | null = document.querySelector('p');\n",
    "  const state: HTMLSpanElement | null = document.querySelector('span');\n",
  ] {
    std::assert!(
      audit.contains(line),
      "the audit projection lacks {line:?}:\n{audit}"
    );
  }
  crate::corpus_typed::emit_typed("typed_text_door", module.module())?;
  Ok(())
}

#[path = "../fixtures/text_range.rs"]
mod text_range;

#[test]
fn the_typed_range_inserts_a_text_node_into_a_paragraph()
-> Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: the shared program finds a `p` by its tag key, guards it non-null, makes a range over its contents with
  // `content_range`, and inserts `document.createTextNode('<b>x</b>')` with `insert_node`; the JavaScript is the same
  // text, and the audit projection types the lookup as `HTMLParagraphElement | null`, the range as `Range` and the
  // node as `Text`.
  // Justification: the typed range must print lib.dom.d.ts's own `createRange`, `selectNodeContents` and
  // `insertNode`, once each, over exactly the element it was given, and the corpus pair lets the oracle and the
  // pinned compiler check that text independently.
  let module = text_range::program(false)?;
  let artifact = typewright::domain::compile_native::compile_native(module.module());
  let expected = r#"(function () {
  const note = document.querySelector('p');
  if (note === null) {
    return;
  }
  const range = document.createRange();
  const typewright$range10 = note;
  range.selectNodeContents(typewright$range10);
  const text = document.createTextNode('<b>x</b>');
  const typewright$range12 = text;
  if (range.startContainer === typewright$range10) {
    range.insertNode(typewright$range12);
  }
})();
"#;
  std::assert_eq!(artifact.ts(), expected);
  std::assert_eq!(artifact.js(), expected);
  let audit = artifact.audit_ts();
  for line in [
    "  const note: HTMLParagraphElement | null = document.querySelector('p');\n",
    "  const typewright$range10: Node = note;\n",
    "  const typewright$range12: Text = text;\n",
    "  const range: Range = document.createRange();\n",
    "  const text: Text = document.createTextNode('<b>x</b>');\n",
  ] {
    std::assert!(
      audit.contains(line),
      "the audit projection lacks {line:?}:\n{audit}"
    );
  }
  crate::corpus_typed::emit_typed("typed_text_range", module.module())?;
  Ok(())
}

#[test]
fn the_detached_range_program_is_in_the_typed_corpus() -> Result<(), Box<dyn std::error::Error>> {
  crate::corpus_typed::emit_typed(
    "typed_text_range_detached",
    text_range::program(true)?.module(),
  )?;
  Ok(())
}

#[path = "../fixtures/insert_before.rs"]
mod insert_before;

#[test]
fn the_insertion_door_appends_on_none_and_inserts_before_a_child_reference()
-> Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: the shared program appends `end` with no reference (`insertBefore(node, null)`) and inserts `mid` before
  // `end` only while `end.parentNode` is the paragraph, each operand saved once, in order.
  // Justification: the door must print lib.dom.d.ts's own `insertBefore` over exactly the operands it was given, guard
  // the reference by identity as the typed range guards its container, and the corpus pair lets the oracle and the
  // pinned compiler check that text independently.
  let module = insert_before::program()?;
  let artifact = typewright::domain::compile_native::compile_native(module.module());
  let expected = r#"(function () {
  const note = document.querySelector('p');
  if (note === null) {
    return;
  }
  const end = document.createTextNode('end');
  const typewright$range10 = note;
  const typewright$range11 = end;
  typewright$range10.insertBefore(typewright$range11, null);
  const mid = document.createTextNode('<b>mid</b>');
  const typewright$range13 = note;
  const typewright$range14 = mid;
  const typewright$range15 = end;
  if (typewright$range15.parentNode === typewright$range13) {
    typewright$range13.insertBefore(typewright$range14, typewright$range15);
  }
})();
"#;
  std::assert_eq!(artifact.ts(), expected);
  std::assert_eq!(artifact.js(), expected);
  crate::corpus_typed::emit_typed("typed_insert_before", module.module())?;
  Ok(())
}

#[test]
fn hidden_is_written_as_a_boolean()
-> std::result::Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: on a click target narrowed to the generated `HtmlDivElement`, `HtmlElementMembers::set_hidden` writes
  // `hidden` with a boolean (`target.hidden = true;`), and the program is emitted to the corpus as `typed_hidden`.
  // Justification: lib types `hidden` as `boolean | "until-found"`, a union no rule maps, so its write takes the
  // `boolean` arm only (the owner's ruling "Generated, with duration (Recommended)"); the strict check proves the
  // narrowed write is one lib accepts, and the pinned text proves it writes the member it names.
  let module = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let document = b.document();
      b.add_event_listener(
        &document,
        typewright::rust::click::Click,
        "event",
        true,
        |h, event| {
          let raw = event.target()?;
          let target = h.constant("target", &raw)?;
          let div = h
            .guard_instance_of::<_, typewright::rust::dom::html::html_div_element::HtmlDivElement>(
              &target,
            )?;
          let hide = h.boolean(true);
          typewright::rust::dom::core::html_element::HtmlElementMembers::set_hidden(
            &*div, h, &hide,
          )?;
          std::result::Result::Ok(())
        },
      )
    },
  )?;
  let artifact = typewright::domain::compile_native::compile_native(module.module());
  std::assert_eq!(
    artifact.ts(),
    "(function () {\n  document.addEventListener('click', (event: MouseEvent): void => {\n    const target = event.target;\n    if (!(target instanceof HTMLDivElement)) {\n      return;\n    }\n    target.hidden = true;\n  }, true);\n})();\n"
  );
  let (typescript, javascript) = crate::corpus_typed::emit_typed("typed_hidden", module.module())?;
  std::assert_eq!(std::fs::read_to_string(typescript)?, artifact.ts());
  std::assert_eq!(std::fs::read_to_string(javascript)?, artifact.js());
  std::result::Result::Ok(())
}
