//! The agreement check (the owner's ruling "Agreement check"): the crate's hand markers against the vendored lib.dom.d.ts.
//!
//! The hand surface is read from the checkout `crate_root` names (`src/rust/**` and the core's `DomInterface` table),
//! every fact is compared with the model (lib.webworker.d.ts's too, for `DomInterface::in_worker`), and every
//! difference must be a ledgered, proved deviation in
//! `tests/deviations.toml`. The second test breaks the source IN MEMORY, one marker at a time, and shows each break
//! fails the check: nothing under `src/` is edited.
//!
//! Revision History
//! - 2026-11-20T19:13:55Z @AI(typewright-v1 TW-7 step (a), on the owner's rulings "New dom-gen/ root", "Whole file, by area" and "Agreement check"): NEW.
//! - 2026-11-25T23:24:18Z @AI(typewright-v1 TW-7 step (e), on the owner's rulings "Admit in_worker names" and "Re-pin both"): the check also reads the vendored lib.webworker.d.ts (`lib_dom` takes the file's name), so the ten hand variants' `in_worker` are facts: the first test's 140 facts and 118 agreeing are 150 and 128, as "Re-pin both" permits; a test, appended last, breaks an `in_worker` answer.
//! - 2026-11-27T21:17:15Z @AI(typewright-v1 TW-7 security landing, on the owner's ruling "One reductive landing first"): a test, appended last: the HTML-sink entries of `exclusions.toml` name exactly the core's `HTML_SINK_NAMES`, read from `../src`, and a break on either side, made in memory, is refused.
//! - 2026-11-28T01:06:53Z @AI(typewright-v1 gate speed SPD-2, on the owner's ruling "dom-gen to lane A"): the hand sources and the core's HTML-sink names (the security landing's test) are read from `crate_root::crate_root()`; no expected value changed.
//! - 2026-11-29T18:17:35Z @AI(typewright-v1 TW-7 string or URL, on the owner's ruling "Structural name (Recommended)"): pin destination exclusions independently of other unmapped parameters.
//! - 2026-11-29T19:27:07Z @AI(typewright-v1 TW-7 collections, on the owner's ruling "One tree, checked"): check the ten hand element facts.
//! - 2026-12-01T15:49:21Z @AI(typewright-v1 tour gap G4 take-in, on the owner's rulings "Check against lib.dom (Recommended)" and "Add the 15th path (Recommended)"): the harness's reflected ARIA list (`harness/src/dom/aria_reflected.rs`, read through `crate_root`) is exactly lib.dom's `ARIAMixin` `string | null` properties in order; the test, appended LAST.
//! - 2026-12-01T18:15:32Z @AI(typewright-v1 tour gap G9, on the owner's ruling "Typed list recursion (Recommended)"): a test, appended last: `NodeListOf` and `HTMLCollectionOf` each declare `[Symbol.iterator]()` yielding their own type parameter, the parameter `src/rust/iterable.rs` gives each as its `Item`, and a widened iterator, made in memory, is refused.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-22T05:24:24Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Spell all (Recommended)"): Document and EventTarget are spelled through `LibClass`, so their two `no-spelling` entries left the ledger: 140 facts agree (was 138) and the kinds lose `no-spelling`; the break of Document's spelling is now to the lib class `Window`, an unledgered disagreement, and the three ledger breaks use the first entry left, `ancestors of Document`.
//! - 2026-12-22T16:46:54Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Make it total (Recommended)"): the `no-spelling` kind is gone with every marker's `None`, so the main test says so and the stale entry claims `ancestors-subset`; Document's break reads its `spelling`, one level deeper inside `Spelling::plain`.
//! - 2026-12-23T16:27:40Z @AI(typewright-v1 0.2.0 Phase C C+D, on the owner's rulings "B: Ambient+Reach (Recommended)" and "Yes, all of them (Recommended)"): the main test counts the seven hand markers' reach facts, which `check_reach` adds: 160 facts are 167 and the 140 that agree are 147 (the two expected values the ruling lists), and a new assertion, before the counts, says each marker's reach and that it agrees.
//! - 2026-12-24T21:53:28Z @AI(typewright-v1 0.2.0 Phase D step (b), on the owner's ruling "Hand-typed, lib-checked (Recommended)"): the hand ES markers against the vendored ES2022 lib (`check_es_agreement`), agreeing, and three breaks that each fail it; two tests and their readers, appended last.
//! - 2026-12-28T15:58:54Z @AI(typewright-v1 0.2.0 overlay promise, on the owner's rulings "resolve + Error reject (Recommended)" and "Keep what lowers (Recommended)"): the ES agreement check reads `es-deviations.toml` (`ES_LEDGER`, appended last), and the hand ES facts include `Block::new_promise`'s four.
//! - 2026-12-29T04:19:53Z @AI(typewright-v1 0.2.0 own arguments, on the owner's rulings "Typed, function bodies only (Recommended)" and "Void, 0-5 params (Recommended)"): the ES markers' test names `IArguments` among the markers, and its pinned facts gain `IArguments`'s spelling, ancestors and reach, each agreeing.
//! - 2026-12-30T06:00:13Z @AI(typewright-v1 0.2.0 Phase D step (b), Map and Set under the ES check, on the owner's ruling "Check in place (Recommended)"): the ES check reads `es_sources` (the hand sources and the core's names, appended last), and `the_hand_es_markers_agree_with_the_es_lib` pins the facts of `TsMap` and `TsSet`, checked where they live. `breaking_a_hand_es_marker_fails_the_es_check` breaks each.
//! - 2026-12-30T07:01:04Z @AI(typewright-v1 0.2.0 Phase D step (b), Map.delete, on the owner's ruling "Check in place (Recommended)"): the pinned ES facts gain `TsMap::delete`'s five.
//! - 2026-12-30T15:10:22Z @AI(typewright-v1 0.2.0 Phase D step (b), WeakSet, on the owner's ruling "Sealed WeakKey trait (Recommended)"): `the_hand_es_markers_agree_with_the_es_lib` names `WeakSet`'s 23 facts and its reach's entry; a break of its bound, appended to `breaking_a_hand_es_marker_fails_the_es_check`.

extern crate oxc as _;
extern crate serde as _;
extern crate sha2 as _;
extern crate syn as _;
extern crate thiserror as _;
extern crate toml as _;

const LEDGER: &str = include_str!("deviations.toml");

fn lib_dom(name: &str) -> typewright_dom_gen::declarations::Declarations {
  let directory = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
    .join(typewright_dom_gen::vendor_directory::VENDOR_DIRECTORY);
  let pinned = typewright_dom_gen::vendored_files::VENDORED_FILES
    .iter()
    .find(|pinned| pinned.name == name);
  let text = match pinned
    .map(|pinned| typewright_dom_gen::read_vendored::read_vendored(&directory, pinned))
  {
    std::option::Option::Some(std::result::Result::Ok(text)) => text,
    other => std::panic!("{name}: {other:?}"),
  };
  match typewright_dom_gen::parse_declarations::parse_declarations(&text) {
    std::result::Result::Ok(declarations) => declarations,
    std::result::Result::Err(error) => std::panic!("{error}"),
  }
}

fn hand_sources() -> std::vec::Vec<(std::string::String, std::string::String)> {
  match typewright_dom_gen::read_hand_sources::read_hand_sources(
    &typewright_dom_gen::crate_root::crate_root(),
  ) {
    std::result::Result::Ok(sources) => sources,
    std::result::Result::Err(error) => std::panic!("{error}"),
  }
}

fn check(
  declarations: &typewright_dom_gen::declarations::Declarations,
  sources: &[(std::string::String, std::string::String)],
  ledger: &str,
  worker: &typewright_dom_gen::declarations::Declarations,
) -> typewright_dom_gen::agreement::Agreement {
  match typewright_dom_gen::check_agreement::check_agreement(declarations, sources, ledger, worker)
  {
    std::result::Result::Ok(agreement) => agreement,
    std::result::Result::Err(error) => std::panic!("{error}"),
  }
}

#[test]
fn the_hand_markers_agree_with_lib_dom_through_the_ledger() {
  // Test: over the seven hand markers (21 members, 5 event keys, the 10-variant DomInterface table), the check
  // compares 167 facts (including the ten hand element answers and the seven markers' reaches, all agreeing); 147
  // agree exactly and the 20 that differ are exactly the ledger's entries, each of a kind
  // the check proved: 5 ancestors-subset, 10 owner-subtype, 1 redeclared, 1 parameter-subtype and 3 event-supertype.
  // Document and EventTarget are spelled through `LibClass` (the owner's ruling "Spell all (Recommended)"), so their
  // spellings agree, and every marker gives its spelling (the owner's ruling "Make it total (Recommended)"), so no
  // `no-spelling` kind is left. That corrects the study's count of 7 (the ledger's header maps them).
  // Justification: this is step (a)'s proof that each hand marker is a sound narrowing of the file; a count that
  // moved means a fact was added, lost or reclassified, and the ledger must say which.
  let declarations = lib_dom("lib.dom.d.ts");
  let agreement = check(
    &declarations,
    &hand_sources(),
    LEDGER,
    &lib_dom("lib.webworker.d.ts"),
  );
  let failures: std::vec::Vec<std::string::String> = agreement
    .disagreements
    .iter()
    .map(std::string::ToString::to_string)
    .collect();
  std::assert!(
    failures.is_empty(),
    "the agreement check fails:\n{}",
    failures.join("\n")
  );
  let members = agreement
    .findings
    .iter()
    .filter(|finding| {
      finding.fact.contains("::")
        && finding.fact.ends_with(" name")
        && !finding.fact.starts_with("DomInterface::")
    })
    .count();
  let keys = agreement
    .findings
    .iter()
    .filter(|finding| finding.fact.starts_with("event ") && finding.fact.ends_with(" name"))
    .count();
  let variants = agreement
    .findings
    .iter()
    .filter(|finding| finding.fact.starts_with("DomInterface::") && finding.fact.ends_with(" text"))
    .count();
  let markers: std::vec::Vec<&str> = agreement
    .findings
    .iter()
    .filter_map(|finding| finding.fact.strip_prefix("spelling of "))
    .collect();
  std::assert_eq!(
    markers,
    [
      "Document",
      "Element",
      "Event",
      "EventTarget",
      "HtmlElement",
      "HtmlVideoElement",
      "MouseEvent"
    ]
  );
  std::assert_eq!((members, keys, variants), (21, 5, 10));
  let reaches: std::vec::Vec<(&str, &str, bool)> = agreement
    .findings
    .iter()
    .filter_map(|finding| {
      finding
        .fact
        .strip_prefix("reach of ")
        .map(|marker| (marker, finding.hand.as_str(), finding.agrees))
    })
    .collect();
  std::assert_eq!(
    reaches,
    [
      ("Document", "DomOnly", true),
      ("Element", "DomOnly", true),
      ("Event", "Everywhere", true),
      ("EventTarget", "Everywhere", true),
      ("HtmlElement", "DomOnly", true),
      ("HtmlVideoElement", "DomOnly", true),
      ("MouseEvent", "DomOnly", true)
    ]
  );
  std::assert_eq!(agreement.findings.len(), 167);
  std::assert_eq!(
    agreement
      .findings
      .iter()
      .filter(|finding| finding.agrees)
      .count(),
    147
  );
  let ledger = match typewright_dom_gen::parse_ledger::parse_ledger(LEDGER) {
    std::result::Result::Ok(ledger) => ledger,
    std::result::Result::Err(error) => std::panic!("{error}"),
  };
  let mut kinds: std::collections::BTreeMap<&str, usize> = std::collections::BTreeMap::new();
  for entry in &ledger {
    *kinds.entry(entry.kind.text()).or_default() += 1;
  }
  std::assert_eq!(
    kinds,
    std::collections::BTreeMap::from([
      ("ancestors-subset", 5),
      ("event-supertype", 3),
      ("owner-subtype", 10),
      ("parameter-subtype", 1),
      ("redeclared", 1),
    ])
  );
}

fn broken(
  sources: &[(std::string::String, std::string::String)],
  file: &str,
  from: &str,
  to: &str,
) -> std::vec::Vec<(std::string::String, std::string::String)> {
  let mut changed = sources.to_vec();
  match changed.iter_mut().find(|(path, _)| path == file) {
    std::option::Option::Some((_, text)) => {
      std::assert_eq!(
        text.matches(from).count(),
        1,
        "{file} must hold {from:?} exactly once"
      );
      *text = text.replacen(from, to, 1);
    }
    std::option::Option::None => std::panic!("no hand source {file}"),
  }
  changed
}

#[test]
fn breaking_a_hand_marker_or_the_ledger_fails_the_check() {
  // Test: each break below is made to an in-memory copy of the source or ledger, and each fails the check with the
  // disagreement it names:
  // - Click delivering Event, and Element's `Extends<EventTarget>` removed: the ledgered fact changed (`Changed`);
  // - `contains` taking a string: no overload matches (`Unledgered`), and its parameter entry is `Stale`;
  // - Ended delivering MouseEvent (a subtype): no kind excuses it;
  // - `button` reading `buttons`: the name no longer folds;
  // - HtmlElement extending MouseEvent: not an ancestor;
  // - `DomInterface::Response` spelt `Request`, and Document spelt as the lib class `Window`;
  // - the ledger with a kind the check cannot prove, a blank reason, a duplicated entry, and an entry for a fact that
  //   agrees.
  // Justification: the check is only worth its pass if a hand marker that changes without its ledger, or a ledger
  // that claims what is not proved, fails it.
  let declarations = lib_dom("lib.dom.d.ts");
  let worker = lib_dom("lib.webworker.d.ts");
  let sources = hand_sources();
  let failures = |sources: &[(std::string::String, std::string::String)],
                  ledger: &str|
   -> std::vec::Vec<std::string::String> {
    check(&declarations, sources, ledger, &worker)
      .disagreements
      .iter()
      .map(std::string::ToString::to_string)
      .collect()
  };
  let fails_with = |found: std::vec::Vec<std::string::String>, expected: &str| {
    std::assert!(
      found.iter().any(|failure| failure == expected),
      "expected {expected:?} among {found:#?}"
    );
  };
  fails_with(
    failures(
      &broken(
        &sources,
        "src/rust/click.rs",
        "crate::rust::mouse_event::MouseEvent",
        "crate::rust::event::Event",
      ),
      LEDGER,
    ),
    "`event Click delivers`: the ledger pins `MouseEvent` against `PointerEvent`, but the hand now says `Event` and the file `PointerEvent`",
  );
  fails_with(
    failures(
      &broken(
        &sources,
        "src/rust/element.rs",
        "impl crate::rust::extends::Extends<crate::rust::event_target::EventTarget> for Element {}",
        "",
      ),
      LEDGER,
    ),
    "`ancestors of Element`: the ledger pins `EventTarget` against `ARIAMixin, Animatable, ChildNode, EventTarget, Node, NonDocumentTypeChildNode, ParentNode, Slottable`, but the hand now says `` and the file `ARIAMixin, Animatable, ChildNode, EventTarget, Node, NonDocumentTypeChildNode, ParentNode, Slottable`",
  );
  let string_contains = failures(
    &broken(
      &sources,
      "src/rust/element.rs",
      "other: &crate::rust::ex::Ex<'s, crate::rust::nullable::Nullable<Element>>",
      "other: &crate::rust::ex::Ex<'s, crate::rust::ts_string::TsString>",
    ),
    LEDGER,
  );
  fails_with(
    string_contains.clone(),
    "`Element::contains signature`: the hand says `(string) => boolean` and the file says `(other: Node | null) => boolean`, and no ledger entry names it",
  );
  fails_with(
    string_contains,
    "`Element::contains parameter 1`: the ledger names a fact that agrees or does not exist",
  );
  fails_with(
    failures(
      &broken(
        &sources,
        "src/rust/ended.rs",
        "crate::rust::event::Event",
        "crate::rust::mouse_event::MouseEvent",
      ),
      LEDGER,
    ),
    "`event Ended delivers`: the hand says `MouseEvent` and the file says `Event`, and no ledger entry names it",
  );
  fails_with(
    failures(
      &broken(
        &sources,
        "src/rust/mouse_event.rs",
        "self.read_member(\"button\")",
        "self.read_member(\"buttons\")",
      ),
      LEDGER,
    ),
    "`MouseEvent::button name`: the hand says `button` and the file says `buttons`, and no ledger entry names it",
  );
  fails_with(
    failures(
      &broken(
        &sources,
        "src/rust/html_element.rs",
        "Extends<crate::rust::element::Element> for HtmlElement",
        "Extends<crate::rust::mouse_event::MouseEvent> for HtmlElement",
      ),
      LEDGER,
    ),
    "`HtmlElement extends MouseEvent`: the hand says `MouseEvent` and the file says `(not an ancestor of HTMLElement)`, and no ledger entry names it",
  );
  fails_with(
    failures(
      &broken(
        &sources,
        "src/domain/ts_module/dom_interface.rs",
        "DomInterface::Response => \"Response\"",
        "DomInterface::Response => \"Request\"",
      ),
      LEDGER,
    ),
    "`DomInterface::Response text`: the hand says `Request` and the file says `Response`, and no ledger entry names it",
  );
  fails_with(
    failures(
      &broken(
        &sources,
        "src/rust/document.rs",
        "lib_class::LibClass::Document,\n        ),\n      ),\n    ))",
        "lib_class::LibClass::Window,\n        ),\n      ),\n    ))",
      ),
      LEDGER,
    ),
    "`spelling of Document`: the hand says `DomInterface::Lib(LibClass::Window)` and the file says `DomInterface::Lib(LibClass::Document)`, and no ledger entry names it",
  );
  let first = "[[deviation]]\nfact = \"ancestors of Document\"";
  std::assert_eq!(LEDGER.matches(first).count(), 1);
  let start = LEDGER.find(first).unwrap_or_default();
  let entry = &LEDGER[start
    ..LEDGER[start..]
      .find("\n\n")
      .map_or(LEDGER.len(), |end| start + end)];
  let blank = std::format!(
    "{}reason = \" \"",
    &entry[..entry.find("reason = ").unwrap_or(entry.len())]
  );
  fails_with(
    failures(
      &sources,
      &LEDGER.replacen("kind = \"ancestors-subset\"", "kind = \"owner-subtype\"", 1),
    ),
    "`ancestors of Document`: the ledger calls it owner-subtype, which the check cannot prove (it proves: ancestors-subset)",
  );
  fails_with(
    failures(&sources, &LEDGER.replacen(entry, &blank, 1)),
    "`ancestors of Document`: the ledger entry gives no reason",
  );
  fails_with(
    failures(&sources, &std::format!("{LEDGER}\n{entry}\n")),
    "`ancestors of Document`: the ledger names it twice",
  );
  fails_with(
    failures(
      &sources,
      &std::format!(
        "{LEDGER}\n[[deviation]]\nfact = \"spelling of Element\"\nkind = \"ancestors-subset\"\nhand = \"DomInterface::Element\"\nlib = \"DomInterface::Element\"\nreason = \"r\"\n"
      ),
    ),
    "`spelling of Element`: the ledger names a fact that agrees or does not exist",
  );
}

#[test]
fn breaking_a_hand_in_worker_answer_fails_the_check() {
  // Test: in an in-memory copy of the core's `DomInterface` table, `Event` answering false and `Element` answering
  // true from `in_worker` each fail the check, naming the variant, the hand's answer and lib.webworker.d.ts's.
  // Justification: the owner's ruling "Admit in_worker names" has the audit admit a hand interface in a worker by this
  // answer; a false `true` lets a page-only class into a worker's script, and a false `false` refuses one it has.
  let declarations = lib_dom("lib.dom.d.ts");
  let worker = lib_dom("lib.webworker.d.ts");
  let sources = hand_sources();
  let table = "src/domain/ts_module/dom_interface.rs";
  let failures = |sources: &[(std::string::String, std::string::String)]| {
    check(&declarations, sources, LEDGER, &worker)
      .disagreements
      .iter()
      .map(std::string::ToString::to_string)
      .collect::<std::vec::Vec<_>>()
  };
  std::assert_eq!(
    failures(&broken(
      &sources,
      table,
      "DomInterface::Event | DomInterface::Response => true,",
      "DomInterface::Response => true,\n      DomInterface::Event => false,",
    )),
    [
      "`DomInterface::Event in_worker`: the hand says `false` and the file says `true`, and no ledger entry names it"
    ]
  );
  std::assert_eq!(
    failures(&broken(
      &sources,
      table,
      "      DomInterface::Element\n      | DomInterface::HtmlElement\n      | DomInterface::HtmlVideoElement\n      | DomInterface::MouseEvent",
      "      DomInterface::Element => true,\n      DomInterface::HtmlElement\n      | DomInterface::HtmlVideoElement\n      | DomInterface::MouseEvent",
    )),
    [
      "`DomInterface::Element in_worker`: the hand says `true` and the file says `false`, and no ledger entry names it"
    ]
  );
}

#[test]
fn the_html_sinks_the_exclusion_table_lists_are_the_names_the_core_refuses() {
  // Test: the members of `exclusions.toml`'s HTML-sink entries are exactly the strings of the core's `HTML_SINK_NAMES`
  // (`../src/domain/ts_module/html_sink_names.rs`); the same table with `srcdoc`'s reason retitled, and the core with
  // `execCommand` dropped, each disagree.
  // Justification: one table of HTML parsers (the owner's ruling "One reductive landing first"): a sink only dom-gen
  // excludes is a member the crate's untyped model can still write, and a name only the core refuses is a sink the
  // generator does not know to exclude. The two breaks are made in memory; no file is edited.
  let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
  let read = |path: std::path::PathBuf| match std::fs::read_to_string(&path) {
    std::result::Result::Ok(text) => text,
    std::result::Result::Err(error) => std::panic!("{}: {error}", path.display()),
  };
  let exclusions = read(root.join("exclusions.toml"));
  let core = read(
    typewright_dom_gen::crate_root::crate_root().join("src/domain/ts_module/html_sink_names.rs"),
  );
  let dom = lib_dom("lib.dom.d.ts");
  let table = |text: &str| match typewright_dom_gen::read_exclusions::read_exclusions(text, &dom) {
    std::result::Result::Ok(table) => table,
    std::result::Result::Err(error) => std::panic!("{error}"),
  };
  std::assert_eq!(
    typewright_dom_gen::check_sink_names::check_sink_names(&core, &table(&exclusions)),
    std::result::Result::Ok(())
  );
  let retitled = exclusions.replace(
    "member = \"srcdoc\"\nreason = \"an HTML sink",
    "member = \"srcdoc\"\nreason = \"a frame's document",
  );
  std::assert_ne!(retitled, exclusions);
  std::assert!(
    typewright_dom_gen::check_sink_names::check_sink_names(&core, &table(&retitled)).is_err()
  );
  let dropped = core.replace("  \"execCommand\",\n", "");
  std::assert_ne!(dropped, core);
  std::assert!(
    typewright_dom_gen::check_sink_names::check_sink_names(&dropped, &table(&exclusions)).is_err()
  );
}

#[test]
fn the_url_destinations_stay_excluded_when_their_parameter_maps()
-> std::result::Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: read the validated production table and check each URL destination by owner and operation.
  // Justification: later support for other parameters or overloads must preserve the same boundary for both arms.
  let dom = lib_dom("lib.dom.d.ts");
  let text = std::fs::read_to_string(
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("exclusions.toml"),
  )?;
  let table = typewright_dom_gen::read_exclusions::read_exclusions(&text, &dom)?;
  for (entries, owner, member) in [
    (&table.write, "Location", "href"),
    (&table.call, "Location", "assign"),
    (&table.call, "Location", "replace"),
    (&table.call, "Window", "open"),
    (&table.call, "Document", "open"),
    (&table.call, "Navigation", "navigate"),
    (&table.call, "ServiceWorkerContainer", "register"),
    (&table.call, "Worklet", "addModule"),
    (&table.call, "History", "pushState"),
    (&table.call, "History", "replaceState"),
    (&table.call, "NavigationPrecommitController", "redirect"),
    (
      &table.call,
      "NavigatorContentUtils",
      "registerProtocolHandler",
    ),
    (&table.statics, "Response", "redirect"),
  ] {
    std::assert!(
      entries
        .iter()
        .any(|entry| entry.owner == owner && entry.member == member),
      "{owner}.{member}"
    );
  }
  std::result::Result::Ok(())
}

#[test]
fn the_harness_reflects_exactly_the_string_or_null_properties_of_aria_mixin() {
  // Test: the names `ARIA_REFLECTED` lists in `harness/src/dom/aria_reflected.rs` are, in order, the properties of
  // lib.dom's `ARIAMixin` typed `string | null` (43 `aria*` names and `role`); the list with `ariaBusy` dropped, and
  // with `ariaActiveDescendantElement` (typed `Element | null`) added, each disagree.
  // Justification: the harness reflects each listed name as its content attribute, so a TypeScript upgrade that adds
  // an ARIA string property must fail here by name rather than leave a generated setter the host does not reflect, and
  // an element-reference property must never be reflected as text. The two breaks are made in memory.
  let harness = match std::fs::read_to_string(
    typewright_dom_gen::crate_root::crate_root().join("harness/src/dom/aria_reflected.rs"),
  ) {
    std::result::Result::Ok(text) => text,
    std::result::Result::Err(error) => std::panic!("aria_reflected.rs: {error}"),
  };
  let listed = |text: &str| -> std::vec::Vec<std::string::String> {
    text
      .split_once("pub const ARIA_REFLECTED")
      .and_then(|(_, rest)| rest.split_once("= ["))
      .and_then(|(_, rest)| rest.split_once("];"))
      .map(|(body, _)| {
        body
          .split(',')
          .map(str::trim)
          .filter(|item| !item.is_empty())
          .map(|item| item.trim_matches('"').to_string())
          .collect()
      })
      .unwrap_or_default()
  };
  let dom = lib_dom("lib.dom.d.ts");
  let string_or_null = typewright_dom_gen::lib_type::LibType::Union(std::vec![
    typewright_dom_gen::lib_type::LibType::Keyword(typewright_dom_gen::keyword::Keyword::String),
    typewright_dom_gen::lib_type::LibType::Keyword(typewright_dom_gen::keyword::Keyword::Null),
  ]);
  let expected: std::vec::Vec<std::string::String> = dom
    .interfaces
    .get("ARIAMixin")
    .map(|mixin| {
      mixin
        .members
        .iter()
        .filter_map(|member| match (&member.key, &member.kind) {
          (
            typewright_dom_gen::member_key::MemberKey::Name(name),
            typewright_dom_gen::member_kind::MemberKind::WritableProperty {
              ty,
              optional: false,
            },
          ) if *ty == string_or_null => std::option::Option::Some(name.clone()),
          _ => std::option::Option::None,
        })
        .collect()
    })
    .unwrap_or_default();
  std::assert_eq!(expected.len(), 44, "{expected:?}");
  std::assert_eq!(
    expected.last().map(std::string::String::as_str),
    std::option::Option::Some("role")
  );
  std::assert_eq!(listed(&harness), expected);
  let dropped = harness.replace("  \"ariaBusy\",\n", "");
  std::assert_ne!(dropped, harness);
  std::assert_ne!(listed(&dropped), expected);
  let added = harness.replace(
    "  \"ariaAtomic\",\n",
    "  \"ariaActiveDescendantElement\",\n  \"ariaAtomic\",\n",
  );
  std::assert_ne!(added, harness);
  std::assert_ne!(listed(&added), expected);
}

#[test]
fn both_generic_dom_collections_iterate_their_own_item_type() {
  // Test: in lib.dom.d.ts, `NodeListOf<TNode extends Node>` and `HTMLCollectionOf<T extends Element>` each have one
  // type parameter, constrained as the crate's markers bound theirs, and declare `[Symbol.iterator]()` with no
  // parameter returning `ArrayIterator` of that parameter; `src/rust/iterable.rs`, read through `crate_root`, gives
  // each the parameter as its `Item`. The file with `NodeListOf`'s iterator yielding `Node`, and with
  // `HTMLCollectionOf`'s yielding `Element`, each disagree.
  // Justification: `Block::walk` prints `for (const item of list)` with no annotation, so TypeScript types the item
  // through the list's iterator alone; the crate's `Iterable` claims the item is the marker's parameter, and a
  // TypeScript upgrade that widened either iterator must fail here by name rather than leave the walk's item typed
  // more narrowly than the compiler types it. The two breaks are made in memory.
  let directory = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
    .join(typewright_dom_gen::vendor_directory::VENDOR_DIRECTORY);
  let pinned = typewright_dom_gen::vendored_files::VENDORED_FILES
    .iter()
    .find(|pinned| pinned.name == "lib.dom.d.ts");
  let text = match pinned
    .map(|pinned| typewright_dom_gen::read_vendored::read_vendored(&directory, pinned))
  {
    std::option::Option::Some(std::result::Result::Ok(text)) => text,
    other => std::panic!("lib.dom.d.ts: {other:?}"),
  };
  let reference = |name: &str| typewright_dom_gen::lib_type::LibType::Reference {
    name: std::string::String::from(name),
    arguments: std::vec::Vec::new(),
  };
  // The interface's one type parameter, when it is constrained by `bound` and the interface's iterator, taking no
  // parameter, yields exactly it.
  let iterates_its_parameter =
    |declarations: &typewright_dom_gen::declarations::Declarations, name: &str, bound: &str| {
      declarations.interfaces.get(name).and_then(|interface| {
        match interface.type_parameters.as_slice() {
          [parameter] if parameter.constraint == std::option::Option::Some(reference(bound)) => {
            let yields = typewright_dom_gen::lib_type::LibType::Reference {
              name: std::string::String::from("ArrayIterator"),
              arguments: std::vec![reference(&parameter.name)],
            };
            interface
              .members
              .iter()
              .any(|member| match (&member.key, &member.kind) {
                (
                  typewright_dom_gen::member_key::MemberKey::Symbol(symbol),
                  typewright_dom_gen::member_kind::MemberKind::Method {
                    signature,
                    optional: false,
                  },
                ) => {
                  symbol == "iterator"
                    && signature.type_parameters.is_empty()
                    && signature.this.is_none()
                    && signature.parameters.is_empty()
                    && signature.returns == yields
                }
                _ => false,
              })
              .then(|| parameter.name.clone())
          }
          _ => std::option::Option::None,
        }
      })
    };
  let dom = lib_dom("lib.dom.d.ts");
  std::assert_eq!(
    iterates_its_parameter(&dom, "NodeListOf", "Node").as_deref(),
    std::option::Option::Some("TNode")
  );
  std::assert_eq!(
    iterates_its_parameter(&dom, "HTMLCollectionOf", "Element").as_deref(),
    std::option::Option::Some("T")
  );
  let iterable = match std::fs::read_to_string(
    typewright_dom_gen::crate_root::crate_root().join("src/rust/iterable.rs"),
  ) {
    std::result::Result::Ok(text) => text,
    std::result::Result::Err(error) => std::panic!("iterable.rs: {error}"),
  };
  let compact: std::string::String = iterable.split_whitespace().collect();
  std::assert!(
    compact.contains(
      "Iterableforcrate::rust::dom::core::node_list_of::NodeListOf<TNode>{typeItem=TNode;}"
    ),
    "{iterable}"
  );
  std::assert!(
    compact.contains(
      "Iterableforcrate::rust::dom::core::html_collection_of::HtmlCollectionOf<T>{typeItem=T;}"
    ),
    "{iterable}"
  );
  let parsed = |text: &str| match typewright_dom_gen::parse_declarations::parse_declarations(text) {
    std::result::Result::Ok(declarations) => declarations,
    std::result::Result::Err(error) => std::panic!("{error}"),
  };
  let widened_list = text.replace(
    "interface NodeListOf<TNode extends Node> {\n    [Symbol.iterator](): ArrayIterator<TNode>;",
    "interface NodeListOf<TNode extends Node> {\n    [Symbol.iterator](): ArrayIterator<Node>;",
  );
  std::assert_ne!(widened_list, text);
  std::assert_eq!(
    iterates_its_parameter(&parsed(&widened_list), "NodeListOf", "Node"),
    std::option::Option::None
  );
  let widened_collection = text.replace(
    "interface HTMLCollectionOf<T extends Element> {\n    [Symbol.iterator](): ArrayIterator<T>;",
    "interface HTMLCollectionOf<T extends Element> {\n    [Symbol.iterator](): ArrayIterator<Element>;",
  );
  std::assert_ne!(widened_collection, text);
  std::assert_eq!(
    iterates_its_parameter(&parsed(&widened_collection), "HTMLCollectionOf", "Element"),
    std::option::Option::None
  );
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

/// The ES agreement of `sources` against `es`.
fn check_es(
  es: &typewright_dom_gen::es_lib::EsLib,
  sources: &[(std::string::String, std::string::String)],
) -> typewright_dom_gen::agreement::Agreement {
  let ledger = match typewright_dom_gen::parse_ledger::parse_ledger(ES_LEDGER) {
    std::result::Result::Ok(ledger) => ledger,
    std::result::Result::Err(error) => std::panic!("{error}"),
  };
  match typewright_dom_gen::check_es_agreement::check_es_agreement(es, sources, &ledger) {
    std::result::Result::Ok(agreement) => agreement,
    std::result::Result::Err(error) => std::panic!("{error}"),
  }
}

#[test]
fn the_hand_es_markers_agree_with_the_es_lib() {
  // Test: over the hand ES markers under src/rust/es/ (today `Error`, `IArguments`, `WeakSet`, `Block::new_error`
  // and `Block::new_promise`) and the language markers `TsMap` and `TsSet`, checked where they live, the ES agreement
  // check compares exactly the pinned facts, and every one agrees or is accepted by the ES ledger (`Block::new_promise
  // parameter 1`, its narrowed executor; `spelling of TsMap`, instantiated; the reach of `TsMap`, of `TsSet` and of
  // `WeakSet`, their argument's).
  // Justification: the owner's ruling "Hand-typed, lib-checked (Recommended)" makes each hand ES built-in proved
  // against the vendored ES2022 lib; a fact that appears, disappears or disagrees must show here.
  let agreement = check_es(&es_lib(), &es_sources());
  let failures: std::vec::Vec<std::string::String> = agreement
    .disagreements
    .iter()
    .map(std::string::ToString::to_string)
    .collect();
  std::assert!(
    failures.is_empty(),
    "the ES agreement check fails:\n{}",
    failures.join("\n")
  );
  let facts: std::vec::Vec<&str> = agreement
    .findings
    .iter()
    .map(|finding| finding.fact.as_str())
    .collect();
  std::assert_eq!(
    facts,
    std::vec![
      "spelling of Error",
      "spelling of IArguments",
      "spelling of WeakSet",
      "spelling of TsMap",
      "spelling of TsSet",
      "ancestors of Error",
      "ancestors of IArguments",
      "ancestors of WeakSet",
      "ancestors of TsMap",
      "ancestors of TsSet",
      "reach of Error",
      "reach of IArguments",
      "reach of WeakSet",
      "reach of TsMap",
      "reach of TsSet",
      "Error::message name",
      "Error::message owner",
      "Error::message access",
      "Error::message return",
      "WeakSet::add name",
      "WeakSet::add owner",
      "WeakSet::add access",
      "WeakSet::add parameter 1",
      "WeakSet::add return",
      "WeakSet::has name",
      "WeakSet::has owner",
      "WeakSet::has access",
      "WeakSet::has parameter 1",
      "WeakSet::has return",
      "WeakSet::delete name",
      "WeakSet::delete owner",
      "WeakSet::delete access",
      "WeakSet::delete parameter 1",
      "WeakSet::delete return",
      "TsMap::has name",
      "TsMap::has owner",
      "TsMap::has access",
      "TsMap::has parameter 1",
      "TsMap::has return",
      "TsMap::set name",
      "TsMap::set owner",
      "TsMap::set access",
      "TsMap::set parameter 1",
      "TsMap::set parameter 2",
      "TsMap::set return",
      "TsMap::delete name",
      "TsMap::delete owner",
      "TsMap::delete access",
      "TsMap::delete parameter 1",
      "TsMap::delete return",
      "TsMap::get name",
      "TsMap::get owner",
      "TsMap::get access",
      "TsMap::get parameter 1",
      "TsMap::get return",
      "TsSet::add name",
      "TsSet::add owner",
      "TsSet::add access",
      "TsSet::add parameter 1",
      "TsSet::add return",
      "TsSet::has name",
      "TsSet::has owner",
      "TsSet::has access",
      "TsSet::has parameter 1",
      "TsSet::has return",
      "TsSet::delete name",
      "TsSet::delete owner",
      "TsSet::delete access",
      "TsSet::delete parameter 1",
      "TsSet::delete return",
      "Block::new_error name",
      "Block::new_error class",
      "Block::new_error parameter 1",
      "Block::new_error return",
      "Block::new_promise name",
      "Block::new_promise class",
      "Block::new_promise parameter 1",
      "Block::new_promise return",
    ]
  );
}

#[test]
fn breaking_a_hand_es_marker_fails_the_es_check() {
  // Test: each break below is made to an in-memory copy of the hand sources, and each fails the ES agreement check with
  // a disagreement naming the fact it broke: `Error` spelt `Errors`, `message` reading `messages`, and `new_error`
  // taking a number, which matches no construct signature of `ErrorConstructor`; `TsMap` spelt with a number key,
  // `TsMap::set` returning a map of numbers where `this` is the map of its own `T`, `TsSet` spelt `WeakMap` through the
  // core's names, `TsSet::add` calling `delete`, `TsSet` reached only in the DOM, where its ledger entry names its
  // argument's reach, and `WeakSet` taking a `T` bounded by `NonNull`, which stands for no lib type, where the lib's
  // `T` extends `WeakKey`.
  // Justification: the check is only worth its pass if a hand ES marker that drifts from the lib fails it.
  let es = es_lib();
  let sources = es_sources();
  let fails_on = |file: &str, from: &str, to: &str, fact: &str| {
    let found: std::vec::Vec<std::string::String> =
      check_es(&es, &broken(&sources, file, from, to))
        .disagreements
        .iter()
        .map(std::string::ToString::to_string)
        .collect();
    std::assert!(
      found.iter().any(|failure| failure.contains(fact)),
      "expected a disagreement on {fact:?} among {found:#?}"
    );
  };
  fails_on(
    "src/rust/es/error.rs",
    "JsIdent::new(\"Error\")?,",
    "JsIdent::new(\"Errors\")?,",
    "spelling of Error",
  );
  fails_on(
    "src/rust/es/error.rs",
    "self.read_member(\"message\")",
    "self.read_member(\"messages\")",
    "Error::message name",
  );
  fails_on(
    "src/rust/es/new_error.rs",
    "message: &crate::rust::ex::Ex<'s, crate::rust::ts_string::TsString>",
    "message: &crate::rust::ex::Ex<'s, crate::rust::ts_number::TsNumber>",
    "Block::new_error signature",
  );
  fails_on(
    "src/rust/ts_map.rs",
    "std::vec![crate::domain::ts_module::types::TsType::String, value],",
    "std::vec![crate::domain::ts_module::types::TsType::Number, value],",
    "spelling of TsMap",
  );
  fails_on(
    "src/rust/ts_map.rs",
    "-> std::result::Result<crate::rust::ex::Ex<'s, TsMap<T>>, crate::error::build_error::BuildError>",
    "-> std::result::Result<crate::rust::ex::Ex<'s, TsMap<crate::rust::ts_number::TsNumber>>, crate::error::build_error::BuildError>",
    "TsMap::set signature",
  );
  fails_on(
    "src/rust/ts_set.rs",
    "crate::domain::ts_module::host_member::SET_CLASS,",
    "crate::domain::ts_module::host_member::WEAK_MAP,",
    "spelling of TsSet",
  );
  fails_on(
    "src/rust/ts_set.rs",
    "crate::domain::ts_module::host_member::SET_ADD,",
    "crate::domain::ts_module::host_member::MAP_DELETE,",
    "TsSet::add name",
  );
  fails_on(
    "src/rust/ts_set.rs",
    "type Reach = <T as crate::rust::ambient::Ambient>::Reach;",
    "type Reach = crate::rust::dom_only::DomOnly;",
    "reach of TsSet",
  );
  fails_on(
    "src/rust/es/weak_set.rs",
    "impl<T: crate::rust::weak_key::WeakKey> crate::rust::ty::Ty for WeakSet<T> {",
    "impl<T: crate::rust::non_null::NonNull> crate::rust::ty::Ty for WeakSet<T> {",
    "spelling of WeakSet",
  );
}

/// The ES deviation ledger, passed to every ES agreement check.
const ES_LEDGER: &str = include_str!("es-deviations.toml");

/// The sources the ES check reads: the hand sources, and `src/domain/ts_module/host_member.rs`, the core's names, which
/// the language markers name their members and classes by.
fn es_sources() -> std::vec::Vec<(std::string::String, std::string::String)> {
  let path = "src/domain/ts_module/host_member.rs";
  let mut sources = hand_sources();
  match std::fs::read_to_string(typewright_dom_gen::crate_root::crate_root().join(path)) {
    std::result::Result::Ok(text) => sources.push((std::string::String::from(path), text)),
    std::result::Result::Err(error) => std::panic!("{path}: {error}"),
  }
  sources
}
