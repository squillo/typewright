//! `check_es_markers`: each hand ES marker's spelling, ancestry and reach against the ES lib's model.
//!
//! For a marker `M` naming the ES type `L`:
//! - `spelling of M`: `spelling` is `TsType::Named` of `L` (`Named(L)`); a marker spelled any other way reads
//!   `another TsType` and disagrees;
//! - `M extends A` and `ancestors of M`: as `check_markers` compares them, over the ES lib's interfaces (its own
//!   spelling facts, which name the DOM's table, are not the ES markers');
//! - `reach of M`: its `impl Ambient`'s reach is `Everywhere`, since the ES library is part of every place's lib (the
//!   strict check compiles every typed program with `--lib es2022,dom`); a marker with no `Ambient` impl reads
//!   `(none)` and disagrees.
//!
//! Revision History
//! - 2026-12-24T21:18:23Z @AI(typewright-v1 0.2.0 Phase D step (b), on the owner's ruling "Hand-typed, lib-checked (Recommended)"): NEW.

/// The findings for every marker of `surface`, whose spellings `es` holds, against `declarations` (the ES lib's model)
/// named by `lib_names`: every spelling, then each marker's ancestry, then every reach.
pub fn check_es_markers(
  declarations: &crate::declarations::Declarations,
  surface: &crate::hand_surface::HandSurface,
  es: &crate::es_surface::EsSurface,
  lib_names: &std::collections::BTreeMap<std::string::String, std::string::String>,
) -> std::vec::Vec<crate::finding::Finding> {
  let mut findings: std::vec::Vec<crate::finding::Finding> = surface
    .markers
    .iter()
    .map(|marker| {
      let hand = es.spellings.get(&marker.name).map_or_else(
        || std::string::String::from("another TsType"),
        |name| std::format!("Named({name})"),
      );
      let lib = std::format!("Named({})", marker.lib);
      crate::finding::Finding {
        fact: std::format!("spelling of {}", marker.name),
        agrees: hand == lib,
        hand,
        lib,
        sound: std::vec::Vec::new(),
      }
    })
    .collect();
  findings.extend(
    crate::check_markers::check_markers(declarations, surface, lib_names)
      .into_iter()
      .filter(|finding| !finding.fact.starts_with("spelling of ")),
  );
  findings.extend(surface.markers.iter().map(|marker| {
    let hand = surface
      .reaches
      .get(&marker.name)
      .cloned()
      .unwrap_or_else(|| std::string::String::from("(none)"));
    crate::finding::Finding {
      fact: std::format!("reach of {}", marker.name),
      agrees: hand == "Everywhere",
      hand,
      lib: std::string::String::from("Everywhere"),
      sound: std::vec::Vec::new(),
    }
  }));
  findings
}

#[cfg(test)]
mod tests {
  #[test]
  fn a_marker_agrees_when_it_is_named_as_its_type_reached_everywhere_and_extends_its_ancestors() {
    // Test: with the ES interfaces `Error` and `RangeError extends Error`: `Error` spelled `Named(Error)`, reached
    // `Everywhere`, with no edge, agrees on its three facts; `RangeError`, spelled `Named(Error)`, reached `DomOnly`
    // and extending `Error`, agrees on its edge and ancestors and disagrees on its spelling and reach; a marker with no
    // `Named` spelling reads `another TsType` and one with no reach `(none)`; and no DOM spelling fact is among them.
    // Justification: these are the facts that hold an ES marker to its type; a spelling of another type would let a
    // value be annotated as what it is not, and a reach narrower than `Everywhere` would refuse an ES built-in where
    // every place has it.
    let declarations = match crate::parse_declarations::parse_declarations(
      "interface Error { message: string; }\ninterface RangeError extends Error {}\ninterface URIError extends Error {}\n",
    ) {
      std::result::Result::Ok(declarations) => declarations,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    let lib_names = match crate::lib_names::lib_names(&declarations) {
      std::result::Result::Ok(lib_names) => lib_names,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    let marker = |name: &str, lib: &str, extends: &[&str]| crate::hand_marker::HandMarker {
      name: std::string::String::from(name),
      lib: std::string::String::from(lib),
      spelling: crate::hand_spelling::HandSpelling::Other,
      extends: extends
        .iter()
        .map(|edge| std::string::String::from(*edge))
        .collect(),
      file: std::string::String::from("src/rust/es/m.rs"),
    };
    let text = |text: &str| std::string::String::from(text);
    let surface = crate::hand_surface::HandSurface {
      markers: std::vec![
        marker("Error", "Error", &[]),
        marker("RangeError", "RangeError", &["Error"]),
        marker("UriError", "URIError", &[])
      ],
      reaches: std::collections::BTreeMap::from([
        (text("Error"), text("Everywhere")),
        (text("RangeError"), text("DomOnly")),
      ]),
      ..crate::hand_surface::HandSurface::default()
    };
    let es = crate::es_surface::EsSurface {
      spellings: std::collections::BTreeMap::from([
        (text("Error"), text("Error")),
        (text("RangeError"), text("Error")),
      ]),
      constructors: std::vec::Vec::new(),
    };
    let found: std::vec::Vec<(
      std::string::String,
      bool,
      std::string::String,
      std::string::String,
    )> = super::check_es_markers(&declarations, &surface, &es, &lib_names)
      .into_iter()
      .map(|finding| {
        std::assert!(finding.sound.is_empty() || finding.fact.starts_with("ancestors of "));
        (finding.fact, finding.agrees, finding.hand, finding.lib)
      })
      .collect();
    let row =
      |fact: &str, agrees: bool, hand: &str, lib: &str| (text(fact), agrees, text(hand), text(lib));
    std::assert_eq!(
      found,
      [
        row("spelling of Error", true, "Named(Error)", "Named(Error)"),
        row(
          "spelling of RangeError",
          false,
          "Named(Error)",
          "Named(RangeError)"
        ),
        row(
          "spelling of UriError",
          false,
          "another TsType",
          "Named(URIError)"
        ),
        row("ancestors of Error", true, "", ""),
        row("RangeError extends Error", true, "Error", "Error"),
        row("ancestors of RangeError", true, "Error", "Error"),
        row("ancestors of UriError", false, "", "Error"),
        row("reach of Error", true, "Everywhere", "Everywhere"),
        row("reach of RangeError", false, "DomOnly", "Everywhere"),
        row("reach of UriError", false, "(none)", "Everywhere"),
      ]
    );
  }
}
