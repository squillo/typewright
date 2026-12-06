//! `dictionary_areas`: the area of every buildable dictionary, by the TW-7 plan's §1 rule 5.
//!
//! A dictionary goes with the declarations that refer to it when those agree, and to the core otherwise. A
//! declaration refers to it when one of its lines (its heading or a member) mentions it: a marker's member or a member
//! of its constructor object (a static method, or `new`), a hand marker's (which counts as the core's), or another
//! buildable dictionary's, including a dictionary that extends it.
//! A dictionary is placed once every dictionary that refers to it is placed. This repeats until nothing more can be
//! placed, and then the rest (dictionaries that refer to each other in a ring) go to the core, as do the dictionaries
//! nothing refers to. Those go there for want of a referrer, not by agreement, so they have no say in the area of a
//! dictionary they only mention: lib.dom's `EncodedAudioChunkMetadata`, which only a callback mentions, does not pull
//! `AudioDecoderConfig` out of webcodecs. They keep their say over a dictionary they extend, because an heir in the
//! core must not extend an ancestor in another area, which every area's feature already depends on.
//!
//! A string-literal type is placed by the same rule, in the same call (the owner's ruling "Apply rule 5"): the
//! dictionaries are among its referrers, so it waits for them, and one that went to the core for want of a referrer
//! has no say in its area. It is not an interface, so it mentions nothing.
//!
//! Revision History
//! - 2026-11-23T00:39:17Z @AI(typewright-v1 TW-7 (c) dictionaries, on the owner's rulings "Plan's builder", "Read trait", "Extends edges" and "Skip unmapped"): NEW.
//! - 2026-11-23T14:07:39Z @AI(typewright-v1 TW-7 (c) literal enums, on the owner's ruling "Enum is the marker"): the doc says the literal types are placed by this rule too, in the same call as the dictionaries, which are among their referrers (the owner's ruling "Apply rule 5"; doc only; no behaviour change).
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The area of each dictionary in `buildable`, given the file's `lines`, the markers' areas `placed`, the hand
/// markers `hand` and the `core` area.
pub fn dictionary_areas(
  dom: &crate::declarations::Declarations,
  lines: &[&str],
  buildable: &std::collections::BTreeSet<std::string::String>,
  placed: &std::collections::BTreeMap<std::string::String, std::string::String>,
  hand: &std::collections::BTreeSet<std::string::String>,
  core: &str,
) -> std::collections::BTreeMap<std::string::String, std::string::String> {
  let refers = |referrer: &str, name: &str| {
    let interface = dom
      .interfaces
      .get(referrer)
      .into_iter()
      .flat_map(|interface| {
        interface
          .lines
          .iter()
          .copied()
          .chain(interface.members.iter().map(|member| member.line))
      });
    let constructor = dom
      .constructors
      .get(referrer)
      .into_iter()
      .flat_map(|object| object.members.iter().map(|member| member.line));
    interface
      .chain(constructor)
      .filter_map(|line| lines.get((line as usize).wrapping_sub(1)))
      .any(|text| crate::mentions::mentions(text, name))
  };
  let mut areas: std::collections::BTreeMap<std::string::String, std::string::String> =
    std::collections::BTreeMap::new();
  let mut unreferred: std::collections::BTreeSet<std::string::String> =
    std::collections::BTreeSet::new();
  loop {
    let decided: std::vec::Vec<(
      std::string::String,
      std::option::Option<std::string::String>,
    )> = buildable
      .iter()
      .filter(|name| !areas.contains_key(*name) && !unreferred.contains(*name))
      .filter(|name| {
        !buildable.iter().any(|other| {
          other != *name
            && !areas.contains_key(other)
            && !unreferred.contains(other)
            && refers(other, name)
        })
      })
      .map(|name| {
        let referring: std::collections::BTreeSet<&str> = placed
          .iter()
          .map(|(owner, area)| (owner.as_str(), area.as_str()))
          .chain(hand.iter().map(|owner| (owner.as_str(), core)))
          .chain(
            areas
              .iter()
              .map(|(owner, area)| (owner.as_str(), area.as_str())),
          )
          .chain(
            unreferred
              .iter()
              .filter(|heir| crate::ancestors::ancestors(dom, heir).contains(name))
              .map(|heir| (heir.as_str(), core)),
          )
          .filter(|(owner, _)| refers(owner, name))
          .map(|(_, area)| area)
          .collect();
        let area = match referring.iter().collect::<std::vec::Vec<_>>().as_slice() {
          [] => std::option::Option::None,
          [one] => std::option::Option::Some(std::string::String::from(**one)),
          _ => std::option::Option::Some(std::string::String::from(core)),
        };
        (name.clone(), area)
      })
      .collect();
    if decided.is_empty() {
      for name in buildable {
        areas
          .entry(name.clone())
          .or_insert_with(|| std::string::String::from(core));
      }
      return areas;
    }
    for (name, area) in decided {
      match area {
        std::option::Option::Some(area) => {
          areas.insert(name, area);
        }
        std::option::Option::None => {
          unreferred.insert(name);
        }
      }
    }
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn a_dictionary_goes_with_the_declarations_that_mention_it_when_they_agree() {
    // Test: `Solo`, mentioned by the html marker `Form` only, is html; `Shared`, mentioned by `Form` and the svg
    // marker `Path`, is core; `Hand`, mentioned by `Form` and the hand `Element` (which counts as the core's), is core; `Inner`, mentioned only by `Solo`
    // (which waits for nothing), follows it to html; `Base`, extended by `Solo` alone, is html too; `Ring1` and
    // `Ring2`, which mention each other, and `Lone`, mentioned by nothing, are core; `Static`, mentioned only by the
    // svg class `Path`'s constructor object, is svg; `Used`, mentioned by `Form` and by `Floating` (which nothing
    // mentions, so it has no say), is html; `Root`, mentioned by `Form` and extended by `Orphan` (which nothing
    // mentions, but which keeps its say over what it extends), is core.
    // Justification: a dictionary placed apart from the declarations that use it would make their area's feature
    // need another area's, for a type only they read.
    let source = "interface Base { z?: string; }\ninterface Solo extends Base { inner: Inner; }\ninterface Inner { a: string; }\ninterface Shared { b: string; }\ninterface Hand { c: string; }\ninterface Ring1 { r?: Ring2; }\ninterface Ring2 { r?: Ring1; }\ninterface Lone { d: string; }\ninterface Static { e: string; }\ninterface Floating { u?: Used; }\ninterface Root { g?: string; }\ninterface Orphan extends Root { h?: string; }\ninterface Used { f: string; }\ntype Gap = string;\ninterface Form { submit(init: Solo): void; share(s: Shared): void; use(u: Used): void; root(r: Root): void; hand(h: Hand): void; }\ninterface Path { share(s: Shared): void; }\ndeclare var Path: {\n    prototype: Path;\n    supported(s: Static): boolean;\n};\ninterface Element { hand(h: Hand): void; }\n";
    let dom = match crate::parse_declarations::parse_declarations(source) {
      std::result::Result::Ok(dom) => dom,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    let lines: std::vec::Vec<&str> = source.lines().collect();
    let s = std::string::String::from;
    let buildable = [
      "Base", "Solo", "Inner", "Shared", "Hand", "Ring1", "Ring2", "Lone", "Static", "Floating",
      "Used", "Root", "Orphan",
    ]
    .map(s)
    .into_iter()
    .collect();
    let placed = std::collections::BTreeMap::from([(s("Form"), s("html")), (s("Path"), s("svg"))]);
    let hand = std::iter::once(s("Element")).collect();
    std::assert_eq!(
      super::dictionary_areas(&dom, &lines, &buildable, &placed, &hand, "core"),
      std::collections::BTreeMap::from([
        (s("Base"), s("html")),
        (s("Floating"), s("core")),
        (s("Hand"), s("core")),
        (s("Inner"), s("html")),
        (s("Lone"), s("core")),
        (s("Orphan"), s("core")),
        (s("Ring1"), s("core")),
        (s("Ring2"), s("core")),
        (s("Root"), s("core")),
        (s("Shared"), s("core")),
        (s("Solo"), s("html")),
        (s("Static"), s("svg")),
        (s("Used"), s("html")),
      ])
    );
  }
}
