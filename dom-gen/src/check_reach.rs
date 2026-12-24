//! `check_reach`: each hand marker's reach against lib.webworker.d.ts.
//!
//! For a marker `M` naming the lib interface `L`, the fact `reach of M`: the reach its `impl Ambient` gives is
//! `Everywhere` when lib.webworker.d.ts declares `L` too (`worker_has`: its constructor object, for a class) and
//! `DomOnly` otherwise; a marker with no `Ambient` impl reads `(none)` and disagrees. No kind excuses a reach: a hand
//! `Everywhere` the worker lacks would admit a page-only type into a worker, and a hand `DomOnly` it has would refuse a
//! worker's type. The generated markers' reaches are written from the same `worker_has`, in `dom_reach`.
//!
//! Revision History
//! - 2026-12-23T16:27:40Z @AI(typewright-v1 0.2.0 Phase C C+D, on the owner's ruling "B: Ambient+Reach (Recommended)"): NEW.

/// The `reach of M` finding for every marker of `surface`, against `declarations` (lib.dom's model) and `worker`
/// (lib.webworker's).
pub fn check_reach(
  declarations: &crate::declarations::Declarations,
  surface: &crate::hand_surface::HandSurface,
  worker: &crate::declarations::Declarations,
) -> std::vec::Vec<crate::finding::Finding> {
  surface
    .markers
    .iter()
    .map(|marker| {
      let hand = surface
        .reaches
        .get(&marker.name)
        .cloned()
        .unwrap_or_else(|| std::string::String::from("(none)"));
      let lib = if crate::worker_has::worker_has(declarations, worker, &marker.lib) {
        "Everywhere"
      } else {
        "DomOnly"
      };
      crate::finding::Finding {
        fact: std::format!("reach of {}", marker.name),
        agrees: hand == lib,
        hand,
        lib: std::string::String::from(lib),
        sound: std::vec::Vec::new(),
      }
    })
    .collect()
}

#[cfg(test)]
mod tests {
  fn parsed(source: &str) -> crate::declarations::Declarations {
    match crate::parse_declarations::parse_declarations(source) {
      std::result::Result::Ok(declarations) => declarations,
      std::result::Result::Err(error) => std::panic!("{error}"),
    }
  }

  #[test]
  fn a_hand_reach_agrees_only_with_whether_the_worker_declares_the_class() {
    // Test: with the classes `Event` and `Video` in lib.dom and only `Event`'s constructor object in the worker:
    // `Event` reached `Everywhere` and `Video` reached `DomOnly` agree; `Video` reached `Everywhere`, `Event` reached
    // `DomOnly`, and a marker with no reach disagree, with no kind.
    // Justification: a hand reach is what admits a foreign global of the marker into a worker; one the check did not
    // hold to lib.webworker.d.ts could admit a page-only class there, or refuse a worker's own.
    let dom = parsed(
      "interface Event {}\ndeclare var Event: { prototype: Event; };\ninterface Video {}\ndeclare var Video: { prototype: Video; };\n",
    );
    let worker =
      parsed("interface Event {}\ndeclare var Event: { prototype: Event; };\ninterface Video {}\n");
    let marker = |name: &str| crate::hand_marker::HandMarker {
      name: std::string::String::from(name),
      lib: std::string::String::from(name),
      spelling: crate::hand_spelling::HandSpelling::Other,
      extends: std::vec::Vec::new(),
      file: std::string::String::from("m.rs"),
    };
    let verdicts = |reaches: &[(&str, &str)]| {
      let surface = crate::hand_surface::HandSurface {
        markers: std::vec![marker("Event"), marker("Video")],
        reaches: reaches
          .iter()
          .map(|(name, reach)| {
            (
              std::string::String::from(*name),
              std::string::String::from(*reach),
            )
          })
          .collect(),
        ..crate::hand_surface::HandSurface::default()
      };
      super::check_reach(&dom, &surface, &worker)
        .into_iter()
        .map(|finding| {
          (
            finding.fact,
            finding.agrees,
            finding.hand,
            finding.lib,
            finding.sound.is_empty(),
          )
        })
        .collect::<std::vec::Vec<_>>()
    };
    let row = |fact: &str, agrees: bool, hand: &str, lib: &str| {
      (
        std::string::String::from(fact),
        agrees,
        std::string::String::from(hand),
        std::string::String::from(lib),
        true,
      )
    };
    std::assert_eq!(
      verdicts(&[("Event", "Everywhere"), ("Video", "DomOnly")]),
      std::vec![
        row("reach of Event", true, "Everywhere", "Everywhere"),
        row("reach of Video", true, "DomOnly", "DomOnly"),
      ]
    );
    std::assert_eq!(
      verdicts(&[("Event", "DomOnly"), ("Video", "Everywhere")]),
      std::vec![
        row("reach of Event", false, "DomOnly", "Everywhere"),
        row("reach of Video", false, "Everywhere", "DomOnly"),
      ]
    );
    std::assert_eq!(
      verdicts(&[("Event", "Everywhere")]),
      std::vec![
        row("reach of Event", true, "Everywhere", "Everywhere"),
        row("reach of Video", false, "(none)", "DomOnly"),
      ]
    );
  }
}
