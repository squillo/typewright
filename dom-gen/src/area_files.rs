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
//!
//! Every dictionary a script can build, and every string-literal type, has a file of its own too, placed by
//! `dictionary_areas` in one call: with the declarations that mention it when they agree, in the core otherwise. A
//! literal type's file holds its Rust enum, which is also its marker.
//!
//! Revision History
//! - 2026-11-21T08:21:34Z @AI(PRD-875-EXT TW-7 (c)-1, on Scott's rulings "Whole file, by area" and "Markers first"): NEW.
//! - 2026-11-21T14:33:06Z @AI(PRD-875-EXT TW-7 (c)-2, on Scott's rulings "Traits + prelude", "Exclude them too" and "Generated pub use file"): each marker's member code, the hand markers' member modules in the core area, and the prelude; and its first test, that a hand members module at a generated marker's path is refused.
//! - 2026-11-22T00:32:26Z @AI(PRD-875-EXT TW-7 (c)-3, the plan's "`Assignable` and `T <: T|null`" mechanism): each marker file, area module and hand members file carries the `assignable_line` of its items.
//! - 2026-11-22T22:19:00Z @AI(PRD-875-EXT TW-7 (c) FnN, on Scott's rulings "Fn1 through Fn5 now", "Void returns only" and "Map structurally"): each marker file and area module also carries the `function_line` of its items.
//! - 2026-11-23T00:44:05Z @AI(PRD-875-EXT TW-7 (c) dictionaries, on Scott's rulings "Plan's builder", "Read trait", "Extends edges" and "Skip unmapped"): every buildable dictionary is placed (`dictionary_areas`) and gets a marker file with its own doc; the area dependencies and the member files see them; a marker file and an area module that name a dictionary marker carry the `dictionary_line`.
//! - 2026-11-23T06:38:40Z @AI(PRD-875-EXT TW-7 (c) dictionaries): `member_files` no longer takes `rust_names` (each path ends in its marker's Rust name), so it is not passed.
//! - 2026-11-23T06:54:45Z @AI(PRD-875-EXT TW-7 (c) dictionaries, piece 2, on Scott's ruling "Plan's builder"): a dictionary file's history is its NEW line and the builder line, which every dictionary file gets. It no longer takes the `assignable_line` and `function_line` of its text: those mechanisms came before dictionary files existed. That fixes forward f6b83fc, which gave `AudioDecoderInit` and `VideoDecoderInit` the FnN line for their callback reads.
//! - 2026-11-23T14:07:39Z @AI(PRD-875-EXT TW-7 (c) literal enums, on Scott's rulings "Enum is the marker" and "N prefix, Empty"): every literal type (`literal_aliases`) is a marker while the buildable dictionaries are found, is placed in the same call as the dictionaries, so one that went to the core for want of a referrer has no say (Scott's ruling "Apply rule 5"), and gets a file of its Rust enum (`render_literal_enum`, `render_literal_enum_doc`); a dictionary that holds a literal type says `Ty::widens` (`widening_dictionaries`, Scott's ruling "Annotate the const"); a dictionary the literal types made buildable is NEW with them; and a marker file, dictionary file and area module that name a literal type, or a dictionary the literal types made buildable or moved, carry the `literal_enum_line`.
//! - 2026-11-24T16:05:04Z @AI(PRD-875-EXT TW-7 (c) constants, on Scott's rulings "Read by name" and "Upper-case it"): a marker file ends with its constants (`MemberCode::constants`) and carries the `constant_line`.

/// The area files for the crate at `crate_root`, from the model `dom` (read from the file's `lines`), the hand
/// surface `surface`, the lib-to-Rust name map `rust_names`, the area table `table` and the `exclusions`.
pub fn area_files(
  crate_root: &std::path::Path,
  dom: &crate::declarations::Declarations,
  lines: &[&str],
  surface: &crate::hand_surface::HandSurface,
  rust_names: &std::collections::BTreeMap<std::string::String, std::string::String>,
  table: &crate::area_table::AreaTable,
  exclusions: &crate::exclusion_table::ExclusionTable,
) -> std::result::Result<crate::generated::Generated, crate::dom_gen_error::DomGenError> {
  let hand: std::collections::BTreeSet<std::string::String> = surface
    .markers
    .iter()
    .map(|marker| marker.lib.clone())
    .collect();
  let markers = crate::marker_names::marker_names(dom, &hand);
  let mut placed = crate::assign_areas::assign_areas(dom, table, &markers, &hand)?;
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
  // want of a referrer has no say in a literal type's area either (Scott's ruling "Apply rule 5").
  let placeable: std::collections::BTreeSet<std::string::String> =
    dictionaries.union(&literal_names).cloned().collect();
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
        .filter_map(|name| paths.get(name).cloned()),
    )
    .collect();
  let dependencies = crate::area_dependencies::area_dependencies(dom, table, &placed)?;
  let places = place(&paths, &placed);
  let code = crate::member_files::member_files(
    dom,
    lines,
    exclusions,
    surface,
    &places,
    &dependencies,
    &dictionaries,
  )?;
  let widening = crate::widening_dictionaries::widening_dictionaries(
    &dictionaries,
    &code.items,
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
  let mut files = std::vec![(
    std::string::String::from("src/rust/dom.rs"),
    crate::render_dom_module::render_dom_module(&areas, true),
  )];
  for area in &areas {
    let module = crate::area_module::area_module(area);
    let names: std::vec::Vec<&std::string::String> = markers
      .iter()
      .chain(&dictionaries)
      .chain(&literal_names)
      .collect::<std::collections::BTreeSet<_>>()
      .into_iter()
      .filter(|name| placed.get(*name) == std::option::Option::Some(area))
      .collect();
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
      let extends: std::vec::Vec<std::string::String> = crate::ancestors::ancestors(dom, name)
        .iter()
        .filter_map(|ancestor| paths.get(ancestor).cloned())
        .collect();
      let members = code.items.get(*name);
      let items = match literals.get(*name) {
        std::option::Option::Some(texts) => {
          crate::render_literal_enum::render_literal_enum(name, &rust, texts)
        }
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
      };
      let file = crate::fold_member_name::fold_member_name(name);
      if file == module {
        eponym = std::option::Option::Some(items);
        altered |= members.is_some();
        continue;
      }
      let line = dom
        .interfaces
        .get(*name)
        .and_then(|interface| interface.lines.first().copied())
        .or_else(|| dom.type_aliases.get(*name).map(|alias| alias.line))
        .unwrap_or_default();
      let later = std::string::String::from(crate::assignable_line::assignable_line(&items))
        + crate::function_line::function_line(&items);
      own_files.push((
        std::format!("src/rust/dom/{module}/{file}.rs"),
        if literals.contains_key(*name) {
          crate::render_literal_enum_doc::render_literal_enum_doc(name, &rust, line)
        } else if dictionaries.contains(*name) && !before.contains(*name) {
          crate::render_dictionary_doc::render_dictionary_doc(
            name,
            &rust,
            line,
            "",
            "//! - 2026-11-23T14:07:39Z @AI(PRD-875-EXT TW-7 (c) literal enums, on Scott's rulings \"Enum is the marker\" and \"N prefix, Empty\"): NEW, generated: a dictionary a script can build now that its members' literal types map, with its reads and its builder.\n",
          )
        } else if dictionaries.contains(*name) {
          crate::render_dictionary_doc::render_dictionary_doc(
            name,
            &rust,
            line,
            &(std::string::String::from("//! - 2026-11-23T06:54:45Z @AI(PRD-875-EXT TW-7 (c) dictionaries, piece 2, on Scott's ruling \"Plan's builder\"): its builder, `new` and a setter per optional member, generated.\n")
              + crate::literal_enum_line::literal_enum_line(
                &items,
                &literal_enum_paths,
                widening.contains(*name),
              )),
            "//! - 2026-11-23T00:44:05Z @AI(PRD-875-EXT TW-7 (c) dictionaries, on Scott's rulings \"Plan's builder\", \"Read trait\", \"Extends edges\" and \"Skip unmapped\"): NEW, generated.\n",
          )
        } else {
          crate::render_marker_doc::render_marker_doc(
            name,
            &rust,
            line,
            members.is_some(),
            &(later
              + crate::dictionary_line::dictionary_line(&items, &dictionary_paths)
              + crate::literal_enum_line::literal_enum_line(&items, &literal_enum_paths, false)
              + crate::constant_line::constant_line(&items)),
          )
        } + &items,
      ));
    }
    let mut own_modules: std::vec::Vec<std::string::String> = names
      .iter()
      .map(|name| crate::fold_member_name::fold_member_name(name))
      .filter(|file| *file != module)
      .collect();
    if core.as_ref() == std::option::Option::Some(area) {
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
    let eponym_items = eponym.as_deref().unwrap_or_default();
    let listing: std::string::String = names
      .iter()
      .filter(|name| dictionaries.contains(**name) || literals.contains_key(**name))
      .filter_map(|name| paths.get(*name))
      .map(|path| path.clone() + "\n")
      .collect::<std::string::String>()
      + eponym_items;
    files.push((
      std::format!("src/rust/dom/{module}.rs"),
      crate::render_area_module::render_area_module(
        area,
        &own_modules,
        eponym.as_deref(),
        altered,
        &(std::string::String::from(crate::assignable_line::assignable_line(eponym_items))
          + crate::function_line::function_line(eponym_items)
          + crate::dictionary_line::dictionary_line(&listing, &dictionary_paths)
          + crate::literal_enum_line::literal_enum_line(&listing, &literal_enum_paths, false)),
      ),
    ));
    files.extend(own_files);
  }
  files.push((
    std::string::String::from("src/rust/dom/prelude.rs"),
    code.prelude,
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
  std::result::Result::Ok(crate::generated::Generated {
    files: crate::format_rust::format_rust(crate_root, "src/rust/dom.rs", files)?,
    features,
  })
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
        spelling: crate::hand_spelling::HandSpelling::Absent,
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
        &table,
        &exclusions,
      ),
      std::result::Result::Err(crate::dom_gen_error::DomGenError::Members {
        reason: std::string::String::from(
          "the hand members' module `element` is also a marker's module in `core`"
        ),
      })
    );
  }
}
