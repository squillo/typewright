//! `area_files`: `src/rust/dom.rs`, each area's module file and each generated marker, formatted, with the `dom-*`
//! features they need.
//!
//! The markers are placed by `dom-gen/areas.toml`. A marker's module is its lib name in snake case
//! (`HTMLDivElement` is `html_div_element`), under its area's module, so its path is
//! `crate::rust::dom::<area>::<module>::<Marker>`; a marker whose module would be its area's own name (`Window`) is
//! declared in the area's file, as `crate::rust::dom::window::Window`. It extends every ancestor that has a marker, generated or hand;
//! an ancestor with none (`Error`, from the ES library, or a generic) is left out, which only narrows. Each area's
//! feature turns on the core and the area of every ancestor; `dom-all` turns on every area.
//!
//! Revision History
//! - 2026-11-21T08:21:34Z @AI(PRD-875-EXT TW-7 (c)-1, on Scott's rulings "Whole file, by area" and "Markers first"): NEW.

/// The area files for the crate at `crate_root`, from the model `dom`, the hand surface `surface`, the lib-to-Rust
/// name map `rust_names` and the area table `table`.
pub fn area_files(
  crate_root: &std::path::Path,
  dom: &crate::declarations::Declarations,
  surface: &crate::hand_surface::HandSurface,
  rust_names: &std::collections::BTreeMap<std::string::String, std::string::String>,
  table: &crate::area_table::AreaTable,
) -> std::result::Result<crate::generated::Generated, crate::dom_gen_error::DomGenError> {
  let hand: std::collections::BTreeSet<std::string::String> = surface
    .markers
    .iter()
    .map(|marker| marker.lib.clone())
    .collect();
  let markers = crate::marker_names::marker_names(dom, &hand);
  let placed = crate::assign_areas::assign_areas(dom, table, &markers, &hand)?;
  let dependencies = crate::area_dependencies::area_dependencies(dom, table, &placed)?;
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
  for (name, area) in &placed {
    let area_module = crate::area_module::area_module(area);
    let module = crate::fold_member_name::fold_member_name(name);
    let rust = rust_name(name)?;
    paths.insert(
      name.clone(),
      if module == area_module {
        std::format!("crate::rust::dom::{area_module}::{rust}")
      } else {
        std::format!("crate::rust::dom::{area_module}::{module}::{rust}")
      },
    );
  }
  let spelled: std::collections::BTreeMap<&str, &str> = surface
    .dom_interfaces
    .iter()
    .map(|interface| (interface.text.as_str(), interface.variant.as_str()))
    .collect();
  let areas: std::vec::Vec<std::string::String> =
    table.area.iter().map(|area| area.name.clone()).collect();
  let mut files = std::vec![(
    std::string::String::from("src/rust/dom.rs"),
    crate::render_dom_module::render_dom_module(&areas),
  )];
  for area in &areas {
    let module = crate::area_module::area_module(area);
    let names: std::vec::Vec<&std::string::String> = markers
      .iter()
      .filter(|name| placed.get(*name) == std::option::Option::Some(area))
      .collect();
    let mut own_files = std::vec::Vec::new();
    let mut eponym = std::option::Option::None;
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
      let items = crate::render_marker::render_marker(name, &rust, &spelling, &extends);
      let file = crate::fold_member_name::fold_member_name(name);
      if file == module {
        eponym = std::option::Option::Some(items);
        continue;
      }
      let line = dom
        .interfaces
        .get(*name)
        .and_then(|interface| interface.lines.first().copied())
        .unwrap_or_default();
      own_files.push((
        std::format!("src/rust/dom/{module}/{file}.rs"),
        crate::render_marker_doc::render_marker_doc(name, &rust, line) + &items,
      ));
    }
    let own_modules: std::vec::Vec<std::string::String> = names
      .iter()
      .map(|name| crate::fold_member_name::fold_member_name(name))
      .filter(|file| *file != module)
      .collect();
    files.push((
      std::format!("src/rust/dom/{module}.rs"),
      crate::render_area_module::render_area_module(area, &own_modules, eponym.as_deref()),
    ));
    files.extend(own_files);
  }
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
