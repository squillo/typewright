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
//! - 2026-11-20T19:13:55Z @AI(PRD-875-EXT TW-7 step (a), on Scott's rulings "New dom-gen/ root", "Whole file, by area" and "Agreement check"): NEW.
//! - 2026-11-27T21:17:15Z @AI(PRD-875-EXT security landing SEC-2, on Scott's ruling "One reductive landing first"): a test that the refused tags are `script` alone, which the HTML and SVG tag maps declare, appended LAST.
//! - 2026-11-29T18:00:32Z @AI(PRD-875-EXT typed fixes, on Scott's ruling "Settled payloads only (Recommended)"): Check the pinned DOM declarations behind identity promise resolution.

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
  // entry would; and the refusal must reach the script element of both maps that have one (SEC-2, Scott's ruling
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
