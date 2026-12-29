//! `area_files`: `src/rust/dom.rs`, each area's module file and each generated marker, formatted, with the `dom-*`
//! features they need.
//!
//! The markers are placed by `dom-gen/areas.toml`. A marker's module is its lib name in snake case
//! (`HTMLDivElement` is `html_div_element`), under its area's module, so its path is
//! `crate::rust::dom::<area>::<module>::<Marker>`; a marker whose module would be its area's own name (`Window`) is
//! declared in the area's file, as `crate::rust::dom::window::Window`. It extends every ancestor that has a marker,
//! generated or hand; an ancestor with none (`Error`, from the ES library, or a generic) is left out, which only
//! narrows. Each area's feature turns on the core and the area of every ancestor; `dom-all` turns on every area.
//!
//! Each marker's file also holds its member code (`member_files`), then the impl of its constants, if it holds any;
//! a hand marker's member code and constants are their own module in the core area, named for its lib name; and
//! `src/rust/dom/prelude.rs` re-exports every member trait. A marker file that holds constants carries the
//! `constant_line`. An area module does not: no marker that holds a constant is its area's eponym.
//! A marker file that `Animatable.animate`'s narrowings reach carries the `keyframe_animation_line`; an area module
//! does not, since none of them reaches an area's eponym.
//!
//! A file's (c)-2 members line and its (c)-3, FnN, dictionaries and literal enums lines are derived from its text as
//! those mechanisms left it: the marker with its earlier items (`MemberCode::earlier`), without the members of the
//! optional and rest arguments, index reads and Promise spelling mechanisms. The constants line and those two
//! mechanisms' own lines, `trailing_line` and `index_line`, are derived from its text as they left it: the marker with
//! its items without the members that name a promise (`MemberCode::before_promise`), its constants with them (the owner's
//! rulings "Earlier lines on earlier text" and "Out of every earlier line").
//!
//! A generated class's statics (its class reads) and the globals an interface declares (`class_and_global_items`)
//! end its marker file, after its constants. The lines named above are derived without them, and the
//! `promise_line`, `class_read_line` and `global_line` from the whole file; a dictionary file carries the
//! `promise_line` of its items. An area module's eponym is its whole text, with its earlier text and its text before
//! promises for the lines read from them.
//!
//! A generated class whose constructor is overloaded ends its file with its checked constructor arguments
//! (`MemberCode::constructors`), after everything else. No line but the `constructor_line` is derived from them.
//! Every file that holds a `Ty` impl, an eponym's included, ends its history with the `spelling_line`, derived from
//! the whole file.
//!
//! Each generated marker's reach is `src/rust/dom_reach.rs` (`render_reach`), not its own file, so no marker's history
//! changes with it: one `reach_of!` per area lists the area's markers but its maps, each `Everywhere` when
//! lib.webworker.d.ts declares its name too (`worker_has`, over `Tables::worker`), `DomOnly` otherwise, and the DOM
//! collections follow, `DomOnly` at their bound. The hand `src/rust/mod.rs` declares it, so rustfmt lays it out in a
//! run of its own, and it is the last file.
//!
//! Every dictionary a script can build, and every string-literal type, has a file of its own too, placed by
//! `dictionary_areas` in one call: with the declarations that mention it when they agree, in the core otherwise. A
//! literal type's file holds its Rust enum, which is also its marker.
//!
//! Every event map, and each tag map of the lookup order (`tag_lookup`), is placed by the same rule once the literal
//! types are, after the areas' dependencies are fixed (a map's file names no ancestor, so it adds no feature edge),
//! and gets a file of its key impls (`render_key_code`, documented by `render_map_doc`); the keys themselves are
//! `src/rust/dom/events.rs` and `src/rust/dom/tags.rs`, declared in `dom.rs` with `dom-core`. A keyed target's
//! marker file ends with its `ListenTarget` impl, after its class reads and globals, and neither it nor a keyed
//! member is in the text the earlier lines are derived from. A file that holds one carries the `listen_line`, one with a keyed
//! member the `tag_line`, an area module that declares a map's module the `key_map_line`, and a tag map that declares a
//! refused tag (`script`, which has no impl there) the `refused_tag_line`, after its NEW line.
//!
//! Every line but the `array_line` is derived from a file's text as the mechanisms before arrays left it
//! (`MemberCode::before_arrays`, `class_and_global_before_arrays`), and the literal enums lines from whether its
//! marker widened before arrays. A dictionary only arrays made buildable (`array_born_dictionaries`) is NEW with
//! arrays. Such dictionaries are placed with the others, so they may move a dictionary or literal type to another area:
//! the placement before arrays is kept, a move it made counts for the arrays line and not the literal enums line, and
//! an area module's earlier lines read the dictionaries and literal types it declared before arrays. A file carries
//! the `array_line` when its text names an array marker or the path of a dictionary or literal type arrays made
//! buildable or moved, when it is a literal type arrays moved (whose text names no path, not even its own), when a
//! dictionary's marker widens only since arrays, or when an area module's modules are not the ones it declared before
//! arrays (the arrays extension of the owner's rulings "Earlier lines on earlier text" and "Out of every earlier line").
//!
//! The `URLPatternInit` dictionary, and any dictionary that extends it, extends `StringOrUrlPatternInit`. That edge
//! is in its file only, after every view an earlier line is derived from, and a file or area module that names the
//! union carries that union's line.
//!
//! A concrete element marker (`element_models`) ends its file with its `ContentModel` impl, after everything else,
//! its constructors included; no line but the `content_model_line` is derived from it. An area module does not carry
//! it: no element marker is its area's eponym.
//!
//! Revision History
//! - 2026-11-21T08:21:34Z @AI(typewright-v1 TW-7 (c)-1, on the owner's rulings "Whole file, by area" and "Markers first"): NEW.
//! - 2026-11-21T14:33:06Z @AI(typewright-v1 TW-7 (c)-2, on the owner's rulings "Traits + prelude", "Exclude them too" and "Generated pub use file"): each marker's member code, the hand markers' member modules in the core area, and the prelude; and its first test, that a hand members module at a generated marker's path is refused.
//! - 2026-11-22T00:32:26Z @AI(typewright-v1 TW-7 (c)-3, the plan's "`Assignable` and `T <: T|null`" mechanism): each marker file, area module and hand members file carries the `assignable_line` of its items.
//! - 2026-11-22T22:19:00Z @AI(typewright-v1 TW-7 (c) FnN, on the owner's rulings "Fn1 through Fn5 now", "Void returns only" and "Map structurally"): each marker file and area module also carries the `function_line` of its items.
//! - 2026-11-23T00:44:05Z @AI(typewright-v1 TW-7 (c) dictionaries, on the owner's rulings "Plan's builder", "Read trait", "Extends edges" and "Skip unmapped"): every buildable dictionary is placed (`dictionary_areas`) and gets a marker file with its own doc; the area dependencies and the member files see them; a marker file and an area module that name a dictionary marker carry the `dictionary_line`.
//! - 2026-11-23T06:38:40Z @AI(typewright-v1 TW-7 (c) dictionaries): `member_files` no longer takes `rust_names` (each path ends in its marker's Rust name), so it is not passed.
//! - 2026-11-23T06:54:45Z @AI(typewright-v1 TW-7 (c) dictionaries, piece 2, on the owner's ruling "Plan's builder"): a dictionary file's history is its NEW line and the builder line, which every dictionary file gets. It no longer takes the `assignable_line` and `function_line` of its text: those mechanisms came before dictionary files existed. That fixes forward f6b83fc, which gave `AudioDecoderInit` and `VideoDecoderInit` the FnN line for their callback reads.
//! - 2026-11-23T14:07:39Z @AI(typewright-v1 TW-7 (c) literal enums, on the owner's rulings "Enum is the marker" and "N prefix, Empty"): every literal type (`literal_aliases`) is a marker while the buildable dictionaries are found, is placed in the same call as the dictionaries, so one that went to the core for want of a referrer has no say (the owner's ruling "Apply rule 5"), and gets a file of its Rust enum (`render_literal_enum`, `render_literal_enum_doc`); a dictionary that holds a literal type says `Ty::widens` (`widening_dictionaries`, the owner's ruling "Annotate the const"); a dictionary the literal types made buildable is NEW with them; and a marker file, dictionary file and area module that name a literal type, or a dictionary the literal types made buildable or moved, carry the `literal_enum_line`.
//! - 2026-11-24T16:05:04Z @AI(typewright-v1 TW-7 (c) constants, on the owner's rulings "Read by name" and "Upper-case it"): a marker file ends with its constants (`MemberCode::constants`) and carries the `constant_line`.
//! - 2026-11-25T03:53:57Z @AI(typewright-v1 TW-7 (c) optional and rest arguments and index reads, on the owner's rulings "Given or None", "Stop at first unmapped", "Plain Ex, like TsArray" and "Earlier lines on earlier text"): a marker file and an area module carry the `trailing_line` and the `index_line` of their items, and derive their (c)-2, (c)-3, FnN, dictionaries and literal enums lines from their earlier text; a test, appended LAST.
//! - 2026-11-25T16:58:35Z @AI(typewright-v1 TW-7 (c) Promise spelling and `then`, class reads and gated globals): a marker file holds its class reads and globals (`class_and_global_items`) after its member code and constants, and the earlier lines and the constants, optional and rest arguments and index reads lines are derived without them; a marker file and an area module carry the `promise_line`, `class_read_line` and `global_line` of their whole text, and a dictionary file the `promise_line`.
//! - 2026-11-25T17:47:18Z @AI(typewright-v1 TW-7 (c) Promise spelling and `then`, on the owner's ruling "Out of every earlier line"): a marker file's constants, optional-and-rest and index lines, and an area module's optional-and-rest and index lines, are derived from the text before promises (`MemberCode::before_promise`), which the eponym carries too; the earlier lines read `earlier`, which no longer holds a member that names a promise; so the class reads and globals stay out of those lines as the doc says.
//! - 2026-11-25T20:09:15Z @AI(typewright-v1 TW-7 (c) EventIn/listen, on the owner's rulings "Two new traits", "Block::listen + ListenTarget", "capture: bool now", "Checked ledger" and "Skip them"): takes the three tables as one `Tables` (the key ledger is the third, past clippy's seven arguments otherwise); places the event maps after the dependencies, renders their files, `events.rs` and each keyed target's `ListenTarget` impl, with their revision lines; its three tests pass an empty ledger, and no expected value changes.
//! - 2026-11-25T20:09:15Z @AI(typewright-v1 TW-7 (c) TagKey, on the owner's rulings "`TagIn<M>` + first-wins TagKey", "Checked ledger" and "Required-parameter shapes"): places the tag maps of the lookup order with the event maps, and renders their files and `tags.rs`; a test of an area module whose eponym has a keyed member, appended LAST.
//! - 2026-11-26T14:54:44Z @AI(typewright-v1 TW-7 arrays, on the owner's rulings "Make it NonNull", "New `TsReadonlyArray<T>`" and "Exact element only"): the dictionaries only arrays made buildable are NEW with them; the placement before arrays is kept, so a move arrays made counts for the arrays line and not the literal enums line; every line but the arrays line reads a file as the mechanisms before arrays left it, and an area module's earlier lines the dictionaries and literal types it declared before them; each file carries the `array_line`; the existing tests' files name no array and no expected value changed; the arrays test, appended LAST.
//! - 2026-11-27T12:04:41Z @AI(typewright-v1 TW-7 arrays, on the owner's ruling "Apply rule 5"): a literal type the arrays mechanism moved to another area carries the `array_line` through `render_literal_enum_doc`'s `later`, given its own path, since its text names none; the arrays test's source gains `Kind`, a literal type only the dictionary arrays made buildable refers to, which moves from the core to `html` and carries the line.
//! - 2026-11-27T21:17:15Z @AI(typewright-v1 security landing SEC-2, on the owner's ruling "One reductive landing first"): a map's doc takes the `refused_tag_line` as `render_map_doc`'s `later`, so the HTML and SVG tag maps, which lost their `script` impls, say so; no test's source declares `script`, so no expected value changes.
//! - 2026-11-27T23:05:48Z @AI(typewright-v1, the arrays ruling name in rustdoc): docs only: `TsReadonlyArray<T>` is in backticks wherever a doc comment names it, as in the ruling name "New `TsReadonlyArray<T>`", since rustdoc reads a bare `<T>` as an unclosed HTML tag and step 5 of verify.sh denies that warning; no other word changed.
//! - 2026-11-27T23:08:51Z @AI(typewright-v1 security landing SEC-9, on the owner's ruling "Exclude in dom-gen"): a marker file and a dictionary file whose owner lost a member to the HTML-sink name rule carry the `sink_member_line`, last.
//! - 2026-11-28T01:06:53Z @AI(typewright-v1 gate speed SPD-2, on the owner's ruling "dom-gen to lane A"): the four tests pass `crate_root::crate_root()` as the crate root (only `format_rust` reads it, for `.rustfmt.toml`); no expected value changed.
//! - 2026-11-28T20:38:53Z @AI(typewright-v1 iteration landing I4, on the owner's ruling "Replace with a match"): emit every literal variant in declaration order.
//! - 2026-11-28T22:22:05Z @AI(typewright-v1 TW-7 unions, on the owner's ruling "All of §2, arrays first (Recommended)"): record the owners and dictionaries changed by scalar-or-array unions.
//! - 2026-11-29T02:58:35Z @AI(typewright-v1 TW-7 general unions, on the owner's ruling "Structural name (Recommended)"): generate dictionary-arm subtype evidence and date the new union members.
//! - 2026-11-29T17:42:33Z @AI(typewright-v1 typed fixes, on the owner's ruling "Settled payloads only (Recommended)"): Emit the additional identity resolutions from the placed DOM value markers.
//! - 2026-11-29T18:15:02Z @AI(typewright-v1 TW-7 string or URL, on the owner's ruling "Structural name (Recommended)"): generate the URL union edge and date its members.
//! - 2026-11-29T19:27:07Z @AI(typewright-v1 TW-7 collections, on the owner's ruling "One tree, checked"): generate the collection modules and preserve earlier history views.
//! - 2026-11-29T20:10:58Z @AI(typewright-v1 TW-7 string or Algorithm, on the owner's ruling "Structural name (Recommended)"): emit the union edge for Algorithm and its dictionary descendants and date the affected files.
//! - 2026-11-29T20:12:31Z @AI(typewright-v1 TW-7 overloads, on the owner's ruling "Supplied JS arguments (Recommended)"): date the generated owners that offer finite overloads.
//! - 2026-11-29T21:34:53Z @AI(typewright-v1 TW-7 string or URLPatternInit, on the owner's ruling "Structural name (Recommended)"): emit the union edge for URLPatternInit and its dictionary descendants, in the file only, and date the files that name the union; its test, appended LAST.
//! - 2026-11-29T21:39:16Z @AI(typewright-v1 TW-7 overloads slice 2, on the owner's ruling "Checked args to Block::construct (Recommended)"): a generated class's checked constructor arguments close its file's full text, out of every earlier view, and the file (or its area module, for an eponym) carries the `constructor_line`.
//! - 2026-12-03T20:38:38Z @AI(typewright-v1 tour gap G3, on the owner's ruling "Typed content model (Recommended)"): a concrete element marker (`element_models`) ends its file's full text with its `ContentModel` impl, after its constructors and out of every earlier view, and the file carries the `content_model_line`, last; this replaces the text door's earlier `PlainTextElement` impl.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-22T16:46:54Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Make it total (Recommended)"): each file holding a marker's `Ty` impl, an area module's eponym included, ends its history with `spelling_line`, which the tests' marker files expect last; the tests' markers are spelled `Other`, as `Absent` is gone.
//! - 2026-12-23T16:27:40Z @AI(typewright-v1 0.2.0 Phase C C+D, on the owner's ruling "B: Ambient+Reach (Recommended)"): the files gain `src/rust/dom_reach.rs`, appended last and laid out by rustfmt alone, as `dom.rs` does not reach it: each area's markers but its maps by reach (`worker_has` over `Tables::worker`, lib.webworker's model, appended last), and the DOM collections at their bound (`render_reach`); the tests pass an empty worker model and no expected value changes; the module doc says so.
//! - 2026-12-28T14:59:17Z @AI(typewright-v1 0.2.0 overlay constructors, on the owner's rulings "Generate single ctors (Recommended)" and "Parameterized only (Recommended)"): a file's history ends with `single_constructor_line`, after the spelling line; the constructor-file test pins `Plain`'s single-signature line.
//! - 2026-12-28T17:35:44Z @AI(typewright-v1 0.2.0 overlay animate, on the owner's rulings "Generated, with duration (Recommended)" and "Drop no-op keys, 438 (Recommended)"): a listed number dictionary carries `NumberDictionary` and its `ValueOrNumber` evidence, and each marker file `animate`'s narrowings reach carries `keyframe_animation_line` after `single_constructor_line`; no area's eponym is reached, so an area module carries none.
//! - 2026-12-29T05:17:20Z @AI(typewright-v1 0.2.0 gate fix for 330a353, on the owner's ruling "Generated, with duration (Recommended)"): the number dictionary arm asks only `number_dictionary`, whose one name is a dictionary, so the `dictionaries` test it repeated is dropped; the first `} else if dictionaries.contains` is again the `Algorithm` arm, which DG1202 mutates.

/// The area files for the crate at `crate_root`, from the model `dom` (read from the file's `lines`), the hand
/// surface `surface`, the lib-to-Rust name map `rust_names` and the checked `tables` (areas, exclusions and keys).
pub fn area_files(
  crate_root: &std::path::Path,
  dom: &crate::declarations::Declarations,
  lines: &[&str],
  surface: &crate::hand_surface::HandSurface,
  rust_names: &std::collections::BTreeMap<std::string::String, std::string::String>,
  tables: &crate::tables::Tables<'_>,
) -> std::result::Result<crate::generated::Generated, crate::dom_gen_error::DomGenError> {
  let table = tables.areas;
  let exclusions = tables.exclusions;
  let hand: std::collections::BTreeSet<std::string::String> = surface
    .markers
    .iter()
    .map(|marker| marker.lib.clone())
    .collect();
  let markers = crate::marker_names::marker_names(dom, &hand);
  let collections = crate::generic_marker_names::generic_marker_names(dom);
  let all_markers = markers
    .iter()
    .chain(&collections)
    .cloned()
    .collect::<std::vec::Vec<_>>();
  let mut placed = crate::assign_areas::assign_areas(dom, table, &all_markers, &hand)?;
  for name in &collections {
    if placed.remove(name).as_deref() != Some("core") {
      return Err(crate::dom_gen_error::DomGenError::Areas {
        reason: std::format!("`{name}` must be in core"),
      });
    }
  }
  let rust_name = |lib: &str| {
    rust_names
      .get(lib)
      .cloned()
      .ok_or_else(|| crate::dom_gen_error::DomGenError::Areas {
        reason: std::format!("`{lib}` has no Rust name"),
      })
  };
  let mut paths: std::collections::BTreeMap<std::string::String, std::string::String> = surface
    .markers
    .iter()
    .map(|marker| {
      (
        marker.lib.clone(),
        crate::hand_marker_path::hand_marker_path(marker),
      )
    })
    .collect();
  let path_of = |name: &str,
                 area: &str|
   -> std::result::Result<std::string::String, crate::dom_gen_error::DomGenError> {
    let area_module = crate::area_module::area_module(area);
    let module = crate::fold_member_name::fold_member_name(name);
    let rust = rust_name(name)?;
    std::result::Result::Ok(if module == area_module {
      std::format!("crate::rust::dom::{area_module}::{rust}")
    } else {
      std::format!("crate::rust::dom::{area_module}::{module}::{rust}")
    })
  };
  for (name, area) in &placed {
    paths.insert(name.clone(), path_of(name, area)?);
  }
  let place =
    |paths: &std::collections::BTreeMap<std::string::String, std::string::String>,
     placed: &std::collections::BTreeMap<std::string::String, std::string::String>| {
      paths
        .iter()
        .map(|(lib, path)| (lib.clone(), (path.clone(), placed.get(lib).cloned())))
        .collect::<std::collections::BTreeMap<
          std::string::String,
          (
            std::string::String,
            std::option::Option<std::string::String>,
          ),
        >>()
    };
  let core = table.area.first().map(|area| area.name.clone());
  let literals = crate::literal_aliases::literal_aliases(dom);
  let literal_names: std::collections::BTreeSet<std::string::String> =
    literals.keys().cloned().collect();
  let mut known = place(&paths, &placed);
  known.extend(
    literal_names
      .iter()
      .map(|name| (name.clone(), (name.clone(), std::option::Option::None))),
  );
  let dictionaries = crate::buildable_dictionaries::buildable_dictionaries(dom, &known);
  // The dictionaries only arrays made buildable: each file is new with them, as is every member that names one.
  let born =
    crate::array_born_dictionaries::array_born_dictionaries(dom, &known, &dictionaries, false);
  let union_born =
    crate::array_born_dictionaries::array_born_dictionaries(dom, &known, &dictionaries, true);
  // The dictionaries as they were without the literal types: one the literal types made buildable, or moved to
  // another area, changed every file that names it, which then carries the literal enums line.
  let before = crate::buildable_dictionaries::buildable_dictionaries(dom, &place(&paths, &placed));
  let before_areas = crate::dictionary_areas::dictionary_areas(
    dom,
    lines,
    &before,
    &placed,
    &hand,
    core.as_deref().unwrap_or_default(),
  );
  // The literal types are placed in the same call as the dictionaries, so a dictionary that went to the core for
  // want of a referrer has no say in a literal type's area either (the owner's ruling "Apply rule 5").
  let placeable: std::collections::BTreeSet<std::string::String> =
    dictionaries.union(&literal_names).cloned().collect();
  // The dictionaries and literal types as they were placed before arrays: one arrays made buildable, or moved to
  // another area, changed every file that names it, which then carries the arrays line.
  let literal_areas = crate::dictionary_areas::dictionary_areas(
    dom,
    lines,
    &placeable.difference(&born).cloned().collect(),
    &placed,
    &hand,
    core.as_deref().unwrap_or_default(),
  );
  for (name, area) in crate::dictionary_areas::dictionary_areas(
    dom,
    lines,
    &placeable,
    &placed,
    &hand,
    core.as_deref().unwrap_or_default(),
  ) {
    paths.insert(name.clone(), path_of(&name, &area)?);
    placed.insert(name, area);
  }
  let dictionary_paths: std::vec::Vec<std::string::String> = dictionaries
    .iter()
    .filter_map(|name| paths.get(name).cloned())
    .collect();
  let literal_paths: std::vec::Vec<std::string::String> = literal_names
    .iter()
    .filter_map(|name| paths.get(name).cloned())
    .collect();
  let literal_enum_paths: std::vec::Vec<std::string::String> = literal_paths
    .iter()
    .cloned()
    .chain(
      dictionaries
        .iter()
        .filter(|name| before_areas.get(*name) != placed.get(*name))
        .filter(|name| before_areas.get(*name) != literal_areas.get(*name))
        .filter_map(|name| paths.get(name).cloned()),
    )
    .collect();
  let array_paths: std::vec::Vec<std::string::String> = placeable
    .iter()
    .filter(|name| literal_areas.get(*name) != placed.get(*name))
    .filter_map(|name| paths.get(name).cloned())
    .collect();
  let dependencies = crate::area_dependencies::area_dependencies(dom, table, &placed)?;
  let lookup = crate::tag_lookup::tag_lookup(dom, lines)?;
  let maps: std::collections::BTreeSet<std::string::String> = dom
    .interfaces
    .iter()
    .filter(|(name, interface)| {
      interface.class == crate::interface_class::InterfaceClass::EventMap || lookup.contains(*name)
    })
    .map(|(name, _)| name.clone())
    .collect();
  for (name, area) in crate::dictionary_areas::dictionary_areas(
    dom,
    lines,
    &maps,
    &placed,
    &hand,
    core.as_deref().unwrap_or_default(),
  ) {
    paths.insert(name.clone(), path_of(&name, &area)?);
    placed.insert(name, area);
  }
  let map_paths: std::vec::Vec<std::string::String> = maps
    .iter()
    .filter_map(|name| paths.get(name).cloned())
    .collect();
  let union_paths: std::vec::Vec<&str> = union_born
    .iter()
    .filter_map(|name| paths.get(name).map(std::string::String::as_str))
    .collect();
  let union_line = |text: &str, declares: bool| {
    if declares
      || text.contains("crate::rust::value_or_array::ValueOrArray<")
      || union_paths.iter().any(|path| text.contains(path))
    {
      "//! - 2026-11-28T22:22:05Z @AI(typewright-v1 TW-7 unions, on the owner's ruling \"All of §2, arrays first (Recommended)\"): the scalar-or-array members and the dictionaries they make available, generated.\n"
    } else {
      ""
    }
  };
  let primitive_union_line = |text: &str| {
    if text.contains("crate::rust::string_or_boolean::")
      || text.contains("crate::rust::string_or_number::")
    {
      "//! - 2026-11-29T02:58:35Z @AI(typewright-v1 TW-7 general unions, on the owner's ruling \"Structural name (Recommended)\"): its mixed primitive union members, generated.\n"
    } else {
      ""
    }
  };
  let url_union_line = |text: &str| {
    if text.contains("crate::rust::string_or_url::StringOrUrl") {
      "//! - 2026-11-29T18:15:02Z @AI(typewright-v1 TW-7 string or URL, on the owner's ruling \"Structural name (Recommended)\"): its string or URL members, generated.\n"
    } else {
      ""
    }
  };
  let url_pattern_line = |text: &str| {
    if text.contains("crate::rust::string_or_url_pattern_init::StringOrUrlPatternInit") {
      "//! - 2026-11-29T21:34:53Z @AI(typewright-v1 TW-7 string or URLPatternInit, on the owner's ruling \"Structural name (Recommended)\"): its string or URLPatternInit support, generated.\n"
    } else {
      ""
    }
  };
  let places = place(&paths, &placed);
  let algorithm_born: std::collections::BTreeSet<_> = dictionaries
    .iter()
    .filter(|name| {
      crate::dictionary_members::dictionary_members(dom, name)
        .iter()
        .any(|(_, ty, optional)| {
          !optional
            && crate::map_type::map_type(dom, &places, ty).is_some_and(|mapped| {
              mapped.rust == "crate::rust::string_or_algorithm::StringOrAlgorithm"
            })
        })
    })
    .collect();
  let algorithm_line = |changed: bool| {
    if changed {
      "//! - 2026-11-29T20:10:58Z @AI(typewright-v1 TW-7 string or Algorithm, on the owner's ruling \"Structural name (Recommended)\"): its algorithm identifier support, generated.\n"
    } else {
      ""
    }
  };
  // The element markers the typed text door is on: each file ends with its impl, in no earlier view.
  let models = crate::element_models::element_models(dom);
  let code = crate::member_files::member_files(
    dom,
    lines,
    exclusions,
    surface,
    &places,
    &dependencies,
    &dictionaries,
  )?;
  let keys = crate::render_key_code::render_key_code(
    dom,
    surface,
    rust_names,
    tables.keys,
    &places,
    &dependencies,
    &lookup,
  )?;
  let widening = crate::widening_dictionaries::widening_dictionaries(
    &dictionaries,
    &code.items,
    &literal_paths,
    &paths,
  );
  // The dictionaries that widened before arrays: one that widens only since arrays carries the arrays line, not the
  // literal enums line.
  let widened_before = crate::widening_dictionaries::widening_dictionaries(
    &dictionaries.difference(&born).cloned().collect(),
    &code.before_arrays,
    &literal_paths,
    &paths,
  );
  let spelled: std::collections::BTreeMap<&str, &str> = surface
    .dom_interfaces
    .iter()
    .map(|interface| (interface.text.as_str(), interface.variant.as_str()))
    .collect();
  let areas: std::vec::Vec<std::string::String> =
    table.area.iter().map(|area| area.name.clone()).collect();
  let mut files = std::vec![
    (
      std::string::String::from("src/rust/dom.rs"),
      crate::render_dom_module::render_dom_module(&areas, true, &["events", "tags"]),
    ),
    (
      std::string::String::from("src/rust/dom/events.rs"),
      keys.events
    ),
    (std::string::String::from("src/rust/dom/tags.rs"), keys.tags),
  ];
  let mut reaches = std::vec::Vec::new();
  let mut collection_reaches = std::vec::Vec::new();
  let mut settled = std::string::String::from(
    "//! Identity promise resolution for generated DOM types without a class. Generated by dom-gen.\n//!\n//! Revision History\n//! - 2026-11-29T17:42:33Z @AI(typewright-v1 typed fixes, on the owner's ruling \"Settled payloads only (Recommended)\"): NEW.\n",
  );
  settled.push_str(algorithm_line(!algorithm_born.is_empty()));
  for area in &areas {
    let module = crate::area_module::area_module(area);
    let names: std::vec::Vec<&std::string::String> = markers
      .iter()
      .chain(&dictionaries)
      .chain(&literal_names)
      .chain(&maps)
      .collect::<std::collections::BTreeSet<_>>()
      .into_iter()
      .filter(|name| placed.get(*name) == std::option::Option::Some(area))
      .collect();
    // Class markers share InstanceClass resolution. Event and tag maps are keys rather than value types.
    let data: std::vec::Vec<_> = names
      .iter()
      .filter(|name| !dom.constructors.contains_key(**name) && !maps.contains(**name))
      .map(|name| paths[*name].as_str())
      .collect();
    if !data.is_empty() {
      settled.push_str(&std::format!(
        "\n#[cfg(feature = \"dom-{area}\")]\nsettled_data!(\n  {},\n);\n",
        data.join(",\n  ")
      ));
    }
    // Every marker but a map has a `Ty`; its reach is whether lib.webworker.d.ts declares its name too.
    let (everywhere, dom_only): (
      std::vec::Vec<&std::string::String>,
      std::vec::Vec<&std::string::String>,
    ) = names
      .iter()
      .copied()
      .filter(|name| !maps.contains(*name))
      .partition(|name| crate::worker_has::worker_has(dom, tables.worker, name));
    let reached =
      |names: std::vec::Vec<&std::string::String>| -> std::vec::Vec<std::string::String> {
        names.into_iter().map(|name| paths[name].clone()).collect()
      };
    reaches.push((area.clone(), reached(everywhere), reached(dom_only)));
    let mut own_files = std::vec::Vec::new();
    let mut eponym = std::option::Option::None;
    let mut altered = false;
    for name in &names {
      let rust = rust_name(name)?;
      let spelling = match spelled.get(name.as_str()) {
        std::option::Option::Some(variant) => {
          crate::marker_spelling::MarkerSpelling::Hand(std::string::String::from(*variant))
        }
        std::option::Option::None if dom.constructors.contains_key(*name) => {
          crate::marker_spelling::MarkerSpelling::Class(rust.clone())
        }
        std::option::Option::None => crate::marker_spelling::MarkerSpelling::Type(rust.clone()),
      };
      let ancestors = crate::ancestors::ancestors(dom, name);
      let extends: std::vec::Vec<std::string::String> = ancestors
        .iter()
        .filter_map(|ancestor| paths.get(ancestor).cloned())
        .collect();
      let members = code.items.get(*name);
      let earlier_members = code.earlier.get(*name);
      let text = |members: std::option::Option<&std::string::String>| match literals.get(*name) {
        std::option::Option::Some(texts) => {
          let variants = texts
            .iter()
            .map(|text| std::format!("Self::{}", crate::literal_variant::literal_variant(text)))
            .collect::<std::vec::Vec<_>>()
            .join(", ");
          let items = std::format!("\n  const ALL: &'static [Self] = &[{variants}];\n");
          crate::render_literal_enum::render_literal_enum(name, &rust, texts, &items)
        }
        std::option::Option::None => match keys.maps.get(*name) {
          std::option::Option::Some(map) => map.clone(),
          std::option::Option::None => {
            crate::render_marker::render_marker(
              name,
              &rust,
              &spelling,
              &extends,
              widening.contains(*name),
            ) + members.map(std::string::String::as_str).unwrap_or_default()
              + code
                .constants
                .get(*name)
                .map(std::string::String::as_str)
                .unwrap_or_default()
          }
        },
      };
      let items = text(members);
      let earlier = text(earlier_members);
      let prior = text(code.before_promise.get(*name));
      let with_support =
        |items: String, class_and_global: &std::collections::BTreeMap<String, String>| {
          let whole = items
            + class_and_global
              .get(*name)
              .map(std::string::String::as_str)
              .unwrap_or_default()
            + code
              .targets
              .get(*name)
              .map(std::string::String::as_str)
              .unwrap_or_default();
          if dictionaries.contains(*name) && crate::boolean_dictionary::boolean_dictionary(name) {
            whole
              + &std::format!(
                "\nimpl crate::rust::boolean_dictionary::BooleanDictionary for {rust} {{}}\n\n#[diagnostic::do_not_recommend]\nimpl<T: crate::rust::extends::Extends<{rust}>> crate::rust::extends::Extends<crate::rust::value_or_boolean::ValueOrBoolean<{rust}>> for T {{}}\n"
              )
          } else if crate::number_dictionary::number_dictionary(name) {
            whole
              + &std::format!(
                "\nimpl crate::rust::number_dictionary::NumberDictionary for {rust} {{}}\n\n#[diagnostic::do_not_recommend]\nimpl<T: crate::rust::extends::Extends<{rust}>> crate::rust::extends::Extends<crate::rust::value_or_number::ValueOrNumber<{rust}>> for T {{}}\n"
              )
          } else if *name == "URL" {
            whole
              + &std::format!(
                "\n#[diagnostic::do_not_recommend]\nimpl crate::rust::extends::Extends<crate::rust::string_or_url::StringOrUrl> for {rust} {{}}\n"
              )
          } else if dictionaries.contains(*name)
            && (*name == "Algorithm" || ancestors.iter().any(|parent| parent == "Algorithm"))
          {
            whole
              + &std::format!(
                "\n#[diagnostic::do_not_recommend]\nimpl crate::rust::extends::Extends<crate::rust::string_or_algorithm::StringOrAlgorithm> for {rust} {{}}\n"
              )
          } else {
            whole
          }
        };
      // The constructors close the full text only: no earlier view holds them.
      let whole = with_support(items, &code.class_and_global_items)
        + code
          .constructors
          .get(*name)
          .map(std::string::String::as_str)
          .unwrap_or_default();
      // The URL pattern input's dictionary arm: new with that union, so in the file and in no earlier view.
      let whole = if dictionaries.contains(*name)
        && (*name == "URLPatternInit" || ancestors.iter().any(|parent| parent == "URLPatternInit"))
      {
        whole
          + &std::format!(
            "\n#[diagnostic::do_not_recommend]\nimpl crate::rust::extends::Extends<crate::rust::string_or_url_pattern_init::StringOrUrlPatternInit> for {rust} {{}}\n"
          )
      } else {
        whole
      };
      // The typed content model: new with it, so after everything else in the file and in no earlier view.
      let whole = match models.get(*name) {
        std::option::Option::Some(model) => {
          whole + &crate::content_model_impl::content_model_impl(&paths[*name], *model)
        }
        std::option::Option::None => whole,
      };
      let before_collections = with_support(
        text(code.before_collections.get(*name)),
        &code.class_and_global_before_collections,
      );
      let early = text(code.before_arrays.get(*name))
        + code
          .class_and_global_before_arrays
          .get(*name)
          .map(std::string::String::as_str)
          .unwrap_or_default()
        + code
          .targets
          .get(*name)
          .map(std::string::String::as_str)
          .unwrap_or_default();
      let file = crate::fold_member_name::fold_member_name(name);
      if file == module {
        eponym = std::option::Option::Some((whole, earlier, prior, early, before_collections));
        altered |= earlier_members.is_some();
        continue;
      }
      let line = dom
        .interfaces
        .get(*name)
        .and_then(|interface| interface.lines.first().copied())
        .or_else(|| dom.type_aliases.get(*name).map(|alias| alias.line))
        .unwrap_or_default();
      let later = std::string::String::from(crate::assignable_line::assignable_line(&earlier))
        + crate::function_line::function_line(&earlier);
      let widened = widening.contains(*name) && !widened_before.contains(*name);
      // Every revision line but the arrays line reads the file, and whether its marker widens, as the mechanisms
      // before arrays left them, and the file holds it all (the arrays extension of the owner's rulings "Earlier lines on
      // earlier text" and "Out of every earlier line").
      let (whole, all, widening) = (early, whole, &widened_before);
      let revision = if union_born.contains(*name) {
        ""
      } else {
        union_line(&before_collections, false)
      };
      own_files.push((
        std::format!("src/rust/dom/{module}/{file}.rs"),
        if literals.contains_key(*name) {
          crate::render_literal_enum_doc::render_literal_enum_doc(
            name,
            &rust,
            line,
            crate::array_line::array_line(
              paths.get(*name).map(std::string::String::as_str).unwrap_or_default(),
              &array_paths,
              false,
            ),
          )
        } else if keys.maps.contains_key(*name) {
          crate::render_map_doc::render_map_doc(
            name,
            &rust,
            line,
            lookup.contains(*name),
            crate::refused_tag_line::refused_tag_line(dom, name, lookup.contains(*name)),
          )
        } else if algorithm_born.contains(*name) {
          crate::render_dictionary_doc::render_dictionary_doc(name, &rust, line, "", "//! - 2026-11-29T20:10:58Z @AI(typewright-v1 TW-7 string or Algorithm, on the owner's ruling \"Structural name (Recommended)\"): NEW, generated. Its required algorithm identifier maps.\n")
        } else if union_born.contains(*name) {
          crate::render_dictionary_doc::render_dictionary_doc(
            name,
            &rust,
            line,
            "",
            "//! - 2026-11-28T22:22:05Z @AI(typewright-v1 TW-7 unions, on the owner's ruling \"All of §2, arrays first (Recommended)\"): NEW, generated: its required scalar-or-array member maps.\n",
          )
        } else if born.contains(*name) {
          crate::render_dictionary_doc::render_dictionary_doc(
            name,
            &rust,
            line,
            crate::sink_member_line::sink_member_line(code.sunk.contains(*name)),
            "//! - 2026-11-26T14:23:42Z @AI(typewright-v1 TW-7 (c) arrays, on the owner's rulings \"Make it NonNull\", \"New `TsReadonlyArray<T>`\" and \"Exact element only\"): NEW, generated: a dictionary a script can build now that its members' arrays map, with its reads and its builder.\n",
          )
        } else if dictionaries.contains(*name) && !before.contains(*name) {
          crate::render_dictionary_doc::render_dictionary_doc(
            name,
            &rust,
            line,
            &(std::string::String::from(crate::promise_line::promise_line(&whole))
              + crate::array_line::array_line(&before_collections, &array_paths, widened)
              + crate::sink_member_line::sink_member_line(code.sunk.contains(*name))),
            "//! - 2026-11-23T14:07:39Z @AI(typewright-v1 TW-7 (c) literal enums, on the owner's rulings \"Enum is the marker\" and \"N prefix, Empty\"): NEW, generated: a dictionary a script can build now that its members' literal types map, with its reads and its builder.\n",
          )
        } else if dictionaries.contains(*name) {
          crate::render_dictionary_doc::render_dictionary_doc(
            name,
            &rust,
            line,
            &(std::string::String::from(
              "//! - 2026-11-23T06:54:45Z @AI(typewright-v1 TW-7 (c) dictionaries, piece 2, on the owner's ruling \"Plan's builder\"): its builder, `new` and a setter per optional member, generated.\n",
            ) + crate::literal_enum_line::literal_enum_line(
              &whole,
              &literal_enum_paths,
              widening.contains(*name),
            ) + crate::promise_line::promise_line(&whole)
              + crate::array_line::array_line(&before_collections, &array_paths, widened)
              + crate::sink_member_line::sink_member_line(code.sunk.contains(*name))),
            "//! - 2026-11-23T00:44:05Z @AI(typewright-v1 TW-7 (c) dictionaries, on the owner's rulings \"Plan's builder\", \"Read trait\", \"Extends edges\" and \"Skip unmapped\"): NEW, generated.\n",
          )
        } else {
          crate::render_marker_doc::render_marker_doc(
            name,
            &rust,
            line,
            earlier_members.is_some(),
            &(later
              + crate::dictionary_line::dictionary_line(&earlier, &dictionary_paths)
              + crate::literal_enum_line::literal_enum_line(&earlier, &literal_enum_paths, false)
              + crate::constant_line::constant_line(&prior)
              + crate::trailing_line::trailing_line(&prior)
              + crate::index_line::index_line(&prior)
              + crate::promise_line::promise_line(&whole)
              + crate::class_read_line::class_read_line(&whole)
              + crate::global_line::global_line(&whole)
              + crate::listen_line::listen_line(&whole)
              + crate::tag_line::tag_line(&whole)
              + crate::array_line::array_line(&before_collections, &array_paths, false)
              + crate::sink_member_line::sink_member_line(code.sunk.contains(*name))),
          )
        }.trim_end().to_owned() + "\n" + revision + crate::named_union_line::named_union_line(&before_collections) + primitive_union_line(&before_collections) + url_union_line(&before_collections) + crate::collection_line::collection_line(&all,false) + algorithm_line(!algorithm_born.contains(*name) && all.contains("crate::rust::string_or_algorithm::StringOrAlgorithm")) + crate::overload_line::overload_line(&all, false) + url_pattern_line(&all) + crate::constructor_line::constructor_line(&all) + crate::content_model_line::content_model_line(&all) + crate::node_writer_line::node_writer_line(code.unwritten.contains(*name)) + crate::spelling_line::spelling_line(&all) + crate::single_constructor_line::single_constructor_line(&all) + crate::keyframe_animation_line::keyframe_animation_line(&all) + "\n" + &all,
      ));
    }
    let mut own_modules: std::vec::Vec<std::string::String> = names
      .iter()
      .map(|name| crate::fold_member_name::fold_member_name(name))
      .filter(|file| *file != module)
      .collect();
    let mut collection_modules = std::string::String::new();
    if core.as_ref() == std::option::Option::Some(area) {
      for name in &collections {
        let file = crate::fold_member_name::fold_member_name(name);
        own_files.push((
          std::format!("src/rust/dom/{module}/{file}.rs"),
          crate::render_generic_marker::render_generic_marker(
            dom, &places, name, lines, exclusions,
          )?,
        ));
        let collection = dom
          .interfaces
          .get(name)
          .and_then(crate::collection::Collection::from_interface)
          .ok_or_else(|| crate::dom_gen_error::DomGenError::Members {
            reason: std::format!("unsupported collection declaration `{name}`"),
          })?;
        let bound = places
          .get(collection.bound)
          .map(|(path, _)| path.clone())
          .ok_or_else(|| crate::dom_gen_error::DomGenError::Members {
            reason: std::format!("unsupported collection declaration `{name}`"),
          })?;
        collection_reaches.push((
          path_of(name, area)?,
          std::string::String::from(collection.parameter),
          bound,
        ));
        collection_modules.push_str(&std::format!(
          "\n/// The checked `{name}` collection.\npub mod {file};\n"
        ));
      }
      for (hand, text) in &code.hand_files {
        if own_modules.contains(hand) {
          return std::result::Result::Err(crate::dom_gen_error::DomGenError::Members {
            reason: std::format!(
              "the hand members' module `{hand}` is also a marker's module in `{area}`"
            ),
          });
        }
        own_modules.push(hand.clone());
        own_files.push((
          std::format!("src/rust/dom/{module}/{hand}.rs"),
          text.clone(),
        ));
        altered = true;
      }
    }
    // The later lines read the eponym as the mechanisms before arrays left it, and the arrays line all of it.
    let (eponym_whole, eponym_earlier, eponym_prior, eponym_items, eponym_before_collections) =
      eponym
        .as_ref()
        .map(|(whole, earlier, prior, early, before_collections)| {
          (
            whole.as_str(),
            earlier.as_str(),
            prior.as_str(),
            early.as_str(),
            before_collections.as_str(),
          )
        })
        .unwrap_or_default();
    let map_listing: std::string::String = names
      .iter()
      .filter(|name| maps.contains(**name))
      .filter_map(|name| paths.get(*name))
      .map(|path| path.clone() + "\n")
      .collect();
    // The dictionaries and literal types the area declared before arrays, which the earlier lines read: arrays
    // reshaped its modules when they are not the ones it declares now.
    let early_names: std::vec::Vec<&std::string::String> = literal_areas
      .iter()
      .filter(|(_, at)| *at == area)
      .map(|(name, _)| name)
      .collect();
    let reshaped = names
      .iter()
      .copied()
      .filter(|name| placeable.contains(*name))
      .ne(early_names.iter().copied());
    let listing: std::string::String = early_names
      .iter()
      .filter(|name| dictionaries.contains(**name) || literals.contains_key(**name))
      .filter_map(|name| paths.get(*name))
      .map(|path| path.clone() + "\n")
      .collect::<std::string::String>()
      + eponym_earlier;
    files.push((
      std::format!("src/rust/dom/{module}.rs"),
      crate::render_area_module::render_area_module(
        area,
        &own_modules,
        eponym.as_ref().map(|(items, _, _, _, _)| items.as_str()),
        altered,
        &(std::string::String::from(crate::assignable_line::assignable_line(eponym_earlier))
          + crate::function_line::function_line(eponym_earlier)
          + crate::dictionary_line::dictionary_line(&listing, &dictionary_paths)
          + crate::literal_enum_line::literal_enum_line(&listing, &literal_enum_paths, false)
          + crate::trailing_line::trailing_line(eponym_prior)
          + crate::index_line::index_line(eponym_prior)
          + crate::promise_line::promise_line(eponym_items)
          + crate::class_read_line::class_read_line(eponym_items)
          + crate::global_line::global_line(eponym_items)
          + crate::key_map_line::key_map_line(&map_listing, &map_paths)
          + crate::listen_line::listen_line(eponym_items)
          + crate::tag_line::tag_line(eponym_items)
          + crate::array_line::array_line(eponym_before_collections, &array_paths, reshaped)
          + union_line(
            eponym_before_collections,
            names.iter().any(|name| union_born.contains(*name)),
          )
          + crate::named_union_line::named_union_line(eponym_before_collections)
          + primitive_union_line(eponym_before_collections)
          + url_union_line(eponym_before_collections)
          + crate::collection_line::collection_line(
            eponym_whole,
            core.as_ref() == Some(area) && !collections.is_empty(),
          )
          + algorithm_line(
            names.iter().any(|name| algorithm_born.contains(*name))
              || eponym_whole.contains("crate::rust::string_or_algorithm::StringOrAlgorithm"),
          )
          + crate::overload_line::overload_line(eponym_whole, false)
          + url_pattern_line(eponym_whole)
          + crate::constructor_line::constructor_line(eponym_whole)
          + crate::spelling_line::spelling_line(eponym_whole)
          + crate::single_constructor_line::single_constructor_line(eponym_whole)),
      ) + &collection_modules,
    ));
    files.extend(own_files);
  }
  files.push((
    std::string::String::from("src/rust/dom/prelude.rs"),
    code.prelude,
  ));
  files.push((
    std::string::String::from("src/rust/dom_settled.rs"),
    settled,
  ));
  let feature = |area: &str| std::format!("dom-{area}");
  let mut features: std::collections::BTreeMap<
    std::string::String,
    std::collections::BTreeSet<std::string::String>,
  > = dependencies
    .iter()
    .map(|(area, needs)| {
      (
        feature(area),
        needs.iter().map(|need| feature(need)).collect(),
      )
    })
    .collect();
  features.insert(
    std::string::String::from("dom-all"),
    areas.iter().map(|area| feature(area)).collect(),
  );
  let mut files = crate::format_rust::format_rust(crate_root, "src/rust/dom.rs", files)?;
  // `src/rust/mod.rs`, hand source, declares `dom_reach`, so `dom.rs` does not reach it: rustfmt lays it out alone.
  files.extend(crate::format_rust::format_rust(
    crate_root,
    "src/rust/dom_reach.rs",
    std::vec![(
      std::string::String::from("src/rust/dom_reach.rs"),
      crate::render_reach::render_reach(
        &reaches,
        core.as_deref().unwrap_or_default(),
        &collection_reaches,
      ),
    )],
  )?);
  std::result::Result::Ok(crate::generated::Generated { files, features })
}

#[cfg(test)]
mod tests {
  #[test]
  fn a_hand_members_module_that_is_also_a_markers_module_is_refused() {
    // Test: the hand marker `Element` gets a members file `element.rs` in the core area, and the generated marker
    // `ELEMENT` folds to the module `element` there too, so the area files are `Members`, naming the module.
    // Justification: two files at one path would leave one of them unwritten, and the vendored file has no such
    // pair today, so only this test holds the refusal.
    let source =
      "declare var d: D;\ninterface Element { id: string; }\ninterface ELEMENT { x: string; }\n";
    let dom = match crate::parse_declarations::parse_declarations(source) {
      std::result::Result::Ok(dom) => dom,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    let exclusions = match crate::read_exclusions::read_exclusions("deprecated = \"old\"\n", &dom) {
      std::result::Result::Ok(table) => table,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    let table = match crate::read_area_table::read_area_table(
      "[[area]]\nname = \"core\"\nnames = [\"ELEMENT\"]\n",
    ) {
      std::result::Result::Ok(table) => table,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    let surface = crate::hand_surface::HandSurface {
      markers: std::vec![crate::hand_marker::HandMarker {
        name: std::string::String::from("Element"),
        lib: std::string::String::from("Element"),
        spelling: crate::hand_spelling::HandSpelling::Other,
        extends: std::vec::Vec::new(),
        file: std::string::String::from("src/rust/element.rs"),
      }],
      ..crate::hand_surface::HandSurface::default()
    };
    let rust_names = [("Element", "Element"), ("ELEMENT", "ElementAgain")]
      .into_iter()
      .map(|(lib, rust)| {
        (
          std::string::String::from(lib),
          std::string::String::from(rust),
        )
      })
      .collect();
    let lines: std::vec::Vec<&str> = source.lines().collect();
    std::assert_eq!(
      super::area_files(
        std::path::Path::new("/nonexistent"),
        &dom,
        &lines,
        &surface,
        &rust_names,
        &crate::tables::Tables {
          areas: &table,
          exclusions: &exclusions,
          keys: &crate::key_ledger::KeyLedger::default(),
          worker: &crate::declarations::Declarations::default(),
        },
      ),
      std::result::Result::Err(crate::dom_gen_error::DomGenError::Members {
        reason: std::string::String::from(
          "the hand members' module `element` is also a marker's module in `core`"
        ),
      })
    );
  }

  #[test]
  fn a_files_earlier_lines_come_from_its_earlier_items() {
    // Test: `Probe` (core, line 3) keeps its earlier read `id` (readonly, so no write takes an `Assignable`), and gains
    // calls that take the dictionary `Opts`, a required `string` (`Assignable`), a callback (`Fn1`) and the literal
    // type `Mode`, and an index read. Its history is the (c)-2 members line, then the optional and rest arguments line
    // and the index reads line: no (c)-3, FnN, dictionaries or literal enums line, though its file names all four.
    // `Fresh` (core, line 4), whose one member takes an optional argument, gets no (c)-2 members line. The area module
    // of `html` holds its eponym `Html`, whose one member takes a `string`, a callback and `Opts` (placed in the core,
    // since `Probe` names it too): its history is the optional and rest arguments line alone, with no (c)-2, (c)-3, FnN
    // or dictionaries line.
    // Justification: those mechanisms never changed these files, so a line derived from text this mechanism added would
    // claim an edit they never made (the owner's ruling "Earlier lines on earlier text"); and a file this mechanism did
    // change must say so.
    let source = "interface Opts { quick?: boolean; }\ntype Mode = \"a\" | \"b\";\ninterface Probe { readonly id: string; focus(options?: Opts): void; toggle(token: string, force?: boolean): boolean; each(callback: (value: string) => void, thisArg?: any): void; pick(mode?: Mode): void; [index: number]: string; }\ninterface Fresh { scroll(x?: number): void; }\ninterface Html { blur(token: string, callback: (value: string) => void, options?: Opts): void; }\n";
    let dom = match crate::parse_declarations::parse_declarations(source) {
      std::result::Result::Ok(dom) => dom,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    let exclusions = match crate::read_exclusions::read_exclusions("deprecated = \"old\"\n", &dom) {
      std::result::Result::Ok(table) => table,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    let table = match crate::read_area_table::read_area_table(
      "[[area]]\nname = \"core\"\nnames = [\"Fresh\", \"Probe\"]\n\n[[area]]\nname = \"html\"\nnames = [\"Html\"]\n",
    ) {
      std::result::Result::Ok(table) => table,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    let rust_names = ["Opts", "Mode", "Probe", "Fresh", "Html"]
      .into_iter()
      .map(|lib| {
        (
          std::string::String::from(lib),
          std::string::String::from(lib),
        )
      })
      .collect();
    let lines: std::vec::Vec<&str> = source.lines().collect();
    let generated = match super::area_files(
      &crate::crate_root::crate_root(),
      &dom,
      &lines,
      &crate::hand_surface::HandSurface::default(),
      &rust_names,
      &crate::tables::Tables {
        areas: &table,
        exclusions: &exclusions,
        keys: &crate::key_ledger::KeyLedger::default(),
        worker: &crate::declarations::Declarations::default(),
      },
    ) {
      std::result::Result::Ok(generated) => generated,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    let file = |path: &str| {
      generated
        .files
        .iter()
        .find(|(written, _)| written == path)
        .map(|(_, text)| text.clone())
        .unwrap_or_default()
    };
    let trailing = crate::trailing_line::trailing_line("self.call_trailing(");
    let probe = file("src/rust/dom/core/probe.rs");
    std::assert!(
      probe.starts_with(&crate::render_marker_doc::render_marker_doc(
        "Probe",
        "Probe",
        3,
        true,
        &(std::string::String::from(trailing)
          + crate::index_line::index_line("self.read_index(")
          + crate::spelling_line::spelling_line("impl crate::rust::ty::Ty for ")),
      )),
      "{probe}"
    );
    std::assert!(
      [
        "crate::rust::dom::core::opts::Opts",
        "crate::rust::assignable::Assignable<",
        "crate::rust::fn1::Fn1<",
        "crate::rust::dom::core::mode::Mode",
      ]
      .iter()
      .all(|named| probe.contains(named)),
      "{probe}"
    );
    let fresh = file("src/rust/dom/core/fresh.rs");
    std::assert!(
      fresh.starts_with(&crate::render_marker_doc::render_marker_doc(
        "Fresh",
        "Fresh",
        4,
        false,
        &(std::string::String::from(trailing)
          + crate::spelling_line::spelling_line("impl crate::rust::ty::Ty for ")),
      )),
      "{fresh}"
    );
    let html = file("src/rust/dom/html.rs");
    std::assert!(
      html.starts_with(&crate::render_area_module::render_area_module(
        "html",
        &[],
        std::option::Option::None,
        false,
        &(std::string::String::from(trailing)
          + crate::spelling_line::spelling_line("impl crate::rust::ty::Ty for ")),
      )),
      "{html}"
    );
    std::assert!(
      [
        "crate::rust::assignable::Assignable<",
        "crate::rust::fn1::Fn1<",
        "crate::rust::dom::core::opts::Opts",
      ]
      .iter()
      .all(|named| html.contains(named)),
      "{html}"
    );
  }

  #[test]
  fn a_member_that_names_a_promise_claims_no_earlier_or_optional_line() {
    // Test: `Probe` (core, line 2) keeps its earlier read `id` and gains `ready()` and `load(x?)`, both returning a
    // promise: its history is the (c)-2 members line and the promise line, with no optional and rest arguments line.
    // `Waiting` (core, line 3), whose call takes a `string` (`Assignable`) and an optional argument and returns a
    // promise, and whose index read gives one, has the promise line alone: no (c)-2, (c)-3, optional and rest
    // arguments or index reads line. The area module of `html`, whose eponym `Html` has only such a call and such an
    // index read, has the promise line alone too.
    // Justification: no mechanism before Promise spelling generated those members, so a line derived from them would
    // claim an edit that mechanism never made (the owner's ruling "Out of every earlier line"); and a file Promise
    // spelling did change must say so.
    let source = "declare var d: D;\ninterface Probe { readonly id: string; ready(): Promise<void>; load(x?: number): Promise<void>; }\ninterface Waiting { load(token: string, x?: number): Promise<void>; [index: number]: Promise<void>; }\ninterface Html { done(token: string, x?: number): Promise<void>; [index: number]: Promise<void>; }\n";
    let dom = match crate::parse_declarations::parse_declarations(source) {
      std::result::Result::Ok(dom) => dom,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    let exclusions = match crate::read_exclusions::read_exclusions("deprecated = \"old\"\n", &dom) {
      std::result::Result::Ok(table) => table,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    let table = match crate::read_area_table::read_area_table(
      "[[area]]\nname = \"core\"\nnames = [\"Probe\", \"Waiting\"]\n\n[[area]]\nname = \"html\"\nnames = [\"Html\"]\n",
    ) {
      std::result::Result::Ok(table) => table,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    let rust_names = ["Probe", "Waiting", "Html"]
      .into_iter()
      .map(|lib| {
        (
          std::string::String::from(lib),
          std::string::String::from(lib),
        )
      })
      .collect();
    let lines: std::vec::Vec<&str> = source.lines().collect();
    let generated = match super::area_files(
      &crate::crate_root::crate_root(),
      &dom,
      &lines,
      &crate::hand_surface::HandSurface::default(),
      &rust_names,
      &crate::tables::Tables {
        areas: &table,
        exclusions: &exclusions,
        keys: &crate::key_ledger::KeyLedger::default(),
        worker: &crate::declarations::Declarations::default(),
      },
    ) {
      std::result::Result::Ok(generated) => generated,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    let file = |path: &str| {
      generated
        .files
        .iter()
        .find(|(written, _)| written == path)
        .map(|(_, text)| text.clone())
        .unwrap_or_default()
    };
    let promise = crate::promise_line::promise_line("crate::rust::promise::Promise<");
    let probe = file("src/rust/dom/core/probe.rs");
    std::assert!(
      probe.starts_with(&crate::render_marker_doc::render_marker_doc(
        "Probe",
        "Probe",
        2,
        true,
        &(std::string::String::from(promise)
          + crate::spelling_line::spelling_line("impl crate::rust::ty::Ty for ")),
      )) && probe.contains("fn ready(")
        && probe.contains("fn load<"),
      "{probe}"
    );
    let waiting = file("src/rust/dom/core/waiting.rs");
    std::assert!(
      waiting.starts_with(&crate::render_marker_doc::render_marker_doc(
        "Waiting",
        "Waiting",
        3,
        false,
        &(std::string::String::from(promise)
          + crate::spelling_line::spelling_line("impl crate::rust::ty::Ty for ")),
      )) && waiting.contains("crate::rust::assignable::Assignable<"),
      "{waiting}"
    );
    let html = file("src/rust/dom/html.rs");
    std::assert!(
      html.starts_with(&crate::render_area_module::render_area_module(
        "html",
        &[],
        std::option::Option::None,
        false,
        &(std::string::String::from(promise)
          + crate::spelling_line::spelling_line("impl crate::rust::ty::Ty for ")),
      )) && html.contains("fn done<"),
      "{html}"
    );
  }

  #[test]
  fn an_area_modules_eponym_with_a_keyed_member_carries_the_tag_line() {
    // Test: `Html`, the eponym of `html`, declares `find` once per tag map (`ATagNameMap`, then `BTagNameMap`), so
    // it is the lookup, and the area module offers `find` bounded by `TagKey` and carries the TagKey line; `A`, in
    // the core, has no keyed member and no such line.
    // Justification: an eponym's members are its area module's text, so a keyed one there must stamp the line a
    // marker file would (TW-7 (c) TagKey); lib.dom.d.ts has no such eponym today, so only this test reaches it.
    let source = "declare var d: D;\ninterface ATagNameMap { \"a\": A; }\ninterface BTagNameMap { \"b\": B; }\ninterface A { readonly id: string; }\ninterface B { readonly id: string; }\ninterface Html {\n    find<K extends keyof ATagNameMap>(selectors: K): ATagNameMap[K] | null;\n    find<K extends keyof BTagNameMap>(selectors: K): BTagNameMap[K] | null;\n}\n";
    let dom = match crate::parse_declarations::parse_declarations(source) {
      std::result::Result::Ok(dom) => dom,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    let exclusions = match crate::read_exclusions::read_exclusions("deprecated = \"old\"\n", &dom) {
      std::result::Result::Ok(table) => table,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    let table = match crate::read_area_table::read_area_table(
      "[[area]]\nname = \"core\"\nnames = [\"A\", \"B\"]\n\n[[area]]\nname = \"html\"\nnames = [\"Html\"]\n",
    ) {
      std::result::Result::Ok(table) => table,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    let rust_names = ["ATagNameMap", "BTagNameMap", "A", "B", "Html"]
      .into_iter()
      .map(|lib| {
        (
          std::string::String::from(lib),
          std::string::String::from(lib),
        )
      })
      .collect();
    let keys = crate::key_ledger::KeyLedger {
      tag: [("a", "A"), ("b", "B")]
        .into_iter()
        .map(|(dom, rust)| {
          (
            std::string::String::from(dom),
            std::string::String::from(rust),
          )
        })
        .collect(),
      ..crate::key_ledger::KeyLedger::default()
    };
    let lines: std::vec::Vec<&str> = source.lines().collect();
    let generated = match super::area_files(
      &crate::crate_root::crate_root(),
      &dom,
      &lines,
      &crate::hand_surface::HandSurface::default(),
      &rust_names,
      &crate::tables::Tables {
        areas: &table,
        exclusions: &exclusions,
        keys: &keys,
        worker: &crate::declarations::Declarations::default(),
      },
    ) {
      std::result::Result::Ok(generated) => generated,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    let file = |path: &str| {
      generated
        .files
        .iter()
        .find(|(written, _)| written == path)
        .map(|(_, text)| text.clone())
        .unwrap_or_default()
    };
    let tag = crate::tag_line::tag_line("as crate::rust::tag_name::TagName>::NAME");
    let html = file("src/rust/dom/html.rs");
    std::assert!(
      html.contains(tag) && html.contains("fn find<K: crate::rust::tag_key::TagKey>"),
      "{html}"
    );
    let a = file("src/rust/dom/core/a.rs");
    std::assert!(!a.is_empty() && !a.contains(tag), "{a}");
  }

  #[test]
  fn what_arrays_changed_claims_the_arrays_line_and_no_earlier_one() {
    // Test: `Cache` (core, line 8), whose one member gives a promise of a readonly array, has the arrays line alone: no
    // (c)-2 members or promise line. `Probe` (core, line 9), whose first static is a readonly array, has the (c)-2
    // members line and the arrays line, and no class reads line. `Device` (html, line 15), whose `make` takes `Born`,
    // which only arrays made buildable, has the (c)-2 members line and the arrays line, and no (c)-3 or dictionaries
    // line. The area module of `html`, whose eponym `Html` takes `Born` and gives a promise of an array, and which now
    // declares `born` and `entry`, has the (c)-2 members line and the arrays line, and no promise, dictionaries or
    // literal enums line. `Born` (html), which needs an array and a literal type, has the arrays NEW line alone.
    // `Entry`, which only `Born` refers to, moved from the core to `html` and has its two dictionary lines and the
    // arrays line, and no literal enums line; the core's area module, which no longer declares it, keeps its
    // dictionaries and literal enums lines and adds the arrays line. `Inner` and `Opts`, which gain array setters, and
    // `Outer`, which widens only through `Inner`'s array of the literal type `Mode`, have their two dictionary lines
    // and the arrays line, and no literal enums line; `Picked`, which the literal types made buildable, has its literal
    // enums NEW line and the arrays line. `Kind`, a literal type only `Born` refers to, moved from the core to `html`
    // and has its literal enums NEW line and the arrays line, though its text names no path.
    // Justification: every file the arrays mechanism changed must say so, by an array it names, a dictionary arrays
    // made buildable or moved, a widening only arrays turned on, or a module list arrays reshaped; and no line of an
    // earlier mechanism may be derived from what arrays generated or moved (the arrays extension of the owner's rulings
    // "Earlier lines on earlier text" and "Out of every earlier line").
    let source = "interface Entry { id: string; }\ninterface Born { list: string[]; entry: Entry; mode: Mode; kind: Kind; }\ninterface Inner { modes?: Mode[]; }\ninterface Outer { inner?: Inner; }\ninterface Opts { quick?: boolean; names?: string[]; }\ninterface Picked { mode: Mode; names?: string[]; }\ntype Mode = \"a\" | \"b\";\ninterface Cache { keys(): Promise<ReadonlyArray<string>>; }\ninterface Probe { readonly id: string; }\ndeclare var Probe: {\n    prototype: Probe;\n    new(): Probe;\n    readonly kinds: ReadonlyArray<string>;\n};\ninterface Device { readonly id: string; make(born: Born): void; }\ninterface Html { readonly id: string; build(born: Born): void; keys(): Promise<string[]>; }\ntype Kind = \"x\" | \"y\";\n";
    let dom = match crate::parse_declarations::parse_declarations(source) {
      std::result::Result::Ok(dom) => dom,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    let exclusions = match crate::read_exclusions::read_exclusions("deprecated = \"old\"\n", &dom) {
      std::result::Result::Ok(table) => table,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    let table = match crate::read_area_table::read_area_table(
      "[[area]]\nname = \"core\"\nnames = [\"Cache\", \"Probe\"]\n\n[[area]]\nname = \"html\"\nnames = [\"Device\", \"Html\"]\n",
    ) {
      std::result::Result::Ok(table) => table,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    let rust_names = [
      "Entry", "Born", "Inner", "Outer", "Opts", "Picked", "Mode", "Cache", "Probe", "Device",
      "Html", "Kind",
    ]
    .into_iter()
    .map(|lib| {
      (
        std::string::String::from(lib),
        std::string::String::from(lib),
      )
    })
    .collect();
    let lines: std::vec::Vec<&str> = source.lines().collect();
    let generated = match super::area_files(
      &crate::crate_root::crate_root(),
      &dom,
      &lines,
      &crate::hand_surface::HandSurface::default(),
      &rust_names,
      &crate::tables::Tables {
        areas: &table,
        exclusions: &exclusions,
        keys: &crate::key_ledger::KeyLedger::default(),
        worker: &crate::declarations::Declarations::default(),
      },
    ) {
      std::result::Result::Ok(generated) => generated,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    let file = |path: &str| {
      generated
        .files
        .iter()
        .find(|(written, _)| written == path)
        .map(|(_, text)| text.clone())
        .unwrap_or_default()
    };
    let history = |text: &str| -> std::vec::Vec<std::string::String> {
      text
        .lines()
        .filter(|line| line.starts_with("//! - "))
        .map(|line| std::string::String::from(line) + "\n")
        .collect()
    };
    let array = crate::array_line::array_line("crate::rust::ts_array::TsArray<", &[], false);
    let spelled = crate::spelling_line::spelling_line("impl crate::rust::ty::Ty for ");
    for (path, lib, line, members, named) in [
      ("src/rust/dom/core/cache.rs", "Cache", 8, false, "fn keys("),
      (
        "src/rust/dom/core/probe.rs",
        "Probe",
        9,
        true,
        "pub fn kinds(",
      ),
      (
        "src/rust/dom/html/device.rs",
        "Device",
        15,
        true,
        "fn make<",
      ),
    ] {
      let text = file(path);
      std::assert!(
        text.starts_with(&crate::render_marker_doc::render_marker_doc(
          lib,
          lib,
          line,
          members,
          &(std::string::String::from(array) + crate::spelling_line::spelling_line(&text)),
        )) && text.contains(named),
        "{text}"
      );
    }
    let html = file("src/rust/dom/html.rs");
    std::assert!(
      html.starts_with(&crate::render_area_module::render_area_module(
        "html",
        &[],
        std::option::Option::None,
        true,
        &(std::string::String::from(array)
          + crate::spelling_line::spelling_line("impl crate::rust::ty::Ty for ")),
      )) && html.contains("pub mod born;")
        && html.contains("pub mod entry;")
        && html.contains("fn build<")
        && html.contains("fn keys("),
      "{html}"
    );
    let core = file("src/rust/dom/core.rs");
    let named = [std::string::String::from("named")];
    std::assert!(
      core.starts_with(&crate::render_area_module::render_area_module(
        "core",
        &[],
        std::option::Option::None,
        false,
        &(std::string::String::from(crate::dictionary_line::dictionary_line("named", &named))
          + crate::literal_enum_line::literal_enum_line("named", &named, false)
          + array),
      )) && !core.contains("pub mod entry;"),
      "{core}"
    );
    let born = history(&file("src/rust/dom/html/born.rs"));
    std::assert!(
      born.len() == 2
        && born[0].contains("TW-7 (c) arrays,")
        && born[0].contains("): NEW, generated")
        && born[1] == spelled,
      "{born:?}"
    );
    std::assert!(file("src/rust/dom/core/entry.rs").is_empty());
    for path in [
      "src/rust/dom/html/entry.rs",
      "src/rust/dom/core/inner.rs",
      "src/rust/dom/core/opts.rs",
      "src/rust/dom/core/outer.rs",
    ] {
      let lines = history(&file(path));
      std::assert!(
        lines.len() == 4
          && lines[0].contains("TW-7 (c) dictionaries, on")
          && lines[1].contains("its builder")
          && lines[2] == array
          && lines[3] == spelled,
        "{path}: {lines:?}"
      );
    }
    let picked = history(&file("src/rust/dom/core/picked.rs"));
    std::assert!(
      picked.len() == 3
        && picked[0].contains("TW-7 (c) literal enums,")
        && picked[1] == array
        && picked[2] == spelled,
      "{picked:?}"
    );
    std::assert!(file("src/rust/dom/core/kind.rs").is_empty());
    let kind = history(&file("src/rust/dom/html/kind.rs"));
    std::assert!(
      kind.len() == 3
        && kind[0].contains("TW-7 (c) literal enums,")
        && kind[0].contains("): NEW, generated")
        && kind[1] == array
        && kind[2] == spelled,
      "{kind:?}"
    );
  }

  #[test]
  fn a_literal_table_lists_each_generated_variant_in_source_order()
  -> std::result::Result<(), crate::dom_gen_error::DomGenError> {
    // Test: generate three literals whose order differs from alphabetical order, including a digit and empty text.
    // Justification: a missing or repeated variant silently removes a reachable arm from every typed match.
    let source = "type Mode = \"2d\" | \"\" | \"aa\";\ninterface Probe { readonly mode: Mode; }\n";
    let dom = crate::parse_declarations::parse_declarations(source)?;
    let areas =
      crate::read_area_table::read_area_table("[[area]]\nname = \"core\"\nnames = [\"Probe\"]\n")?;
    let exclusions = crate::read_exclusions::read_exclusions("deprecated = \"old\"\n", &dom)?;
    let generated = super::area_files(
      &crate::crate_root::crate_root(),
      &dom,
      &source.lines().collect::<std::vec::Vec<_>>(),
      &crate::hand_surface::HandSurface::default(),
      &["Mode", "Probe"]
        .map(|name| (name.into(), name.into()))
        .into_iter()
        .collect(),
      &crate::tables::Tables {
        areas: &areas,
        exclusions: &exclusions,
        keys: &crate::key_ledger::KeyLedger::default(),
        worker: &crate::declarations::Declarations::default(),
      },
    )?;
    let (_, mode) = generated
      .files
      .iter()
      .find(|(path, _)| path == "src/rust/dom/core/mode.rs")
      .expect("Mode is generated");
    std::assert!(
      mode.contains("const ALL: &'static [Self] = &[Self::N2d, Self::Empty, Self::Aa];"),
      "{mode}"
    );
    Ok(())
  }

  #[test]
  fn scalar_array_unions_reach_members_and_transitive_required_dictionaries()
  -> std::result::Result<(), crate::dom_gen_error::DomGenError> {
    // Test: emit a method of a named union, two newly buildable dictionaries, and an owner that reads one.
    // Justification: a required union unlocks its owner and dependants. Ordinary members still keep their history.
    let source = "interface Options { input: Input; }
interface Outer { options: Options; }
type Input = number | number[];
interface Probe { choose(value: Input): number[] | number; }
interface Reader { readonly outer: Outer; }
interface Plain { readonly size: number; }
";
    let dom = crate::parse_declarations::parse_declarations(source)?;
    let areas = crate::read_area_table::read_area_table(
      "[[area]]\nname = \"core\"\nnames = [\"Probe\", \"Reader\", \"Plain\"]\n",
    )?;
    let exclusions = crate::read_exclusions::read_exclusions("deprecated = \"old\"\n", &dom)?;
    let generated = super::area_files(
      &crate::crate_root::crate_root(),
      &dom,
      &source.lines().collect::<std::vec::Vec<_>>(),
      &crate::hand_surface::HandSurface::default(),
      &["Options", "Outer", "Probe", "Reader", "Plain"]
        .map(|name| (name.into(), name.into()))
        .into_iter()
        .collect(),
      &crate::tables::Tables {
        areas: &areas,
        exclusions: &exclusions,
        keys: &crate::key_ledger::KeyLedger::default(),
        worker: &crate::declarations::Declarations::default(),
      },
    )?;
    let files: std::collections::BTreeMap<_, _> = generated.files.into_iter().collect();
    let probe = &files["src/rust/dom/core/probe.rs"];
    std::assert!(probe.contains("fn choose<"));
    std::assert!(
      probe.contains("crate::rust::value_or_array::ValueOrArray<crate::rust::ts_number::TsNumber>")
    );
    for path in [
      "core/probe",
      "core/options",
      "core/outer",
      "core/reader",
      "core",
    ] {
      let file = &files[&std::format!("src/rust/dom/{path}.rs")];
      std::assert_eq!(file.matches("TW-7 unions").count(), 1, "{path}");
    }
    for name in ["options", "outer"] {
      let file = &files[&std::format!("src/rust/dom/core/{name}.rs")];
      std::assert!(file.contains("NEW, generated: its required scalar-or-array member maps."));
      std::assert!(!file.contains("TW-7 (c) dictionaries"));
    }
    std::assert!(
      files["src/rust/dom/prelude.rs"].contains("the new union member traits, re-exported.")
    );
    std::assert!(!files["src/rust/dom/core/plain.rs"].contains("TW-7 unions"));
    std::result::Result::Ok(())
  }

  #[test]
  fn mixed_primitives_date_the_changed_owners_and_reach_the_prelude()
  -> std::result::Result<(), crate::dom_gen_error::DomGenError> {
    // Test: generate a mixed argument and result, a second owner's optional union, and an unrelated owner.
    // Justification: the area owning its own trait and an ordinary file must record this addition once each.
    let source = "interface ScrollIntoViewOptions { direction?: string; }\ninterface Options { flag?: string | boolean; scroll?: ScrollIntoViewOptions | boolean; }\ntype Input = number | string;\ninterface Core { choose(input: Input): boolean | string; move(input: boolean | ScrollIntoViewOptions): void; }\ninterface Plain { readonly size: number; }\n";
    let dom = crate::parse_declarations::parse_declarations(source)?;
    let areas = crate::read_area_table::read_area_table(
      "[[area]]\nname = \"core\"\nnames = [\"Core\", \"Plain\"]\n",
    )?;
    let exclusions = crate::read_exclusions::read_exclusions("deprecated = \"old\"\n", &dom)?;
    let generated = super::area_files(
      &crate::crate_root::crate_root(),
      &dom,
      &source.lines().collect::<std::vec::Vec<_>>(),
      &crate::hand_surface::HandSurface::default(),
      &["Core", "Options", "Plain", "ScrollIntoViewOptions"]
        .map(|name| (name.into(), name.into()))
        .into_iter()
        .collect(),
      &crate::tables::Tables {
        areas: &areas,
        exclusions: &exclusions,
        keys: &crate::key_ledger::KeyLedger::default(),
        worker: &crate::declarations::Declarations::default(),
      },
    )?;
    let files: std::collections::BTreeMap<_, _> = generated.files.into_iter().collect();
    for path in ["core", "core/options"] {
      let text = &files[&std::format!("src/rust/dom/{path}.rs")];
      std::assert_eq!(
        text
          .matches("its mixed primitive union members, generated.")
          .count(),
        1,
        "{path}"
      );
    }
    let core = &files["src/rust/dom/core.rs"];
    std::assert!(core.contains("fn choose<"));
    std::assert!(core.contains("Assignable<crate::rust::string_or_number::StringOrNumber>"));
    std::assert!(
      files["src/rust/dom/core/options.rs"]
        .contains("::OrUndefined<crate::rust::string_or_boolean::StringOrBoolean>")
    );
    std::assert!(!files["src/rust/dom/core/plain.rs"].contains("TW-7 general unions"));
    for path in ["core", "core/options", "core/scroll_into_view_options"] {
      let owner = &files[&std::format!("src/rust/dom/{path}.rs")];
      std::assert_eq!(
        owner
          .matches("its unions of a primitive and a named DOM type, generated.")
          .count(),
        1,
        "{path}"
      );
    }
    std::assert!(
      files["src/rust/dom/core/scroll_into_view_options.rs"]
        .contains("impl<T: crate::rust::extends::Extends<ScrollIntoViewOptions>>")
    );
    let prelude = &files["src/rust/dom/prelude.rs"];
    std::assert!(prelude.contains("the new mixed primitive member traits, re-exported."));
    std::assert!(prelude.contains("core::options::OptionsMembers"));
    std::result::Result::Ok(())
  }

  #[test]
  fn an_area_with_a_url_argument_records_the_url_union_once()
  -> std::result::Result<(), crate::dom_gen_error::DomGenError> {
    // Test: place a URL union call in its area's own file and give a mixed primitive argument to a separate owner.
    // Justification: the new member gets its own revision, and earlier primitive unions retain their original scope.
    let source = "type Text = string;\ninterface Core { check(url: URL | string): boolean; }\ninterface URL { readonly href: string; }\ninterface Plain { count(value: string | number): void; }";
    let dom = crate::parse_declarations::parse_declarations(source)?;
    let areas = crate::read_area_table::read_area_table(
      "[[area]]\nname = \"core\"\nnames = [\"Core\", \"URL\", \"Plain\"]\n",
    )?;
    let exclusions = crate::read_exclusions::read_exclusions("deprecated = \"old\"\n", &dom)?;
    let files: std::collections::BTreeMap<_, _> = super::area_files(
      &crate::crate_root::crate_root(),
      &dom,
      &source.lines().collect::<std::vec::Vec<_>>(),
      &crate::hand_surface::HandSurface::default(),
      &[("Core", "Core"), ("URL", "Url"), ("Plain", "Plain")]
        .map(|(lib, rust)| (lib.into(), rust.into()))
        .into(),
      &crate::tables::Tables {
        areas: &areas,
        exclusions: &exclusions,
        keys: &crate::key_ledger::KeyLedger::default(),
        worker: &crate::declarations::Declarations::default(),
      },
    )?
    .files
    .into_iter()
    .collect();
    for path in ["core", "core/url"] {
      let owner = &files[&std::format!("src/rust/dom/{path}.rs")];
      std::assert_eq!(
        owner
          .matches("its string or URL members, generated.")
          .count(),
        1
      );
      std::assert!(!owner.contains("its mixed primitive union members, generated."));
    }
    std::assert!(!files["src/rust/dom/core/plain.rs"].contains("TW-7 string or URL"));
    std::assert!(
      files["src/rust/dom/core/plain.rs"].contains("its mixed primitive union members, generated.")
    );
    std::assert!(
      files["src/rust/dom/core/url.rs"]
        .contains("Extends<crate::rust::string_or_url::StringOrUrl> for Url")
    );
    std::result::Result::Ok(())
  }

  #[test]
  fn collection_files_preserve_history_bounds_and_owner_methods() {
    // Test: render two collections, a type-only node and owners whose first members include a collection.
    // Justification: the new methods and proofs belong to this revision and must not appear in earlier views.
    let source = r#"type Start = string;
interface Node {}
interface ChildNode extends Node {}
interface Element extends Node {}
declare var Element: {prototype:Element};
interface NodeList { item(i:number):Node | null; [i:number]:Node; forEach(f:(n:Node,i:number,list:NodeList)=>void):void; }
interface HTMLCollectionBase { item(i:number):Element | null; [i:number]:Element; }
interface NodeListOf<TNode extends Node> extends NodeList { item(i:number):TNode; forEach(f:(n:TNode,i:number,list:NodeListOf<TNode>)=>void):void; [i:number]:TNode; }
interface HTMLCollectionOf<T extends Element> extends HTMLCollectionBase { item(i:number):T | null; namedItem(n:string):T | null; [i:number]:T; }
interface Fresh { readonly children: HTMLCollectionOf<Element>; readonly lists: NodeListOf<ChildNode>[]; }
interface Html { accept(lists: NodeListOf<ChildNode>[]): void; }
"#;
    let dom = crate::parse_declarations::parse_declarations(source).unwrap();
    let lines = source.lines().collect::<std::vec::Vec<_>>();
    let areas=crate::read_area_table::read_area_table(r#"[[area]]
name="core"
names=["Node","ChildNode","Element","NodeList","HTMLCollectionBase","NodeListOf","HTMLCollectionOf","Fresh"]
[[area]]
name="html"
names=["Html"]
"#).unwrap();
    let exclusions = crate::read_exclusions::read_exclusions("deprecated = \"old\"", &dom).unwrap();
    let rust_names = dom
      .interfaces
      .keys()
      .map(|name| (name.clone(), crate::fold_type_name::fold_type_name(name)))
      .collect();
    let keys = crate::key_ledger::KeyLedger::default();
    let tables = crate::tables::Tables {
      areas: &areas,
      exclusions: &exclusions,
      keys: &keys,
      worker: &crate::declarations::Declarations::default(),
    };
    let result = super::area_files(
      &crate::crate_root::crate_root(),
      &dom,
      &lines,
      &crate::hand_surface::HandSurface::default(),
      &rust_names,
      &tables,
    )
    .unwrap();
    let file = |path: &str| {
      result
        .files
        .iter()
        .find(|(name, _)| name == path)
        .unwrap()
        .1
        .as_str()
    };
    let node = file("src/rust/dom/core/node_list_of.rs");
    let element = file("src/rust/dom/core/html_collection_of.rs");
    for (text, head, param, base) in [
      (node, "NodeListOf", "TNode", "NodeList"),
      (element, "HtmlCollectionOf", "T", "HtmlCollectionBase"),
    ] {
      for spelling in [
        std::format!("pub struct {head}<{param}>"),
        std::format!("LibGeneric::{head}"),
        std::format!(
          "::{}::{base}>",
          crate::fold_member_name::fold_member_name(base)
        ),
      ] {
        assert!(text.contains(&spelling), "{spelling}");
      }
      for fragment in [
        "crate::rust::seal::Seal",
        "crate::rust::ty::Ty",
        "crate::rust::non_null::NonNull",
        "::types::TsType::dom_of",
        "type Value = Self;",
        "crate::rust::non_callable::NonCallable",
        "pub fn item",
        "pub fn index",
        "crate::rust::or_undefined::OrUndefined<",
      ] {
        assert!(text.contains(fragment), "{fragment}");
      }
      assert!(text.contains(&std::format!("crate::rust::nullable::Nullable<{param}>")));
    }
    assert!(node.contains("pub fn for_each") && node.contains("node_list_of::NodeListOf<TNode>"));
    assert!(element.contains("fn named_item") && !element.contains("pub fn named_item"));
    let prelude = file("src/rust/dom/prelude.rs");
    for name in [
      "TW-7 collections",
      "HtmlCollectionOfMembers",
      "NodeListOfMembers",
      "FreshMembers",
    ] {
      assert!(prelude.contains(name), "{name}");
    }
    for path in ["src/rust/dom/core/fresh.rs", "src/rust/dom/html.rs"] {
      let history = file(path).split("///").next().unwrap();
      assert!(
        history.contains("TW-7 collections")
          && !history.contains("its member trait")
          && !history.contains("TW-7 (c) arrays")
          && !history.contains("TW-7 (c)-3"),
        "{history}"
      );
    }
    let core = file("src/rust/dom/core.rs");
    for fragment in [
      "TW-7 collections",
      "pub mod node_list_of;",
      "pub mod html_collection_of;",
    ] {
      assert!(core.contains(fragment), "{fragment}");
    }
    let mut misplaced = areas.clone();
    misplaced.area[0].names.retain(|name| name != "NodeListOf");
    misplaced.area[1].names.push("NodeListOf".to_owned());
    let result = super::area_files(
      &crate::crate_root::crate_root(),
      &dom,
      &lines,
      &crate::hand_surface::HandSurface::default(),
      &rust_names,
      &crate::tables::Tables {
        areas: &misplaced,
        ..tables
      },
    );
    assert_eq!(
      result.unwrap_err(),
      crate::dom_gen_error::DomGenError::Areas {
        reason: "`NodeListOf` must be in core".to_owned()
      }
    );
  }

  #[test]
  fn algorithm_edges_follow_dictionary_ancestry_and_only_new_files_claim_the_history()
  -> std::result::Result<(), crate::dom_gen_error::DomGenError> {
    // Test: generate a base, two generations of heirs, a required hash, an optional hash and an unrelated dictionary.
    // Justification: the base and its dictionary descendants accept the union. A narrower dictionary union must stay narrower.
    let source = "interface Algorithm { name: string; }
interface Parent extends Algorithm { key: string; }
interface Child extends Parent { hash: AlgorithmIdentifier; }
interface Maybe { hash?: AlgorithmIdentifier; }
interface Plain { n: number; }
type AlgorithmIdentifier = string | Algorithm;
interface Crypto { take(x: Child, y: Plain, z: Maybe): void; }
interface ObjectHeir extends Algorithm {}
interface Core { check(x: AlgorithmIdentifier): void; }
declare var Core: { prototype: Core; cert(x: AlgorithmIdentifier): Core; };
";
    let dom = crate::parse_declarations::parse_declarations(source)?;
    let areas = crate::read_area_table::read_area_table(
      "[[area]]\nname = \"core\"\nnames = [\"Core\", \"ObjectHeir\"]\n[[area]]\nname = \"crypto\"\nnames = [\"Crypto\"]\n",
    )?;
    let exclusions = crate::read_exclusions::read_exclusions("deprecated = \"old\"\n", &dom)?;
    let files: std::collections::BTreeMap<_, _> = super::area_files(
      &crate::crate_root::crate_root(),
      &dom,
      &source.lines().collect::<std::vec::Vec<_>>(),
      &crate::hand_surface::HandSurface::default(),
      &dom
        .interfaces
        .keys()
        .map(|name| (name.clone(), name.clone()))
        .collect(),
      &crate::tables::Tables {
        areas: &areas,
        exclusions: &exclusions,
        keys: &crate::key_ledger::KeyLedger::default(),
        worker: &crate::declarations::Declarations::default(),
      },
    )?
    .files
    .into_iter()
    .collect();
    let edge = "Extends<crate::rust::string_or_algorithm::StringOrAlgorithm> for";
    let file = |stem: &str| {
      files
        .iter()
        .find(|(path, _)| path.ends_with(&std::format!("/{stem}.rs")))
        .unwrap()
        .1
        .split_whitespace()
        .collect::<std::vec::Vec<_>>()
        .join(" ")
    };
    for (stem, marker) in [
      ("algorithm", "Algorithm"),
      ("parent", "Parent"),
      ("child", "Child"),
    ] {
      assert!(
        file(stem).contains(&std::format!("{edge} {marker}")),
        "{stem}"
      );
    }
    for stem in ["plain", "maybe", "object_heir"] {
      assert!(!file(stem).contains(edge), "{stem}");
    }
    for stem in [
      "child",
      "maybe",
      "core",
      "crypto",
      "dom_settled",
      "prelude",
      "parent",
      "algorithm",
    ] {
      assert_eq!(
        file(stem).matches("TW-7 string or Algorithm").count(),
        1,
        "{stem}"
      );
    }
    assert!(file("child").contains("NEW, generated. Its required algorithm identifier maps."));
    assert!(!file("maybe").contains("NEW, generated. Its required algorithm identifier maps."));
    assert!(!file("plain").contains("TW-7 string or Algorithm"));
    assert!(!file("core").contains("its class's statics, read off"));
    Ok(())
  }

  #[test]
  fn a_class_with_an_overloaded_constructor_ends_its_file_with_it_and_dates_only_that()
  -> std::result::Result<(), crate::dom_gen_error::DomGenError> {
    // Test: `Probe` (core) and `Media` (the eponym of `media`) each declare two construct signatures and `Plain` one.
    // `Probe`'s file ends with its `Constructed` impl and carries the constructors' line once; the `media` module,
    // which declares `Media`, carries it once; `Plain`'s file and the core module carry none. `Plain`'s file offers
    // `new_1` as a single-signature constructor and carries that line once, and the core module does not.
    // Justification: the constructors are the last item of a class's file and the only text the line is derived
    // from, so a file they did not change keeps its history byte for byte.
    let source = "declare var d: D;\ninterface Probe { readonly id: string; }\ndeclare var Probe: {\n    prototype: Probe;\n    new(label: string): Probe;\n    new(a: number, b: number): Probe;\n};\ninterface Media { readonly id: string; }\ndeclare var Media: {\n    prototype: Media;\n    new(label: string): Media;\n    new(a: number, b: number): Media;\n};\ninterface Plain { readonly id: string; }\ndeclare var Plain: {\n    prototype: Plain;\n    new(a: number): Plain;\n};\n";
    let dom = crate::parse_declarations::parse_declarations(source)?;
    let areas = crate::read_area_table::read_area_table(
      "[[area]]\nname = \"core\"\nnames = [\"Probe\", \"Plain\"]\n[[area]]\nname = \"media\"\nnames = [\"Media\"]\n",
    )?;
    let exclusions = crate::read_exclusions::read_exclusions("deprecated = \"old\"\n", &dom)?;
    let files: std::collections::BTreeMap<_, _> = super::area_files(
      &crate::crate_root::crate_root(),
      &dom,
      &source.lines().collect::<std::vec::Vec<_>>(),
      &crate::hand_surface::HandSurface::default(),
      &["Probe", "Media", "Plain"]
        .map(|name| (name.into(), name.into()))
        .into_iter()
        .collect(),
      &crate::tables::Tables {
        areas: &areas,
        exclusions: &exclusions,
        keys: &crate::key_ledger::KeyLedger::default(),
        worker: &crate::declarations::Declarations::default(),
      },
    )?
    .files
    .into_iter()
    .collect();
    let line = "TW-7 overloads slice 2";
    let probe = &files["src/rust/dom/core/probe.rs"];
    std::assert_eq!(probe.matches(line).count(), 1, "{probe}");
    std::assert!(
      probe.contains("pub fn new_1<'s,")
        && probe.contains("pub fn new_2<")
        && probe
          .trim_end()
          .ends_with("impl crate::rust::constructed::Constructed for crate::rust::dom::core::probe::Probe {\n  type Class = Self;\n}"),
      "{probe}"
    );
    let media = &files["src/rust/dom/media.rs"];
    std::assert_eq!(media.matches(line).count(), 1, "{media}");
    std::assert!(media.contains("pub fn new_2<"), "{media}");
    for path in ["src/rust/dom/core/plain.rs", "src/rust/dom/core.rs"] {
      std::assert!(!files[path].contains(line), "{path}");
      std::assert!(
        !files[path].contains("Supplied-width constructor."),
        "{path}"
      );
    }
    let single = "0.2.0 overlay constructors";
    let plain = &files["src/rust/dom/core/plain.rs"];
    std::assert_eq!(plain.matches(single).count(), 1, "{plain}");
    std::assert!(
      plain.contains("pub fn new_1<'s,") && plain.contains("Single-signature constructor."),
      "{plain}"
    );
    std::assert!(!files["src/rust/dom/core.rs"].contains(single));
    std::result::Result::Ok(())
  }

  #[test]
  fn url_pattern_input_edges_follow_dictionary_ancestry_and_only_the_files_that_name_it_claim_the_history()
  -> std::result::Result<(), crate::dom_gen_error::DomGenError> {
    // Test: generate the URLPatternInit dictionary, two generations of dictionary heirs, an unrelated dictionary, an
    // interface that extends the dictionary, an owner whose optional pattern input precedes a string or URL base, and
    // an area's own interface with a required pattern input.
    // Justification: the dictionary and its dictionary descendants fill the union, nothing else does; a file that
    // names the union carries its line once, and the owner's widened call keeps the earlier lines its earlier form
    // earned without claiming the string or URL line its new base parameter would.
    let source = "interface URLPatternInit { pathname?: string; }
interface Heir extends URLPatternInit { port?: string; }
interface Grand extends Heir { search?: string; }
interface Plain { hash?: string; }
type URLPatternInput = string | URLPatternInit;
interface URL { readonly href: string; }
interface Pattern { readonly hash: string; test(input?: URLPatternInput, base?: string | URL): boolean; }
interface Core { check(input: URLPatternInput): void; }
interface Other extends URLPatternInit {}
";
    let dom = crate::parse_declarations::parse_declarations(source)?;
    let areas = crate::read_area_table::read_area_table(
      "[[area]]\nname = \"core\"\nnames = [\"Core\", \"Other\"]\n[[area]]\nname = \"net\"\nnames = [\"URL\", \"Pattern\"]\n",
    )?;
    let exclusions = crate::read_exclusions::read_exclusions("deprecated = \"old\"\n", &dom)?;
    let files: std::collections::BTreeMap<_, _> = super::area_files(
      &crate::crate_root::crate_root(),
      &dom,
      &source.lines().collect::<std::vec::Vec<_>>(),
      &crate::hand_surface::HandSurface::default(),
      &dom
        .interfaces
        .keys()
        .map(|name| (name.clone(), name.clone()))
        .collect(),
      &crate::tables::Tables {
        areas: &areas,
        exclusions: &exclusions,
        keys: &crate::key_ledger::KeyLedger::default(),
        worker: &crate::declarations::Declarations::default(),
      },
    )?
    .files
    .into_iter()
    .collect();
    let edge = "Extends<crate::rust::string_or_url_pattern_init::StringOrUrlPatternInit> for";
    let file = |stem: &str| {
      files
        .iter()
        .find(|(path, _)| path.ends_with(&std::format!("/{stem}.rs")))
        .unwrap()
        .1
        .split_whitespace()
        .collect::<std::vec::Vec<_>>()
        .join(" ")
    };
    for (stem, marker) in [
      ("url_pattern_init", "URLPatternInit"),
      ("heir", "Heir"),
      ("grand", "Grand"),
    ] {
      assert!(
        file(stem).contains(&std::format!("{edge} {marker} {{")),
        "{stem}"
      );
    }
    for stem in ["plain", "other", "pattern", "url"] {
      assert!(!file(stem).contains(edge), "{stem}");
    }
    let line = "TW-7 string or URLPatternInit, on the owner's ruling \"Structural name (Recommended)\"): its string or URLPatternInit support, generated.";
    for stem in ["url_pattern_init", "heir", "grand", "pattern", "core"] {
      assert_eq!(file(stem).matches(line).count(), 1, "{stem}");
    }
    for stem in ["plain", "other", "url", "net", "dom_settled", "prelude"] {
      assert!(
        !file(stem).contains("TW-7 string or URLPatternInit"),
        "{stem}"
      );
    }
    let pattern = file("pattern");
    let compact = pattern.replace(' ', "");
    assert!(compact.contains(
      "O0:crate::rust::optional_arg::OptionalArg<'s,crate::rust::string_or_url_pattern_init::StringOrUrlPatternInit"
    ));
    assert!(compact.contains(
      "O1:crate::rust::optional_arg::OptionalArg<'s,crate::rust::string_or_url::StringOrUrl"
    ));
    assert_eq!(
      pattern
        .matches("its members take optional and rest arguments, generated.")
        .count(),
      1
    );
    assert!(!pattern.contains("its string or URL members, generated."));
    let core = file("core");
    assert!(core.replace(' ', "").contains(
      "crate::rust::assignable::Assignable<crate::rust::string_or_url_pattern_init::StringOrUrlPatternInit"
    ));
    assert!(!core.contains("its members take `Assignable` arguments, generated."));
    Ok(())
  }
}
