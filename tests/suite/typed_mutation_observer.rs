//! The corpus program `typed_mutation_observer`: a content script that watches the document element's children with
//! a `MutationObserver`, built from its single-signature constructor, and disconnects on the first change.
//!
//! Revision History
//! - 2026-12-28T15:18:08Z @AI(typewright-v1 0.2.0 overlay constructors, on the owner's rulings "Generate single ctors (Recommended)" and "Parameterized only (Recommended)"): NEW.

/// The TypeScript projection of the watcher.
const PRINTED_TS: &str = "(function () {\n  const observer = new MutationObserver((records: MutationRecord[], watcher: MutationObserver): void => {\n    watcher.disconnect();\n  });\n  observer.observe(document.documentElement, ({ childList: true } as MutationObserverInit));\n})();\n";

/// The JavaScript projection: the TypeScript with its annotations erased.
const PRINTED_JS: &str = "(function () {\n  const observer = new MutationObserver((records, watcher) => {\n    watcher.disconnect();\n  });\n  observer.observe(document.documentElement, ({ childList: true }));\n})();\n";

/// The audit projection: the TypeScript with each `const` annotated.
const PRINTED_AUDIT: &str = "(function () {\n  const observer: MutationObserver = new MutationObserver((records: MutationRecord[], watcher: MutationObserver): void => {\n    watcher.disconnect();\n  });\n  observer.observe(document.documentElement, ({ childList: true } as MutationObserverInit));\n})();\n";

#[test]
fn a_content_script_observes_the_document_elements_children_and_disconnects_on_the_first_change()
-> std::result::Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: a content script constructs a `MutationObserver` from a callback of the records and the observer, which
  // disconnects it, and observes the document element's child list; the three projections are pinned byte for byte,
  // and the corpus pair is the pair compiled.
  // Justification: the overlay watches the page for its host's removal this way; `new_1` comes from the single
  // construct signature that dom-gen now generates (the owner's ruling "Parameterized only (Recommended)"), its
  // callback typed by `MutationCallback`'s one call signature, and the pinned TypeScript compiler checks the pair
  // under --strict.
  let module = typewright::rust::script::Script::content_script_iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let watch = b.void_arrow2::<typewright::rust::ts_array::TsArray<
        typewright::rust::dom::core::mutation_record::MutationRecord,
      >, typewright::rust::dom::core::mutation_observer::MutationObserver, _>(
        ["records", "watcher"],
        |b, _, watcher| {
          let stop =
            typewright::rust::dom::core::mutation_observer::MutationObserverMembers::disconnect(
              &**watcher,
            )?;
          b.run(&stop)
        },
      )?;
      let observer = b.construct(
        typewright::rust::dom::core::mutation_observer::MutationObserver::new_1(&watch),
      )?;
      let observer = b.constant("observer", &observer)?;
      let root =
        typewright::rust::dom::core::document::DocumentMembers::document_element(&*b.document())?;
      let init = typewright::rust::dom::core::mutation_observer_init::MutationObserverInit::new()
        .child_list(&b.boolean(true))
        .build()?;
      let watched =
        typewright::rust::dom::core::mutation_observer::MutationObserverMembers::observe(
          &*observer, &root, &init,
        )?;
      b.run(&watched)
    },
  )?;
  let artifact = typewright::domain::compile_native::compile_native(module.module());
  std::assert_eq!(artifact.ts(), PRINTED_TS);
  std::assert_eq!(artifact.js(), PRINTED_JS);
  std::assert_eq!(artifact.audit_ts(), PRINTED_AUDIT);
  let (typescript, javascript) =
    crate::corpus_typed::emit_typed("typed_mutation_observer", module.module())?;
  std::assert_eq!(std::fs::read_to_string(&typescript)?, artifact.ts());
  std::assert_eq!(std::fs::read_to_string(&javascript)?, artifact.js());
  std::result::Result::Ok(())
}
