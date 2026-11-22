//! `member_files`: every owner's member trait, the inherent methods for shared names, and the prelude.
//!
//! Every interface with a marker, hand or generated, is an owner: its trait offers the members `owner_members`
//! gives it, minus those a method every value has would shadow (`HandSurface::every_value`), and minus those a hand
//! member of the same Rust name but a different DOM member would shadow on a type both reach. A hand member that is
//! the same DOM member does not refuse it: on the hand marker's own types the hand member answers, and every other
//! subtype gets the generated one.
//!
//! A type reaches its own trait and those of the owners it extends (a generated marker extends every lib ancestor
//! with a marker; a hand marker extends its hand edges). Where two of them offer one name, the type gets an
//! inherent method for it (Scott's ruling "Traits + prelude": the pairs two owners share become inherent methods):
//! its own declaration when it has one, else the one its owners agree on byte for byte. A name a hand member already
//! answers on the type, or one the owners disagree on, gets none.
//!
//! Each member is gated on the areas its types need beyond its owner's features (the owner's area and every area
//! that area turns on).
//!
//! Revision History
//! - 2026-11-21T14:33:06Z @AI(PRD-875-EXT TW-7 (c)-2, on Scott's rulings "Traits + prelude", "Exclude them too" and "Generated pub use file"): NEW.
//! - 2026-11-22T00:32:26Z @AI(PRD-875-EXT TW-7 (c)-3, the plan's "`Assignable` and `T <: T|null`" mechanism, on Scott's ruling "Re-pin the header"): a hand members file's header carries the `assignable_line` of its items; the test's expected header gains the (c)-3 line by that ruling, and no other expected value changed.

/// The member code for `dom`, given the file's `lines`, the `exclusions`, the hand `surface`, the marker `places`
/// (lib name to path and area, none for a hand marker), the areas' direct `dependencies` and the lib-to-Rust
/// `rust_names`.
pub fn member_files(
  dom: &crate::declarations::Declarations,
  lines: &[&str],
  exclusions: &crate::exclusion_table::ExclusionTable,
  surface: &crate::hand_surface::HandSurface,
  places: &std::collections::BTreeMap<
    std::string::String,
    (
      std::string::String,
      std::option::Option<std::string::String>,
    ),
  >,
  dependencies: &std::collections::BTreeMap<
    std::string::String,
    std::collections::BTreeSet<std::string::String>,
  >,
  rust_names: &std::collections::BTreeMap<std::string::String, std::string::String>,
) -> std::result::Result<crate::member_code::MemberCode, crate::dom_gen_error::DomGenError> {
  let core = std::string::String::from("core");
  let area_of = |lib: &str| {
    places
      .get(lib)
      .and_then(|(_, area)| area.clone())
      .unwrap_or_else(|| core.clone())
  };
  let closure = |area: std::string::String| {
    let mut found = std::collections::BTreeSet::from([area.clone()]);
    let mut queue = std::vec![area];
    while let std::option::Option::Some(next) = queue.pop() {
      for need in dependencies.get(&next).into_iter().flatten() {
        if found.insert(need.clone()) {
          queue.push(need.clone());
        }
      }
    }
    found
  };
  let hand_lib: std::collections::BTreeMap<&str, &str> = surface
    .markers
    .iter()
    .map(|marker| (marker.name.as_str(), marker.lib.as_str()))
    .collect();
  let reach: std::collections::BTreeMap<&str, std::vec::Vec<std::string::String>> = places
    .keys()
    .map(|marker| {
      let mut owners = std::vec![marker.clone()];
      match surface.markers.iter().find(|hand| hand.lib == *marker) {
        std::option::Option::Some(hand) => owners.extend(hand.extends.iter().filter_map(|rust| {
          hand_lib
            .get(rust.as_str())
            .map(|lib| std::string::String::from(*lib))
        })),
        std::option::Option::None => owners.extend(crate::ancestors::ancestors(dom, marker)),
      }
      (marker.as_str(), owners)
    })
    .collect();
  let mut receivers: std::collections::BTreeMap<&str, std::collections::BTreeSet<&str>> =
    std::collections::BTreeMap::new();
  for (marker, owners) in &reach {
    for owner in owners {
      receivers.entry(owner.as_str()).or_default().insert(*marker);
    }
  }
  let no_receivers = std::collections::BTreeSet::new();
  let mut kept: std::collections::BTreeMap<
    &str,
    std::vec::Vec<crate::generated_member::GeneratedMember>,
  > = std::collections::BTreeMap::new();
  for owner in places.keys() {
    let mine = receivers.get(owner.as_str()).unwrap_or(&no_receivers);
    let members = crate::owner_members::owner_members(dom, lines, exclusions, places, owner)?
      .into_iter()
      .filter(|member| {
        !surface.every_value.contains(member.rust())
          && !surface.members.iter().any(|hand| {
            hand.rust_name == member.rust()
              && !(hand.dom_name == member.dom() && hand.access == member.access())
              && receivers
                .get(hand.receiver.as_str())
                .is_some_and(|theirs| !theirs.is_disjoint(mine))
          })
      })
      .collect();
    kept.insert(owner.as_str(), members);
  }
  let mut code = crate::member_code::MemberCode::default();
  let mut prelude = std::vec::Vec::new();
  for (owner, members) in &kept {
    if members.is_empty() {
      continue;
    }
    let rust =
      rust_names
        .get(*owner)
        .ok_or_else(|| crate::dom_gen_error::DomGenError::Members {
          reason: std::format!("`{owner}` has no Rust name"),
        })?;
    let name = std::format!("{rust}Members");
    let owned = closure(area_of(owner));
    let gated: std::vec::Vec<(
      crate::generated_member::GeneratedMember,
      std::collections::BTreeSet<std::string::String>,
    )> = members
      .iter()
      .map(|member| {
        (
          member.clone(),
          member.areas().difference(&owned).cloned().collect(),
        )
      })
      .collect();
    let (path, area) = &places[*owner];
    code
      .items
      .entry(std::string::String::from(*owner))
      .or_default()
      .push_str(&crate::render_member_trait::render_member_trait(
        owner, &name, path, &gated,
      ));
    let module = match (area, path.rsplit_once("::")) {
      (std::option::Option::Some(_), std::option::Option::Some((module, _))) => {
        std::string::String::from(module)
      }
      _ => std::format!(
        "crate::rust::dom::core::{}",
        crate::fold_member_name::fold_member_name(owner)
      ),
    };
    prelude.push((area_of(owner), std::format!("{module}::{name}")));
  }
  for (marker, owners) in &reach {
    let mut by_name: std::collections::BTreeMap<
      &str,
      std::vec::Vec<(&str, &crate::generated_member::GeneratedMember)>,
    > = std::collections::BTreeMap::new();
    for owner in owners {
      for member in kept.get(owner.as_str()).into_iter().flatten() {
        by_name
          .entry(member.rust())
          .or_default()
          .push((owner.as_str(), member));
      }
    }
    let owned = closure(area_of(marker));
    let mut shared = std::vec::Vec::new();
    for (name, providers) in by_name {
      let [(first_owner, first), rest @ ..] = providers.as_slice() else {
        continue;
      };
      if rest.is_empty()
        || surface
          .members
          .iter()
          .any(|hand| hand.rust_name == name && owners.contains(&hand.receiver))
      {
        continue;
      }
      let agreed = rest
        .iter()
        .all(|(_, other)| other.signature() == first.signature() && other.body() == first.body());
      if first_owner != marker && !agreed {
        continue;
      }
      shared.push((
        (*first).clone(),
        providers
          .iter()
          .map(|(owner, _)| std::string::String::from(*owner))
          .collect(),
        first.areas().difference(&owned).cloned().collect(),
      ));
    }
    let text = crate::render_shared_members::render_shared_members(&places[*marker].0, &shared);
    if !text.is_empty() {
      code
        .items
        .entry(std::string::String::from(*marker))
        .or_default()
        .push_str(&text);
    }
  }
  for marker in &surface.markers {
    if let std::option::Option::Some(items) = code.items.remove(&marker.lib) {
      let line = dom
        .interfaces
        .get(&marker.lib)
        .and_then(|interface| interface.lines.first().copied())
        .unwrap_or_default();
      code.hand_files.push((
        crate::fold_member_name::fold_member_name(&marker.lib),
        crate::render_members_doc::render_members_doc(
          &marker.lib,
          &places[&marker.lib].0,
          line,
          crate::assignable_line::assignable_line(&items),
        ) + &items,
      ));
    }
  }
  code.prelude = crate::render_prelude::render_prelude(&prelude);
  std::result::Result::Ok(code)
}

#[cfg(test)]
mod tests {
  const SOURCE: &str = "interface A { fooBar: string; }\ninterface B { foo_bar: string; }\ninterface E { fooBar: string; }\ninterface C extends A, B { }\ninterface D extends A, E { }\ninterface Hand { title: string; }\ninterface Hand { tail: string; }\n";

  #[test]
  fn a_name_is_shared_only_where_its_owners_agree_and_a_hand_member_of_another_dom_name_shadows_it()
  {
    // Test: `C` reaches `A.fooBar` and `B.foo_bar`, both `foo_bar` with one signature but two bodies, and gets no
    // inherent method; `D` reaches `A.fooBar` and `E.fooBar`, which agree, and gets `foo_bar` naming both owners.
    // The hand marker `Hand`, declared on lines 6 and 7, has a hand `title` that reads `heading`: the generated
    // `title` (which reads `title`) is dropped and `tail` kept, in a members file whose doc names line 6.
    // Justification: an inherent method for owners that disagree would print one owner's member for the other's;
    // a generated member under a hand member's name but another DOM member would be shadowed by it; and the doc
    // names where the type is first declared.
    let dom = match crate::parse_declarations::parse_declarations(SOURCE) {
      std::result::Result::Ok(dom) => dom,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    let exclusions = match crate::read_exclusions::read_exclusions("deprecated = \"old\"\n", &dom) {
      std::result::Result::Ok(table) => table,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    let surface = crate::hand_surface::HandSurface {
      markers: std::vec![crate::hand_marker::HandMarker {
        name: std::string::String::from("HandMarker"),
        lib: std::string::String::from("Hand"),
        spelling: crate::hand_spelling::HandSpelling::Absent,
        extends: std::vec::Vec::new(),
        file: std::string::String::from("src/rust/hand.rs"),
      }],
      members: std::vec![crate::hand_member::HandMember {
        owner: std::string::String::from("HandMarker"),
        receiver: std::string::String::from("Hand"),
        rust_name: std::string::String::from("title"),
        dom_name: std::string::String::from("heading"),
        access: crate::hand_access::HandAccess::Read,
        parameters: std::vec::Vec::new(),
        returns: std::option::Option::None,
        file: std::string::String::from("src/rust/hand.rs"),
      }],
      ..crate::hand_surface::HandSurface::default()
    };
    let mut places = std::collections::BTreeMap::new();
    let mut rust_names = std::collections::BTreeMap::new();
    for lib in ["A", "B", "C", "D", "E"] {
      places.insert(
        std::string::String::from(lib),
        (
          std::format!("crate::rust::dom::core::{}::{lib}", lib.to_lowercase()),
          std::option::Option::Some(std::string::String::from("core")),
        ),
      );
      rust_names.insert(
        std::string::String::from(lib),
        std::string::String::from(lib),
      );
    }
    places.insert(
      std::string::String::from("Hand"),
      (
        std::string::String::from("crate::rust::hand::HandMarker"),
        std::option::Option::None,
      ),
    );
    rust_names.insert(
      std::string::String::from("Hand"),
      std::string::String::from("HandMarker"),
    );
    let lines: std::vec::Vec<&str> = SOURCE.lines().collect();
    let code = match super::member_files(
      &dom,
      &lines,
      &exclusions,
      &surface,
      &places,
      &std::collections::BTreeMap::new(),
      &rust_names,
    ) {
      std::result::Result::Ok(code) => code,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    std::assert!(!code.items.contains_key("C"), "{:?}", code.items.get("C"));
    std::assert!(
      code.items["D"].contains(
        "/// Offered by `A` and `E`; this settles which one a method call means.\npub fn foo_bar("
      ),
      "{}",
      code.items["D"]
    );
    let [(file, text)] = code.hand_files.as_slice() else {
      std::panic!("{:?}", code.hand_files)
    };
    std::assert_eq!(file, "hand");
    std::assert!(
      text.starts_with(&crate::render_members_doc::render_members_doc(
        "Hand",
        "crate::rust::hand::HandMarker",
        6,
        crate::assignable_line::assignable_line("crate::rust::assignable::Assignable<")
      )),
      "{text}"
    );
    std::assert!(
      text.contains("fn tail(") && !text.contains("fn title("),
      "{text}"
    );
  }
}
