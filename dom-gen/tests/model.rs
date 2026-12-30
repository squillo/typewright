//! The model of the vendored lib.dom.d.ts and lib.webworker.d.ts, pinned by its counts.
//!
//! Every top-level declaration of both files is modelled (an unrepresented construct is a typed error naming its
//! line, so a file that modelled at all modelled whole). These counts pin the MODEL; TW7-DOM-GENERATION-PLAN §1 to §4
//! carries the study's, and every difference is a finding of this test:
//! - global values: the model has 181, the study 180. The study counted `declare var` lines; lib.dom.d.ts also
//!   declares `declare const name: void;` (the deprecated `window.name` global), a global value the model keeps.
//!   180 of the 181 are `var`.
//! - ancestor pairs: the model's closure (breadth first over every `extends`, mixins included) gives 2,882 pairs,
//!   2,858 of them to declared interfaces (24 reach ES names such as `Error` through 20 edges). The study's 2,581 is
//!   not reproduced by any restriction tried (classes only: 2,593).
//! - "deepest chain 17": the longest `extends` chain is 8 links; 17 is the largest ancestor closure.
//!
//! Revision History
//! - 2026-11-20T19:13:55Z @AI(typewright-v1 TW-7 step (a), on the owner's rulings "New dom-gen/ root", "Whole file, by area" and "Agreement check"): NEW.
//! - 2026-11-27T21:17:15Z @AI(typewright-v1 security landing SEC-2, on the owner's ruling "One reductive landing first"): a test that the refused tags are `script` alone, which the HTML and SVG tag maps declare, appended LAST.
//! - 2026-11-29T18:00:32Z @AI(typewright-v1 typed fixes, on the owner's ruling "Settled payloads only (Recommended)"): Check the pinned DOM declarations behind identity promise resolution.
//! - 2026-12-03T20:31:42Z @AI(typewright-v1 G3, on the owner's ruling "Typed content model (Recommended)"): Pin the concrete element model and node exclusions.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-24T21:27:50Z @AI(typewright-v1 0.2.0 Phase D step (b), on the owner's ruling "Hand-typed, lib-checked (Recommended)"): the model of the vendored ES2022 lib (`model_es_lib` over `ES_LIB_FILES`), pinned by its counts and by the declarations of `Error`, in a test and its reader, appended last.
//! - 2026-12-28T16:30:09Z @AI(typewright-v1 0.2.0 overlay promise, on the owner's rulings "Keep what lowers (Recommended)" and "Re-pin, pin dropped (Recommended)"): the ES model's counts re-pinned (interfaces 92 to 126, globals 26 to 33, left out 76 to 42), and its 34 interfaces kept without some members, their reasons and `PromiseConstructor`'s construct signature pinned.
//! - 2026-12-30T06:00:13Z @AI(typewright-v1 0.2.0 Phase D step (b), Map and Set under the ES check, on the owner's rulings "Check in place (Recommended)" and "Re-pin, pin names (Recommended)"): `the_es_lib_models_its_declarations_and_names_what_it_leaves_out`: `this` lowers, so 29 interfaces keep a member left out, not 34 (`Map`, `WeakMap`, `Set`, `WeakSet` and `RegExp` are whole), and their names are pinned.

extern crate oxc as _;
extern crate serde as _;
extern crate sha2 as _;
extern crate syn as _;
extern crate thiserror as _;
extern crate toml as _;

fn model(file: &str) -> typewright_dom_gen::declarations::Declarations {
  let directory = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
    .join(typewright_dom_gen::vendor_directory::VENDOR_DIRECTORY);
  let pinned = typewright_dom_gen::vendored_files::VENDORED_FILES
    .iter()
    .find(|pinned| pinned.name == file);
  let text = match pinned
    .map(|pinned| typewright_dom_gen::read_vendored::read_vendored(&directory, pinned))
  {
    std::option::Option::Some(std::result::Result::Ok(text)) => text,
    other => std::panic!("{file}: {other:?}"),
  };
  match typewright_dom_gen::parse_declarations::parse_declarations(&text) {
    std::result::Result::Ok(declarations) => declarations,
    std::result::Result::Err(error) => std::panic!("{file}: {error}"),
  }
}

fn counts(
  declarations: &typewright_dom_gen::declarations::Declarations,
) -> std::collections::BTreeMap<&'static str, usize> {
  let class = |class: typewright_dom_gen::interface_class::InterfaceClass| {
    declarations
      .interfaces
      .values()
      .filter(|interface| interface.class == class)
      .count()
  };
  let closures: std::vec::Vec<std::vec::Vec<std::string::String>> = declarations
    .interfaces
    .keys()
    .map(|name| typewright_dom_gen::ancestors::ancestors(declarations, name))
    .collect();
  let names = typewright_dom_gen::type_names::type_names(declarations);
  std::collections::BTreeMap::from([
    ("interfaces", declarations.interfaces.len()),
    (
      "interface declarations",
      declarations
        .interfaces
        .values()
        .map(|interface| interface.lines.len())
        .sum(),
    ),
    (
      "re-opened interfaces",
      declarations
        .interfaces
        .values()
        .filter(|interface| interface.lines.len() > 1)
        .count(),
    ),
    (
      "dictionaries",
      class(typewright_dom_gen::interface_class::InterfaceClass::Dictionary),
    ),
    (
      "callbacks",
      class(typewright_dom_gen::interface_class::InterfaceClass::Callback),
    ),
    (
      "event maps",
      class(typewright_dom_gen::interface_class::InterfaceClass::EventMap),
    ),
    (
      "tag maps",
      class(typewright_dom_gen::interface_class::InterfaceClass::TagMap),
    ),
    (
      "other interfaces",
      class(typewright_dom_gen::interface_class::InterfaceClass::Other),
    ),
    (
      "other interfaces with a constructor",
      declarations
        .interfaces
        .values()
        .filter(|interface| {
          interface.class == typewright_dom_gen::interface_class::InterfaceClass::Other
            && declarations.constructors.contains_key(&interface.name)
        })
        .count(),
    ),
    ("constructor objects", declarations.constructors.len()),
    ("typeof aliases", declarations.typeof_aliases.len()),
    ("global values", declarations.globals.len()),
    (
      "global vars",
      declarations
        .globals
        .values()
        .filter(|global| global.binding == typewright_dom_gen::global_binding::GlobalBinding::Var)
        .count(),
    ),
    ("function names", declarations.functions.len()),
    (
      "function declarations",
      declarations
        .functions
        .values()
        .map(|function| function.lines.len())
        .sum(),
    ),
    ("namespaces", declarations.namespaces.len()),
    ("type aliases", declarations.type_aliases.len()),
    (
      "type names",
      names.values().map(std::collections::BTreeSet::len).sum(),
    ),
    (
      "type name collisions",
      names.values().filter(|lib| lib.len() > 1).count(),
    ),
    (
      "extends edges",
      declarations
        .interfaces
        .values()
        .map(|interface| interface.extends.len())
        .sum(),
    ),
    (
      "ancestor pairs",
      closures.iter().map(std::vec::Vec::len).sum(),
    ),
    (
      "largest closure",
      closures
        .iter()
        .map(std::vec::Vec::len)
        .max()
        .unwrap_or_default(),
    ),
    (
      "interface members",
      declarations
        .interfaces
        .values()
        .map(|interface| interface.members.len())
        .sum(),
    ),
  ])
}

#[test]
fn lib_dom_models_every_declaration_with_the_pinned_counts() {
  // Test: lib.dom.d.ts models whole, with plan §1's areas (1,442 interfaces from 1,520 declarations, 78 re-opened;
  // 484 dictionaries, 48 callbacks, 82 event maps, 4 tag maps, 824 others of which 692 have a constructor; 696
  // constructor objects, 5 typeof aliases, 41 functions over 48 declarations, 2 namespaces, 353 type aliases), plan
  // §3's 1,795 type names with no collision, §2's 827 extends edges and 9,532 member lines, and the three differences
  // the module header gives evidence for (181 globals, 2,882 ancestor pairs, a largest closure of 17).
  // Justification: the generator and the agreement check both read this model; a count that moved means a
  // declaration was dropped, doubled or reclassified, and the steps after (a) size their work by these numbers.
  let declarations = model("lib.dom.d.ts");
  std::assert_eq!(
    counts(&declarations),
    std::collections::BTreeMap::from([
      ("interfaces", 1442),
      ("interface declarations", 1520),
      ("re-opened interfaces", 78),
      ("dictionaries", 484),
      ("callbacks", 48),
      ("event maps", 82),
      ("tag maps", 4),
      ("other interfaces", 824),
      ("other interfaces with a constructor", 692),
      ("constructor objects", 696),
      ("typeof aliases", 5),
      ("global values", 181),
      ("global vars", 180),
      ("function names", 41),
      ("function declarations", 48),
      ("namespaces", 2),
      ("type aliases", 353),
      ("type names", 1795),
      ("type name collisions", 0),
      ("extends edges", 827),
      ("ancestor pairs", 2882),
      ("largest closure", 17),
      ("interface members", 9532),
    ])
  );
  std::assert_eq!(
    declarations
      .globals
      .get("name")
      .map(|global| (global.binding, global.line)),
    std::option::Option::Some((
      typewright_dom_gen::global_binding::GlobalBinding::Const,
      43468
    ))
  );
}

#[test]
fn lib_webworker_models_every_declaration_and_shares_590_interfaces() {
  // Test: lib.webworker.d.ts models whole, with its own counts, and 590 of its interface names are lib.dom's too
  // (plan §4's `in_worker` set).
  // Justification: step (b)'s `in_worker` fact is this intersection; a worker file that did not model would leave
  // it unmeasured.
  let worker = model("lib.webworker.d.ts");
  std::assert_eq!(
    counts(&worker),
    std::collections::BTreeMap::from([
      ("interfaces", 625),
      ("interface declarations", 658),
      ("re-opened interfaces", 33),
      ("dictionaries", 238),
      ("callbacks", 24),
      ("event maps", 34),
      ("tag maps", 0),
      ("other interfaces", 329),
      ("other interfaces with a constructor", 241),
      ("constructor objects", 242),
      ("typeof aliases", 0),
      ("global values", 23),
      ("global vars", 23),
      ("function names", 19),
      ("function declarations", 24),
      ("namespaces", 1),
      ("type aliases", 201),
      ("type names", 826),
      ("type name collisions", 0),
      ("extends edges", 274),
      ("ancestor pairs", 321),
      ("largest closure", 15),
      ("interface members", 3501),
    ])
  );
  std::assert_eq!(
    typewright_dom_gen::worker_shared::worker_shared(&model("lib.dom.d.ts"), &worker).len(),
    590
  );
}

#[test]
fn the_refused_tags_are_script_which_the_html_and_svg_tag_maps_declare() {
  // Test: `REFUSED_TAGS` is `script` alone, and of lib.dom.d.ts's three tag maps of the lookup, the HTML and the SVG
  // map declare it and the MathML map does not.
  // Justification: a refused tag no map declares would read as a refusal while refusing nothing, as a stale ledger
  // entry would; and the refusal must reach the script element of both maps that have one (SEC-2, the owner's ruling
  // "One reductive landing first").
  let dom = model("lib.dom.d.ts");
  let declaring = |tag: &str| -> std::vec::Vec<&'static str> {
    [
      "HTMLElementTagNameMap",
      "SVGElementTagNameMap",
      "MathMLElementTagNameMap",
    ]
    .into_iter()
    .filter(|map| typewright_dom_gen::map_entries::map_entries(&dom, map).contains_key(tag))
    .collect()
  };
  std::assert_eq!(
    typewright_dom_gen::refused_tags::REFUSED_TAGS
      .iter()
      .map(|tag| (*tag, declaring(tag)))
      .collect::<std::vec::Vec<_>>(),
    std::vec![(
      "script",
      std::vec!["HTMLElementTagNameMap", "SVGElementTagNameMap"]
    )]
  );
}

#[test]
fn dom_markers_do_not_declare_a_promise_fulfilment_method() {
  // Test: scan both pinned interface models for a then member or an ES promise ancestor.
  // Justification: identity resolution for a DOM marker depends on the declaration the host implements.
  for file in ["lib.dom.d.ts", "lib.webworker.d.ts"] {
    let declarations = model(file);
    for name in declarations.interfaces.keys() {
      assert!(
        typewright_dom_gen::find_member::find_member(&declarations, name, "then").is_none(),
        "{file}: {name}.then"
      );
      assert!(
        !typewright_dom_gen::ancestors::ancestors(&declarations, name)
          .iter()
          .any(|ancestor| matches!(ancestor.as_str(), "Promise" | "PromiseLike")),
        "{file}: {name} extends a promise"
      );
    }
  }
}

#[test]
fn each_concrete_element_marker_has_its_pinned_content_model_and_each_node_writer_is_excluded() {
  // Test: `element_models` gives exactly the 133 (interface, model) pairs listed here, and the text door's model,
  // `TextContent`, is on exactly the 33 listed; the table's names are exactly the lib.dom.d.ts element interfaces with
  // a global class that no class extends, so none of the supertypes (`Element`, `HTMLElement`, `SVGElement`,
  // `HTMLMediaElement`, `SVGGraphicsElement` and the rest) has a model, nor has `Node`, `CharacterData`, `Attr` or the
  // classless `HTMLTableDataCellElement`; and each `NODE_WRITERS` pair is an entry of `exclusions.toml`, whose
  // `read_exclusions` checks that it names a declaration of the file.
  // Justification: a new or changed element in a later lib.dom.d.ts must be reviewed against the HTML, SVG and MathML
  // specifications before it has a model, so every assignment is pinned; a supertype with a model would let a value
  // that may be a `script` take a text write or a range; and a node writer missing from the exclusions would be
  // generated again, writing where no type says what the parent may hold.
  let dom = model("lib.dom.d.ts");
  let models = typewright_dom_gen::element_models::element_models(&dom);
  let pinned: std::collections::BTreeMap<
    std::string::String,
    typewright_dom_gen::element_model::ElementModel,
  > = [
    (
      "HTMLAnchorElement",
      typewright_dom_gen::element_model::ElementModel::Transparent,
    ),
    (
      "HTMLAreaElement",
      typewright_dom_gen::element_model::ElementModel::NoContent,
    ),
    (
      "HTMLAudioElement",
      typewright_dom_gen::element_model::ElementModel::Transparent,
    ),
    (
      "HTMLBRElement",
      typewright_dom_gen::element_model::ElementModel::NoContent,
    ),
    (
      "HTMLBaseElement",
      typewright_dom_gen::element_model::ElementModel::NoContent,
    ),
    (
      "HTMLBodyElement",
      typewright_dom_gen::element_model::ElementModel::TextContent,
    ),
    (
      "HTMLButtonElement",
      typewright_dom_gen::element_model::ElementModel::TextContent,
    ),
    (
      "HTMLCanvasElement",
      typewright_dom_gen::element_model::ElementModel::Transparent,
    ),
    (
      "HTMLDListElement",
      typewright_dom_gen::element_model::ElementModel::ChildrenOnly,
    ),
    (
      "HTMLDataElement",
      typewright_dom_gen::element_model::ElementModel::TextContent,
    ),
    (
      "HTMLDataListElement",
      typewright_dom_gen::element_model::ElementModel::TextContent,
    ),
    (
      "HTMLDetailsElement",
      typewright_dom_gen::element_model::ElementModel::ChildrenOnly,
    ),
    (
      "HTMLDialogElement",
      typewright_dom_gen::element_model::ElementModel::TextContent,
    ),
    (
      "HTMLDirectoryElement",
      typewright_dom_gen::element_model::ElementModel::ChildrenOnly,
    ),
    (
      "HTMLDivElement",
      typewright_dom_gen::element_model::ElementModel::TextContent,
    ),
    (
      "HTMLEmbedElement",
      typewright_dom_gen::element_model::ElementModel::NoContent,
    ),
    (
      "HTMLFieldSetElement",
      typewright_dom_gen::element_model::ElementModel::TextContent,
    ),
    (
      "HTMLFontElement",
      typewright_dom_gen::element_model::ElementModel::TextContent,
    ),
    (
      "HTMLFormElement",
      typewright_dom_gen::element_model::ElementModel::TextContent,
    ),
    (
      "HTMLFrameElement",
      typewright_dom_gen::element_model::ElementModel::NoContent,
    ),
    (
      "HTMLFrameSetElement",
      typewright_dom_gen::element_model::ElementModel::ChildrenOnly,
    ),
    (
      "HTMLHRElement",
      typewright_dom_gen::element_model::ElementModel::NoContent,
    ),
    (
      "HTMLHeadElement",
      typewright_dom_gen::element_model::ElementModel::ChildrenOnly,
    ),
    (
      "HTMLHeadingElement",
      typewright_dom_gen::element_model::ElementModel::TextContent,
    ),
    (
      "HTMLHtmlElement",
      typewright_dom_gen::element_model::ElementModel::ChildrenOnly,
    ),
    (
      "HTMLIFrameElement",
      typewright_dom_gen::element_model::ElementModel::RawText,
    ),
    (
      "HTMLImageElement",
      typewright_dom_gen::element_model::ElementModel::NoContent,
    ),
    (
      "HTMLInputElement",
      typewright_dom_gen::element_model::ElementModel::NoContent,
    ),
    (
      "HTMLLIElement",
      typewright_dom_gen::element_model::ElementModel::TextContent,
    ),
    (
      "HTMLLabelElement",
      typewright_dom_gen::element_model::ElementModel::TextContent,
    ),
    (
      "HTMLLegendElement",
      typewright_dom_gen::element_model::ElementModel::TextContent,
    ),
    (
      "HTMLLinkElement",
      typewright_dom_gen::element_model::ElementModel::NoContent,
    ),
    (
      "HTMLMapElement",
      typewright_dom_gen::element_model::ElementModel::Transparent,
    ),
    (
      "HTMLMarqueeElement",
      typewright_dom_gen::element_model::ElementModel::TextContent,
    ),
    (
      "HTMLMenuElement",
      typewright_dom_gen::element_model::ElementModel::ChildrenOnly,
    ),
    (
      "HTMLMetaElement",
      typewright_dom_gen::element_model::ElementModel::NoContent,
    ),
    (
      "HTMLMeterElement",
      typewright_dom_gen::element_model::ElementModel::TextContent,
    ),
    (
      "HTMLModElement",
      typewright_dom_gen::element_model::ElementModel::Transparent,
    ),
    (
      "HTMLOListElement",
      typewright_dom_gen::element_model::ElementModel::ChildrenOnly,
    ),
    (
      "HTMLObjectElement",
      typewright_dom_gen::element_model::ElementModel::Transparent,
    ),
    (
      "HTMLOptGroupElement",
      typewright_dom_gen::element_model::ElementModel::ChildrenOnly,
    ),
    (
      "HTMLOptionElement",
      typewright_dom_gen::element_model::ElementModel::TextContent,
    ),
    (
      "HTMLOutputElement",
      typewright_dom_gen::element_model::ElementModel::TextContent,
    ),
    (
      "HTMLParagraphElement",
      typewright_dom_gen::element_model::ElementModel::TextContent,
    ),
    (
      "HTMLParamElement",
      typewright_dom_gen::element_model::ElementModel::NoContent,
    ),
    (
      "HTMLPictureElement",
      typewright_dom_gen::element_model::ElementModel::ChildrenOnly,
    ),
    (
      "HTMLPreElement",
      typewright_dom_gen::element_model::ElementModel::RawText,
    ),
    (
      "HTMLProgressElement",
      typewright_dom_gen::element_model::ElementModel::TextContent,
    ),
    (
      "HTMLQuoteElement",
      typewright_dom_gen::element_model::ElementModel::TextContent,
    ),
    (
      "HTMLScriptElement",
      typewright_dom_gen::element_model::ElementModel::RawText,
    ),
    (
      "HTMLSelectElement",
      typewright_dom_gen::element_model::ElementModel::ChildrenOnly,
    ),
    (
      "HTMLSlotElement",
      typewright_dom_gen::element_model::ElementModel::Transparent,
    ),
    (
      "HTMLSourceElement",
      typewright_dom_gen::element_model::ElementModel::NoContent,
    ),
    (
      "HTMLSpanElement",
      typewright_dom_gen::element_model::ElementModel::TextContent,
    ),
    (
      "HTMLStyleElement",
      typewright_dom_gen::element_model::ElementModel::RawText,
    ),
    (
      "HTMLTableCaptionElement",
      typewright_dom_gen::element_model::ElementModel::TextContent,
    ),
    (
      "HTMLTableCellElement",
      typewright_dom_gen::element_model::ElementModel::TextContent,
    ),
    (
      "HTMLTableColElement",
      typewright_dom_gen::element_model::ElementModel::NoContent,
    ),
    (
      "HTMLTableElement",
      typewright_dom_gen::element_model::ElementModel::ChildrenOnly,
    ),
    (
      "HTMLTableRowElement",
      typewright_dom_gen::element_model::ElementModel::ChildrenOnly,
    ),
    (
      "HTMLTableSectionElement",
      typewright_dom_gen::element_model::ElementModel::ChildrenOnly,
    ),
    (
      "HTMLTemplateElement",
      typewright_dom_gen::element_model::ElementModel::NoContent,
    ),
    (
      "HTMLTextAreaElement",
      typewright_dom_gen::element_model::ElementModel::TextContent,
    ),
    (
      "HTMLTimeElement",
      typewright_dom_gen::element_model::ElementModel::TextContent,
    ),
    (
      "HTMLTitleElement",
      typewright_dom_gen::element_model::ElementModel::TextContent,
    ),
    (
      "HTMLTrackElement",
      typewright_dom_gen::element_model::ElementModel::NoContent,
    ),
    (
      "HTMLUListElement",
      typewright_dom_gen::element_model::ElementModel::ChildrenOnly,
    ),
    (
      "HTMLUnknownElement",
      typewright_dom_gen::element_model::ElementModel::NoContent,
    ),
    (
      "HTMLVideoElement",
      typewright_dom_gen::element_model::ElementModel::Transparent,
    ),
    (
      "MathMLElement",
      typewright_dom_gen::element_model::ElementModel::NoContent,
    ),
    (
      "SVGAElement",
      typewright_dom_gen::element_model::ElementModel::Transparent,
    ),
    (
      "SVGAnimateElement",
      typewright_dom_gen::element_model::ElementModel::ChildrenOnly,
    ),
    (
      "SVGAnimateMotionElement",
      typewright_dom_gen::element_model::ElementModel::ChildrenOnly,
    ),
    (
      "SVGAnimateTransformElement",
      typewright_dom_gen::element_model::ElementModel::ChildrenOnly,
    ),
    (
      "SVGCircleElement",
      typewright_dom_gen::element_model::ElementModel::ChildrenOnly,
    ),
    (
      "SVGClipPathElement",
      typewright_dom_gen::element_model::ElementModel::ChildrenOnly,
    ),
    (
      "SVGDefsElement",
      typewright_dom_gen::element_model::ElementModel::ChildrenOnly,
    ),
    (
      "SVGDescElement",
      typewright_dom_gen::element_model::ElementModel::TextContent,
    ),
    (
      "SVGEllipseElement",
      typewright_dom_gen::element_model::ElementModel::ChildrenOnly,
    ),
    (
      "SVGFEBlendElement",
      typewright_dom_gen::element_model::ElementModel::ChildrenOnly,
    ),
    (
      "SVGFEColorMatrixElement",
      typewright_dom_gen::element_model::ElementModel::ChildrenOnly,
    ),
    (
      "SVGFEComponentTransferElement",
      typewright_dom_gen::element_model::ElementModel::ChildrenOnly,
    ),
    (
      "SVGFECompositeElement",
      typewright_dom_gen::element_model::ElementModel::ChildrenOnly,
    ),
    (
      "SVGFEConvolveMatrixElement",
      typewright_dom_gen::element_model::ElementModel::ChildrenOnly,
    ),
    (
      "SVGFEDiffuseLightingElement",
      typewright_dom_gen::element_model::ElementModel::ChildrenOnly,
    ),
    (
      "SVGFEDisplacementMapElement",
      typewright_dom_gen::element_model::ElementModel::ChildrenOnly,
    ),
    (
      "SVGFEDistantLightElement",
      typewright_dom_gen::element_model::ElementModel::ChildrenOnly,
    ),
    (
      "SVGFEDropShadowElement",
      typewright_dom_gen::element_model::ElementModel::ChildrenOnly,
    ),
    (
      "SVGFEFloodElement",
      typewright_dom_gen::element_model::ElementModel::ChildrenOnly,
    ),
    (
      "SVGFEFuncAElement",
      typewright_dom_gen::element_model::ElementModel::ChildrenOnly,
    ),
    (
      "SVGFEFuncBElement",
      typewright_dom_gen::element_model::ElementModel::ChildrenOnly,
    ),
    (
      "SVGFEFuncGElement",
      typewright_dom_gen::element_model::ElementModel::ChildrenOnly,
    ),
    (
      "SVGFEFuncRElement",
      typewright_dom_gen::element_model::ElementModel::ChildrenOnly,
    ),
    (
      "SVGFEGaussianBlurElement",
      typewright_dom_gen::element_model::ElementModel::ChildrenOnly,
    ),
    (
      "SVGFEImageElement",
      typewright_dom_gen::element_model::ElementModel::ChildrenOnly,
    ),
    (
      "SVGFEMergeElement",
      typewright_dom_gen::element_model::ElementModel::ChildrenOnly,
    ),
    (
      "SVGFEMergeNodeElement",
      typewright_dom_gen::element_model::ElementModel::ChildrenOnly,
    ),
    (
      "SVGFEMorphologyElement",
      typewright_dom_gen::element_model::ElementModel::ChildrenOnly,
    ),
    (
      "SVGFEOffsetElement",
      typewright_dom_gen::element_model::ElementModel::ChildrenOnly,
    ),
    (
      "SVGFEPointLightElement",
      typewright_dom_gen::element_model::ElementModel::ChildrenOnly,
    ),
    (
      "SVGFESpecularLightingElement",
      typewright_dom_gen::element_model::ElementModel::ChildrenOnly,
    ),
    (
      "SVGFESpotLightElement",
      typewright_dom_gen::element_model::ElementModel::ChildrenOnly,
    ),
    (
      "SVGFETileElement",
      typewright_dom_gen::element_model::ElementModel::ChildrenOnly,
    ),
    (
      "SVGFETurbulenceElement",
      typewright_dom_gen::element_model::ElementModel::ChildrenOnly,
    ),
    (
      "SVGFilterElement",
      typewright_dom_gen::element_model::ElementModel::ChildrenOnly,
    ),
    (
      "SVGForeignObjectElement",
      typewright_dom_gen::element_model::ElementModel::TextContent,
    ),
    (
      "SVGGElement",
      typewright_dom_gen::element_model::ElementModel::ChildrenOnly,
    ),
    (
      "SVGImageElement",
      typewright_dom_gen::element_model::ElementModel::ChildrenOnly,
    ),
    (
      "SVGLineElement",
      typewright_dom_gen::element_model::ElementModel::ChildrenOnly,
    ),
    (
      "SVGLinearGradientElement",
      typewright_dom_gen::element_model::ElementModel::ChildrenOnly,
    ),
    (
      "SVGMPathElement",
      typewright_dom_gen::element_model::ElementModel::ChildrenOnly,
    ),
    (
      "SVGMarkerElement",
      typewright_dom_gen::element_model::ElementModel::ChildrenOnly,
    ),
    (
      "SVGMaskElement",
      typewright_dom_gen::element_model::ElementModel::ChildrenOnly,
    ),
    (
      "SVGMetadataElement",
      typewright_dom_gen::element_model::ElementModel::TextContent,
    ),
    (
      "SVGPathElement",
      typewright_dom_gen::element_model::ElementModel::ChildrenOnly,
    ),
    (
      "SVGPatternElement",
      typewright_dom_gen::element_model::ElementModel::ChildrenOnly,
    ),
    (
      "SVGPolygonElement",
      typewright_dom_gen::element_model::ElementModel::ChildrenOnly,
    ),
    (
      "SVGPolylineElement",
      typewright_dom_gen::element_model::ElementModel::ChildrenOnly,
    ),
    (
      "SVGRadialGradientElement",
      typewright_dom_gen::element_model::ElementModel::ChildrenOnly,
    ),
    (
      "SVGRectElement",
      typewright_dom_gen::element_model::ElementModel::ChildrenOnly,
    ),
    (
      "SVGSVGElement",
      typewright_dom_gen::element_model::ElementModel::ChildrenOnly,
    ),
    (
      "SVGScriptElement",
      typewright_dom_gen::element_model::ElementModel::RawText,
    ),
    (
      "SVGSetElement",
      typewright_dom_gen::element_model::ElementModel::ChildrenOnly,
    ),
    (
      "SVGStopElement",
      typewright_dom_gen::element_model::ElementModel::ChildrenOnly,
    ),
    (
      "SVGStyleElement",
      typewright_dom_gen::element_model::ElementModel::RawText,
    ),
    (
      "SVGSwitchElement",
      typewright_dom_gen::element_model::ElementModel::ChildrenOnly,
    ),
    (
      "SVGSymbolElement",
      typewright_dom_gen::element_model::ElementModel::ChildrenOnly,
    ),
    (
      "SVGTSpanElement",
      typewright_dom_gen::element_model::ElementModel::TextContent,
    ),
    (
      "SVGTextElement",
      typewright_dom_gen::element_model::ElementModel::TextContent,
    ),
    (
      "SVGTextPathElement",
      typewright_dom_gen::element_model::ElementModel::TextContent,
    ),
    (
      "SVGTitleElement",
      typewright_dom_gen::element_model::ElementModel::TextContent,
    ),
    (
      "SVGUseElement",
      typewright_dom_gen::element_model::ElementModel::ChildrenOnly,
    ),
    (
      "SVGViewElement",
      typewright_dom_gen::element_model::ElementModel::ChildrenOnly,
    ),
  ]
  .into_iter()
  .map(|(name, model)| (std::string::String::from(name), model))
  .collect();
  std::assert_eq!(pinned.len(), 133);
  std::assert_eq!(models, pinned);
  let door: std::collections::BTreeSet<&str> = [
    "HTMLBodyElement",
    "HTMLButtonElement",
    "HTMLDataElement",
    "HTMLDataListElement",
    "HTMLDialogElement",
    "HTMLDivElement",
    "HTMLFieldSetElement",
    "HTMLFontElement",
    "HTMLFormElement",
    "HTMLHeadingElement",
    "HTMLLIElement",
    "HTMLLabelElement",
    "HTMLLegendElement",
    "HTMLMarqueeElement",
    "HTMLMeterElement",
    "HTMLOptionElement",
    "HTMLOutputElement",
    "HTMLParagraphElement",
    "HTMLProgressElement",
    "HTMLQuoteElement",
    "HTMLSpanElement",
    "HTMLTableCaptionElement",
    "HTMLTableCellElement",
    "HTMLTextAreaElement",
    "HTMLTimeElement",
    "HTMLTitleElement",
    "SVGDescElement",
    "SVGForeignObjectElement",
    "SVGMetadataElement",
    "SVGTSpanElement",
    "SVGTextElement",
    "SVGTextPathElement",
    "SVGTitleElement",
  ]
  .into_iter()
  .collect();
  std::assert_eq!(door.len(), 33);
  std::assert_eq!(
    models
      .iter()
      .filter(|(_, model)| **model == typewright_dom_gen::element_model::ElementModel::TextContent)
      .map(|(name, _)| name.as_str())
      .collect::<std::collections::BTreeSet<&str>>(),
    door
  );
  let classes: std::vec::Vec<(&std::string::String, std::vec::Vec<std::string::String>)> = dom
    .interfaces
    .keys()
    .filter(|name| dom.constructors.contains_key(*name))
    .map(|name| (name, typewright_dom_gen::ancestors::ancestors(&dom, name)))
    .collect();
  let concrete: std::collections::BTreeSet<&str> = classes
    .iter()
    .filter(|(name, ancestors)| {
      ancestors.iter().any(|ancestor| ancestor == "Element")
        && !classes.iter().any(|(_, below)| below.contains(name))
    })
    .map(|(name, _)| name.as_str())
    .collect();
  std::assert_eq!(
    typewright_dom_gen::content_models::CONTENT_MODELS
      .iter()
      .map(|(name, _, _)| *name)
      .collect::<std::collections::BTreeSet<&str>>(),
    concrete
  );
  for name in [
    "Node",
    "CharacterData",
    "Attr",
    "Element",
    "HTMLElement",
    "SVGElement",
    "HTMLMediaElement",
    "SVGGraphicsElement",
    "SVGGeometryElement",
    "SVGTextContentElement",
    "SVGTextPositioningElement",
    "SVGGradientElement",
    "SVGAnimationElement",
    "SVGComponentTransferFunctionElement",
    "HTMLTableDataCellElement",
  ] {
    std::assert!(!models.contains_key(name), "{name} has a model");
  }
  let text = match std::fs::read_to_string(
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("exclusions.toml"),
  ) {
    std::result::Result::Ok(text) => text,
    std::result::Result::Err(error) => std::panic!("exclusions.toml: {error}"),
  };
  let table = match typewright_dom_gen::read_exclusions::read_exclusions(&text, &dom) {
    std::result::Result::Ok(table) => table,
    std::result::Result::Err(error) => std::panic!("exclusions.toml: {error}"),
  };
  for (owner, member) in typewright_dom_gen::node_writers::NODE_WRITERS {
    std::assert!(
      table
        .write
        .iter()
        .chain(table.call.iter())
        .any(|entry| entry.owner == *owner && entry.member == *member),
      "{owner}.{member} is not excluded"
    );
  }
}

/// The model of the vendored ES2022 lib, its 57 files read through their pins, in `ES_LIB_FILES`' order.
fn es_lib() -> typewright_dom_gen::es_lib::EsLib {
  let directory = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
    .join(typewright_dom_gen::vendor_directory::VENDOR_DIRECTORY);
  let files: std::vec::Vec<(std::string::String, std::string::String)> =
    typewright_dom_gen::es_lib_files::ES_LIB_FILES
      .iter()
      .map(
        |pinned| match typewright_dom_gen::read_vendored::read_vendored(&directory, pinned) {
          std::result::Result::Ok(text) => (std::string::String::from(pinned.name), text),
          std::result::Result::Err(error) => std::panic!("{}: {error}", pinned.name),
        },
      )
      .collect();
  match typewright_dom_gen::model_es_lib::model_es_lib(&files) {
    std::result::Result::Ok(es) => es,
    std::result::Result::Err(error) => std::panic!("{error}"),
  }
}

#[test]
fn the_es_lib_models_its_declarations_and_names_what_it_leaves_out() {
  // Test: the 57 files of the ES2022 lib model with the pinned counts of each kind of declaration and of the names
  // left out; `Error` is an interface of `name`, `message` (writable), `stack?` and the ES2022 `cause?`, declared in
  // lib.es5.d.ts and re-opened in lib.es2022.error.d.ts; the global value `Error` is an `ErrorConstructor`, whose two
  // construct signatures (one from each file) give an `Error`; every name left out has a reason naming its file; the 29
  // interfaces pinned by name are kept without some members (the owner's rulings "Keep what lowers (Recommended)",
  // "Re-pin, pin dropped (Recommended)" and, once `this` lowers, "Re-pin, pin names (Recommended)"), each dropped
  // member's reason naming its file; and `PromiseConstructor` holds its one construct signature though its `all` is
  // dropped.
  // Justification: the ES agreement check compares the hand ES markers with this model, so it must hold `Error`
  // whole, as TypeScript folds its files, and `PromiseConstructor`'s construct signature, which `Block::new_promise`
  // is checked against; a change to what it represents must show here by count.
  let es = es_lib();
  let declarations = &es.declarations;
  let counts = std::collections::BTreeMap::from([
    ("interfaces", declarations.interfaces.len()),
    ("constructors", declarations.constructors.len()),
    ("typeof aliases", declarations.typeof_aliases.len()),
    ("globals", declarations.globals.len()),
    ("functions", declarations.functions.len()),
    ("namespaces", declarations.namespaces.len()),
    ("type aliases", declarations.type_aliases.len()),
    ("unrepresented", es.unrepresented.len()),
  ]);
  std::assert_eq!(
    counts,
    std::collections::BTreeMap::from([
      ("interfaces", 126),
      ("constructors", 0),
      ("typeof aliases", 0),
      ("globals", 33),
      ("functions", 11),
      ("namespaces", 0),
      ("type aliases", 11),
      ("unrepresented", 42),
    ])
  );
  std::assert!(
    es.unrepresented
      .values()
      .all(|reason| reason.starts_with("lib.")),
    "{:?}",
    es.unrepresented
  );
  let text = |member: &typewright_dom_gen::member::Member| {
    let key = match &member.key {
      typewright_dom_gen::member_key::MemberKey::Name(name) => name.clone(),
      other => std::format!("{other:?}"),
    };
    match &member.kind {
      typewright_dom_gen::member_kind::MemberKind::WritableProperty { ty, optional } => {
        std::format!(
          "{key}{}: {}",
          if *optional { "?" } else { "" },
          typewright_dom_gen::render_type::render_type(ty)
        )
      }
      typewright_dom_gen::member_kind::MemberKind::ReadonlyProperty { ty, optional } => {
        std::format!(
          "readonly {key}{}: {}",
          if *optional { "?" } else { "" },
          typewright_dom_gen::render_type::render_type(ty)
        )
      }
      typewright_dom_gen::member_kind::MemberKind::Constructor { signature } => std::format!(
        "new {}",
        typewright_dom_gen::render_type::render_type(
          &typewright_dom_gen::lib_type::LibType::Function(std::boxed::Box::new(signature.clone()))
        )
      ),
      typewright_dom_gen::member_kind::MemberKind::Call { signature } => std::format!(
        "call {}",
        typewright_dom_gen::render_type::render_type(
          &typewright_dom_gen::lib_type::LibType::Function(std::boxed::Box::new(signature.clone()))
        )
      ),
      other => std::format!("{key} {other:?}"),
    }
  };
  let error = &declarations.interfaces["Error"];
  std::assert_eq!(
    (
      error.members.iter().map(text).collect::<std::vec::Vec<_>>(),
      error.lines.clone()
    ),
    (
      std::vec![
        std::string::String::from("cause?: unknown"),
        std::string::String::from("name: string"),
        std::string::String::from("message: string"),
        std::string::String::from("stack?: string"),
      ],
      std::vec![23_u32, 1073],
    )
  );
  std::assert_eq!(
    std::format!("{:?}", declarations.globals["Error"]),
    "GlobalValue { name: \"Error\", ty: Reference { name: \"ErrorConstructor\", arguments: [] }, binding: Var, line: 1085 }"
  );
  let constructor = &declarations.interfaces["ErrorConstructor"];
  std::assert_eq!(
    constructor
      .members
      .iter()
      .map(text)
      .collect::<std::vec::Vec<_>>(),
    std::vec![
      std::string::String::from("new (message?: string, options?: ErrorOptions) => Error"),
      std::string::String::from("call (message?: string, options?: ErrorOptions) => Error"),
      std::string::String::from("new (message?: string) => Error"),
      std::string::String::from("call (message?: string) => Error"),
      std::string::String::from("readonly prototype: Error"),
    ]
  );
  std::assert_eq!(
    es.dropped
      .keys()
      .map(std::string::String::as_str)
      .collect::<std::vec::Vec<_>>(),
    std::vec![
      "Array",
      "ArrayBufferConstructor",
      "ArrayConstructor",
      "AsyncGenerator",
      "AsyncIterator",
      "CallableFunction",
      "ClassAccessorDecoratorContext",
      "ClassFieldDecoratorContext",
      "ClassGetterDecoratorContext",
      "ClassMethodDecoratorContext",
      "ClassSetterDecoratorContext",
      "Generator",
      "Iterator",
      "MapConstructor",
      "NewableFunction",
      "ObjectConstructor",
      "PromiseConstructor",
      "ProxyConstructor",
      "ReadonlyArray",
      "RegExpExecArray",
      "RegExpMatchArray",
      "SetConstructor",
      "StringConstructor",
      "Symbol",
      "SymbolConstructor",
      "TemplateStringsArray",
      "WeakKeyTypes",
      "WeakMapConstructor",
      "WeakSetConstructor",
    ]
  );
  std::assert!(
    es.dropped
      .values()
      .flatten()
      .all(|reason| reason.starts_with("lib.")),
    "{:?}",
    es.dropped
  );
  let promise = &declarations.interfaces["PromiseConstructor"];
  std::assert_eq!(
    promise
      .members
      .iter()
      .filter(|member| {
        std::matches!(
          member.kind,
          typewright_dom_gen::member_kind::MemberKind::Constructor { .. }
        )
      })
      .map(text)
      .collect::<std::vec::Vec<_>>(),
    std::vec![std::string::String::from(
      "new <T>(executor: (resolve: (value: T | PromiseLike<T>) => void, reject: (reason?: any) => void) => void) => Promise<T>"
    )]
  );
  std::assert!(
    es.dropped["PromiseConstructor"]
      .iter()
      .any(|reason| reason.starts_with("lib.es2015.promise.d.ts: line 37: "))
  );
}
