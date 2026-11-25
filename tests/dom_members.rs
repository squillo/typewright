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
//!
//! The member traits exist only with their area's feature on, so every test here is gated on `dom-all` and runs on
//! the `--all-features` leg of `scripts/verify.sh`. Each member is called by its trait's full path, as this
//! repository calls them; the prelude is for consumers. The pinned text was read against the program it should
//! print before it was pinned, not blessed from the output.
//!
//! Revision History
//! - 2026-11-21T22:51:49Z @AI(PRD-875-EXT TW-7 (c)-2, on Scott's rulings "Traits + prelude", "Exclude them too" and "Generated pub use file"): NEW.
//! - 2026-11-22T01:03:12Z @AI(PRD-875-EXT TW-7 (c)-3, the plan's "`Assignable` and `T <: T|null`" mechanism): the argument rule's test, appended LAST.
//! - 2026-11-22T02:01:21Z @AI(PRD-875-EXT TW-7 (c)-4, the hand markers' generated ancestors): the hand `Element`'s test, appended LAST.
//! - 2026-11-22T22:30:59Z @AI(PRD-875-EXT TW-7 (c) FnN, on Scott's rulings "Exact type only", "Fn1 through Fn5 now", "Void returns only" and "Map structurally"): the function members' tests, appended LAST, each writing its program to the oracle's corpus (`mod corpus`, with `dom-all`).
//! - 2026-11-23T00:12:16Z @AI(PRD-875-EXT TW-7 (c)-2..(c)-4, the plan's "oracle pins for each"): the four earlier member tests also write their programs to the oracle's corpus (`member_traits`, `member_shared`, `member_assignable`, `member_hand`), as the FnN tests do; no expected text changes.
//! - 2026-11-23T00:58:46Z @AI(PRD-875-EXT TW-7 (c) dictionaries, on Scott's rulings "Read trait" and "Extends edges"): the returned dictionary's test, appended LAST.
//! - 2026-11-23T07:01:26Z @AI(PRD-875-EXT TW-7 (c) dictionaries, piece 2, on Scott's ruling "Plan's builder"): the builder's two tests, appended LAST, writing `member_builder` and `member_builder_order` to the oracle's corpus.
//! - 2026-11-23T14:37:56Z @AI(PRD-875-EXT TW-7 (c) literal enums, on Scott's rulings "Enum is the marker" and "N prefix, Empty"): the literal types' test, appended LAST, writing `member_literal` to the oracle's corpus.
//! - 2026-11-23T17:59:38Z @AI(PRD-875-EXT TW-7 (c) literal enums, on Scott's ruling "Annotate the const"): the annotated `const`s' test, appended LAST, writing `member_literal_const` to the oracle's corpus.
//! - 2026-11-24T16:08:33Z @AI(PRD-875-EXT TW-7 (c) constants, on Scott's rulings "Read by name" and "Upper-case it"): the constants' test, appended LAST, writing `member_constants` to the oracle's corpus.
//! - 2026-11-25T03:53:57Z @AI(PRD-875-EXT TW-7 (c) optional and rest arguments and index reads, on Scott's rulings "Given or None", "Exact rest slice" and "Plain Ex, like TsArray"): the optional, rest and index tests, appended LAST, writing `member_optional`, `member_rest` and `member_index` to the oracle's corpus.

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
// The typed layer is used only by the gated tests.
#[cfg(not(feature = "dom-all"))]
extern crate typewright as _;

// Every test here writes its program to the corpus the independent oracle verifies.
#[cfg(feature = "dom-all")]
mod corpus;

/// The member trait program's TypeScript projection, byte for byte.
#[cfg(feature = "dom-all")]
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
#[cfg(feature = "dom-all")]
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
#[cfg(feature = "dom-all")]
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

#[cfg(feature = "dom-all")]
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
  let artifact = typewright::domain::compile_native::compile_native(&module);
  std::assert_eq!(artifact.ts(), MEMBERS_TS);
  let (typescript, javascript) = corpus::emit("member_traits", &module)?;
  std::assert_eq!(std::fs::read_to_string(typescript)?, artifact.ts());
  std::assert_eq!(std::fs::read_to_string(javascript)?, artifact.js());
  std::result::Result::Ok(())
}

#[cfg(feature = "dom-all")]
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
  let artifact = typewright::domain::compile_native::compile_native(&module);
  std::assert_eq!(artifact.ts(), SHARED_TS);
  let (typescript, javascript) = corpus::emit("member_shared", &module)?;
  std::assert_eq!(std::fs::read_to_string(typescript)?, artifact.ts());
  std::assert_eq!(std::fs::read_to_string(javascript)?, artifact.js());
  std::result::Result::Ok(())
}

#[cfg(feature = "dom-all")]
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
  let artifact = typewright::domain::compile_native::compile_native(&module);
  std::assert_eq!(artifact.ts(), ASSIGNABLE_TS);
  let (typescript, javascript) = corpus::emit("member_assignable", &module)?;
  std::assert_eq!(std::fs::read_to_string(typescript)?, artifact.ts());
  std::assert_eq!(std::fs::read_to_string(javascript)?, artifact.js());
  std::result::Result::Ok(())
}

/// The hand `Element`'s program, byte for byte.
#[cfg(feature = "dom-all")]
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

#[cfg(feature = "dom-all")]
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
  let artifact = typewright::domain::compile_native::compile_native(&module);
  std::assert_eq!(artifact.ts(), HAND_TS);
  let (typescript, javascript) = corpus::emit("member_hand", &module)?;
  std::assert_eq!(std::fs::read_to_string(typescript)?, artifact.ts());
  std::assert_eq!(std::fs::read_to_string(javascript)?, artifact.js());
  std::result::Result::Ok(())
}

/// The handler property's program, byte for byte.
#[cfg(feature = "dom-all")]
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

#[cfg(feature = "dom-all")]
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
  let artifact = typewright::domain::compile_native::compile_native(&module);
  std::assert_eq!(artifact.ts(), HANDLER_TS);
  let (typescript, javascript) = corpus::emit("member_handler", &module)?;
  std::assert_eq!(std::fs::read_to_string(typescript)?, artifact.ts());
  std::assert_eq!(std::fs::read_to_string(javascript)?, artifact.js());
  std::result::Result::Ok(())
}

/// The callback parameter's program, byte for byte.
#[cfg(feature = "dom-all")]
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

#[cfg(feature = "dom-all")]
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
  let artifact = typewright::domain::compile_native::compile_native(&module);
  std::assert_eq!(artifact.ts(), CALLBACK_TS);
  let (typescript, javascript) = corpus::emit("member_callback", &module)?;
  std::assert_eq!(std::fs::read_to_string(typescript)?, artifact.ts());
  std::assert_eq!(std::fs::read_to_string(javascript)?, artifact.js());
  std::result::Result::Ok(())
}

/// The returned dictionary's program, byte for byte.
#[cfg(feature = "dom-all")]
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

#[cfg(feature = "dom-all")]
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
  let artifact = typewright::domain::compile_native::compile_native(&module);
  std::assert_eq!(artifact.ts(), DICTIONARY_TS);
  let (typescript, javascript) = corpus::emit("member_dictionary", &module)?;
  std::assert_eq!(std::fs::read_to_string(typescript)?, artifact.ts());
  std::assert_eq!(std::fs::read_to_string(javascript)?, artifact.js());
  std::result::Result::Ok(())
}

/// The built dictionary's program, byte for byte.
#[cfg(feature = "dom-all")]
const BUILDER_TS: &str = r#"(function () {
  document.addEventListener('click', (event: MouseEvent): void => {
    const target = event.target;
    if (!(target instanceof AudioDecoder)) {
      return;
    }
    const rate = 48000;
    target.configure({ codec: 'opus', numberOfChannels: 2, sampleRate: rate });
  }, true);
})();
"#;

#[cfg(feature = "dom-all")]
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
  let artifact = typewright::domain::compile_native::compile_native(&module);
  std::assert_eq!(artifact.ts(), BUILDER_TS);
  let (typescript, javascript) = corpus::emit("member_builder", &module)?;
  std::assert_eq!(std::fs::read_to_string(typescript)?, artifact.ts());
  std::assert_eq!(std::fs::read_to_string(javascript)?, artifact.js());
  std::result::Result::Ok(())
}

/// The program of a dictionary set out of order, byte for byte.
#[cfg(feature = "dom-all")]
const BUILDER_ORDER_TS: &str = r#"(function () {
  document.addEventListener('click', (event: MouseEvent): void => {
    const target = event.target;
    if (!(target instanceof GPUDevice)) {
      return;
    }
    const buffer = target.createBuffer({ label: 'staging', mappedAtCreation: true, size: 4, usage: 1 });
  }, true);
})();
"#;

#[cfg(feature = "dom-all")]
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
  let artifact = typewright::domain::compile_native::compile_native(&module);
  std::assert_eq!(artifact.ts(), BUILDER_ORDER_TS);
  let (typescript, javascript) = corpus::emit("member_builder_order", &module)?;
  std::assert_eq!(std::fs::read_to_string(typescript)?, artifact.ts());
  std::assert_eq!(std::fs::read_to_string(javascript)?, artifact.js());
  std::result::Result::Ok(())
}

/// The literal types' program, byte for byte.
#[cfg(feature = "dom-all")]
const LITERAL_TS: &str = r#"(function () {
  document.addEventListener('click', (event: MouseEvent): void => {
    const target = event.target;
    if (!(target instanceof Element)) {
      return;
    }
    const state = document.visibilityState;
    const hidden = state === 'hidden';
    target.id = state;
    const shadow = target.attachShadow({ mode: 'open', slotAssignment: 'manual' });
  }, true);
})();
"#;

#[cfg(feature = "dom-all")]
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
  let artifact = typewright::domain::compile_native::compile_native(&module);
  std::assert_eq!(artifact.ts(), LITERAL_TS);
  let (typescript, javascript) = corpus::emit("member_literal", &module)?;
  std::assert_eq!(std::fs::read_to_string(typescript)?, artifact.ts());
  std::assert_eq!(std::fs::read_to_string(javascript)?, artifact.js());
  std::result::Result::Ok(())
}

/// The annotated `const`s' program, byte for byte.
#[cfg(feature = "dom-all")]
const LITERAL_CONST_TS: &str = r#"(function () {
  document.addEventListener('click', (event: MouseEvent): void => {
    const target = event.target;
    if (!(target instanceof Element)) {
      return;
    }
    const modes: ShadowRootMode[] = ['open', 'closed'];
    const init: ShadowRootInit = { mode: 'open' };
    const shadow = target.attachShadow(init);
  }, true);
})();
"#;

#[cfg(feature = "dom-all")]
#[test]
fn a_const_holding_a_literal_in_an_object_or_array_is_annotated()
-> std::result::Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: `modes` holds the array of `ShadowRootMode::Open` and `Closed`, and `init` the `ShadowRootInit` built from
  // `Open`; each `const` is annotated with its type, and `attachShadow` takes `init`.
  // Justification: TypeScript infers `string[]` and `{ mode: string }` for the unannotated literals, and
  // `attachShadow` refuses the second, though Rust typed it `ShadowRootInit`; the annotation, derived from the
  // marker, keeps the literal types (Scott's ruling "Annotate the const").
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
          );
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
  let artifact = typewright::domain::compile_native::compile_native(&module);
  std::assert_eq!(artifact.ts(), LITERAL_CONST_TS);
  let (typescript, javascript) = corpus::emit("member_literal_const", &module)?;
  std::assert_eq!(std::fs::read_to_string(typescript)?, artifact.ts());
  std::assert_eq!(std::fs::read_to_string(javascript)?, artifact.js());
  std::result::Result::Ok(())
}

/// The constants' program, byte for byte.
#[cfg(feature = "dom-all")]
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

#[cfg(feature = "dom-all")]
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
  let artifact = typewright::domain::compile_native::compile_native(&module);
  std::assert_eq!(artifact.ts(), CONSTANTS_TS);
  let (typescript, javascript) = corpus::emit("member_constants", &module)?;
  std::assert_eq!(std::fs::read_to_string(typescript)?, artifact.ts());
  std::assert_eq!(std::fs::read_to_string(javascript)?, artifact.js());
  std::result::Result::Ok(())
}

/// The optional arguments' program, byte for byte.
#[cfg(feature = "dom-all")]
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

#[cfg(feature = "dom-all")]
#[test]
fn an_optional_argument_left_out_at_the_end_prints_nothing_and_before_a_given_one_prints_undefined()
-> std::result::Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: on a click target narrowed to `HTMLCanvasElement`, `toDataURL(type?, quality?)` is called with both left
  // out, with `type` given, and with only `quality` given, printing `()`, `('image/png')` and `(undefined, 0.5)`;
  // `cloneNode(subtree?)` takes `true`; and `scrollIntoView(arg?: boolean | ScrollIntoViewOptions)`, whose one
  // parameter does not map yet, is offered without it.
  // Justification: an optional parameter is passed by position, so one left out before a given one must hold its
  // place with `undefined`, while one left out at the end prints nothing, as a script would write the call; and a
  // call that stops before an unmapped optional parameter is one TypeScript accepts.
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
          let scrolled =
            typewright::rust::dom::core::element::ElementMembers::scroll_into_view(&*canvas)?;
          h.run(&scrolled)?;
          std::result::Result::Ok(())
        },
      )
    },
  )?;
  let artifact = typewright::domain::compile_native::compile_native(&module);
  std::assert_eq!(artifact.ts(), OPTIONAL_TS);
  let (typescript, javascript) = corpus::emit("member_optional", &module)?;
  std::assert_eq!(std::fs::read_to_string(typescript)?, artifact.ts());
  std::assert_eq!(std::fs::read_to_string(javascript)?, artifact.js());
  std::result::Result::Ok(())
}

/// The rest arguments' program, byte for byte.
#[cfg(feature = "dom-all")]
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

#[cfg(feature = "dom-all")]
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
  let artifact = typewright::domain::compile_native::compile_native(&module);
  std::assert_eq!(artifact.ts(), REST_TS);
  let (typescript, javascript) = corpus::emit("member_rest", &module)?;
  std::assert_eq!(std::fs::read_to_string(typescript)?, artifact.ts());
  std::assert_eq!(std::fs::read_to_string(javascript)?, artifact.js());
  std::result::Result::Ok(())
}

/// The index reads' program, byte for byte (piece 2, index reads).
#[cfg(feature = "dom-all")]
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

#[cfg(feature = "dom-all")]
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
  let artifact = typewright::domain::compile_native::compile_native(&module);
  std::assert_eq!(artifact.ts(), INDEX_TS);
  let (typescript, javascript) = corpus::emit("member_index", &module)?;
  std::assert_eq!(std::fs::read_to_string(typescript)?, artifact.ts());
  std::assert_eq!(std::fs::read_to_string(javascript)?, artifact.js());
  std::result::Result::Ok(())
}
