//! `member_files`: every owner's member trait, the inherent methods for shared names, and the prelude.
//!
//! Every interface with a marker, hand or generated, is an owner: its trait offers the members `owner_members`
//! gives it, minus those a method every value has would shadow (`HandSurface::every_value`), and minus those a hand
//! member of the same Rust name but a different DOM member would shadow on a type both reach. A hand member that is
//! the same DOM member does not refuse it: on the hand marker's own types the hand member answers, and every other
//! subtype gets the generated one.
//!
//! A type reaches its own trait and those of every lib ancestor with a marker. A generated marker extends each in
//! its own file; a hand marker extends its hand edges by hand, and the rest by `Extends` impls generated at the top
//! of its members file, each gated on its ancestor's area. Where two of them offer one name, the type gets an
//! inherent method for it (the owner's ruling "Traits + prelude": the pairs two owners share become inherent methods):
//! its own declaration when it has one, else the one its owners agree on byte for byte. A name a hand member already
//! answers on the type, or one the owners disagree on, gets none.
//!
//! Each member is gated on the areas its types need beyond its owner's features (the owner's area and every area
//! that area turns on). A buildable dictionary's code ends with its builder (`dictionary_builder`), gated the same
//! way.
//!
//! Every marker's constants (`owner_constants`) are one inherent impl (`render_constants`), kept apart from its
//! member code in `MemberCode::constants`; a hand marker's close its members file, whose history then carries the
//! `constant_line`. They need no gate: a constant names only the core's `DomConstant`.
//!
//! Each owner's items are also rendered without the members of the optional and rest arguments, index reads and
//! Promise spelling mechanisms, into `MemberCode::earlier`: its trait from its earlier members
//! (`GeneratedMember::earlier`) and the inherent methods its earlier members settle. They are rendered once more
//! without only the members that name a promise, into `MemberCode::before_promise` (`GeneratedMember::before_promise`).
//! A hand members file's earlier revision lines are derived from the first text, its constants and optional-and-rest
//! lines from the second, and only the lines of the later mechanisms from all of it (the owner's rulings "Earlier lines on
//! earlier text" and "Out of every earlier line").
//!
//! A generated class's statics are the inherent methods of its `Ex<'s, ClassOf<Marker>>` (`class_members`,
//! `render_class_reads`), minus any that a method every value has would collide with. The globals of lib.dom.d.ts are
//! `Block` methods in the file of the interface each is homed at (`global_members`, `render_globals`). Both are gated
//! as members are and kept in `class_and_global_items`, out of `earlier`; a hand marker's members file takes its own
//! after its constants, with the `promise_line` and `global_line` of its items.
//!
//! A generated class whose constructor object declares two or more construct signatures also gets its checked
//! constructor arguments, one function per supplied width (`constructor_selection`, `render_constructors`), each
//! gated as a member is. They are kept in `MemberCode::constructors`, out of every earlier view, so only the full
//! text of the class's file holds them.
//!
//! An event map or tag map among the places is no owner of anything (its keys are string literals, which no member
//! reads), but it is where a target's `ListenTarget` impl points (`listen_target_impl`): a generated marker's impl
//! goes to `MemberCode::targets`, a hand marker's into its members file. The tag maps' `lookup` order
//! (`tag_lookup`) is passed to each owner's members, for the keyed ones. Neither a keyed member nor a
//! `ListenTarget` impl is in `earlier` or `before_promise`, so no earlier line is derived from them.
//!
//! Each owner's items are rendered once more as the mechanisms before arrays left them, into
//! `MemberCode::before_arrays`: without the members that name an array marker or a dictionary only arrays made
//! buildable (`GeneratedMember::before_arrays`, `array_born_dictionaries`), without anything of such a dictionary's
//! own, and with every other builder as it was before arrays (no setter only arrays made mappable). `earlier` and
//! `before_promise` leave the same out, and the class reads and globals are rendered the same way into
//! `MemberCode::class_and_global_before_arrays`. A hand members file's Promise, globals, listen and tag lines are
//! derived from that text, and only the `array_line` from all of it (the arrays extension of the owner's rulings
//! "Earlier lines on earlier text" and "Out of every earlier line").
//!
//! Every view but `items` holds each kept member as the mechanisms before `string | URLPatternInit` generated it
//! (`GeneratedMember::before_url_pattern_input`), in an owner's trait and in the inherent methods its owners share: a
//! member that union opened is left out, and a call it widened is the call it was, so no earlier revision line is
//! derived from what the union added.
//!
//! No member named in `html_sink_members` is kept, of any owner or dictionary, in any view: `MemberName::new` refuses
//! each of those names, so such a member would compile and then always fail (the owner's ruling "Exclude in dom-gen").
//! It is left out as an exclusion is, before the views are rendered, and each owner that lost one is in
//! `MemberCode::sunk`, whose file carries the `sink_member_line`. A static or a global is not filtered here: the one
//! static of a sink name, `Document.parseHTMLUnsafe`, has its own entry, and no global has a sink name.
//!
//! A concrete hand marker (`element_models`: `HTMLVideoElement` today, `Transparent`) ends its members file with its
//! `ContentModel` impl, after everything else and in no earlier view; a generated marker's impl is `area_files`'s, in
//! its own file.
//!
//! Revision History
//! - 2026-11-21T14:33:06Z @AI(typewright-v1 TW-7 (c)-2, on the owner's rulings "Traits + prelude", "Exclude them too" and "Generated pub use file"): NEW.
//! - 2026-11-22T00:32:26Z @AI(typewright-v1 TW-7 (c)-3, the plan's "`Assignable` and `T <: T|null`" mechanism, on the owner's ruling "Re-pin the header"): a hand members file's header carries the `assignable_line` of its items; the test's expected header gains the (c)-3 line by that ruling, and no other expected value changed.
//! - 2026-11-22T01:55:38Z @AI(typewright-v1 TW-7 (c)-4, the hand markers' generated ancestors): every marker reaches all its lib ancestors, and a hand marker's members file opens with its generated `Extends` impls and the (c)-4 revision line, and exists whenever it has either; a test pins the impls.
//! - 2026-11-22T22:19:00Z @AI(typewright-v1 TW-7 (c) FnN, on the owner's rulings "Fn1 through Fn5 now", "Void returns only" and "Map structurally"): a hand members file's header also carries the `function_line` of its items, after the (c)-4 line.
//! - 2026-11-23T00:41:38Z @AI(typewright-v1 TW-7 (c) dictionaries, on the owner's rulings "Read trait" and "Skip unmapped"): the buildable `dictionaries`, a parameter appended LAST, are owners whose members are `dictionary_reads`, and a hand members file that names one carries the `dictionary_line`; the tests pass none.
//! - 2026-11-23T06:38:40Z @AI(typewright-v1 TW-7 (c) dictionaries): the `rust_names` parameter is dropped, so the eight parameters are seven again (clippy's `too_many_arguments`): an owner's trait is named for the last segment of its path, which is its Rust name for a generated marker and a hand one alike; the tests no longer build the map, and no expected value changes.
//! - 2026-11-23T06:54:45Z @AI(typewright-v1 TW-7 (c) dictionaries, piece 2, on the owner's ruling "Plan's builder"): each buildable dictionary's member code ends with its `dictionary_builder`, gated against its own area's closure.
//! - 2026-11-23T14:07:39Z @AI(typewright-v1 TW-7 (c) literal enums, on the owner's ruling "Enum is the marker"): the places that are type aliases are the literal types, and a hand members file that names one carries the `literal_enum_line`.
//! - 2026-11-24T16:05:04Z @AI(typewright-v1 TW-7 (c) constants, on the owner's rulings "Read by name" and "Upper-case it"): every place's constants are rendered into `MemberCode::constants`; a hand marker's close its members file, with the `constant_line`; a test, appended LAST.
//! - 2026-11-25T03:53:57Z @AI(typewright-v1 TW-7 (c) optional and rest arguments and index reads, on the owner's rulings "Given or None", "Stop at first unmapped" and "Earlier lines on earlier text"): each owner's items without those mechanisms' members go to `MemberCode::earlier`, a dictionary's builder included; a hand members file's (c)-3, FnN, dictionaries and literal enums lines are derived from them, and its `trailing_line` from all its items; two tests, appended LAST.
//! - 2026-11-25T16:58:35Z @AI(typewright-v1 TW-7 (c) Promise spelling and `then`, class reads and gated globals, on the owner's rulings "Spell it", "Class handle", "DOM unless shared", "Reads and calls" and "Beside its member"): each generated class's statics (`class_members`) and the globals (`global_members`) are rendered into `class_and_global_items`; a hand members file takes its globals and carries the `promise_line` and `global_line` of its items; their tests, appended LAST.
//! - 2026-11-25T17:47:18Z @AI(typewright-v1 TW-7 (c) Promise spelling and `then`, on the owner's ruling "Out of every earlier line"): each owner's items are also rendered without the members that name a promise into `MemberCode::before_promise`, the owner's trait and the shared names in one loop over the views (`earlier`, `before_promise`; the shared names also `items`), and a dictionary's builder goes to it too; a hand members file's constants and optional-and-rest lines read that text; args' test fixture is `code_of`, parameterized, with no expected value changed; the class reads' test checks both views and its justification names them; the promise members' test, appended LAST.
//! - 2026-11-25T20:09:15Z @AI(typewright-v1 TW-7 (c) EventIn/listen, on the owner's rulings "Two new traits", "Block::listen + ListenTarget", "capture: bool now", "Checked ledger" and "Skip them"): each keyed target's `ListenTarget` impl, in `targets` for a generated marker and in the members file for a hand one, whose header carries the `listen_line`; a test, appended LAST.
//! - 2026-11-25T20:09:15Z @AI(typewright-v1 TW-7 (c) TagKey, on the owner's rulings "`TagIn<M>` + first-wins TagKey", "Checked ledger" and "Required-parameter shapes"): the tag maps' `lookup` order, passed to `owner_members`; a hand members file with a keyed member carries the `tag_line`.
//! - 2026-11-26T14:50:03Z @AI(typewright-v1 TW-7 arrays, on the owner's rulings "Make it NonNull", "New `TsReadonlyArray<T>`" and "Exact element only"): the dictionaries only arrays made buildable (`array_born_dictionaries`) are computed inside, past clippy's seven arguments otherwise; each owner's items, class reads and globals as the mechanisms before arrays left them go to `MemberCode::before_arrays` and `class_and_global_before_arrays`, and `earlier` and `before_promise` leave out what arrays generated too; a hand members file's Promise, globals, listen and tag lines read that text, and it carries the `array_line` of all its items; the existing tests' members name no array and no expected value changed; the arrays test, appended LAST.
//! - 2026-11-27T23:05:48Z @AI(typewright-v1, the arrays ruling name in rustdoc): docs only: `TsReadonlyArray<T>` is in backticks wherever a doc comment names it, as in the ruling name "New `TsReadonlyArray<T>`", since rustdoc reads a bare `<T>` as an unclosed HTML tag and step 5 of verify.sh denies that warning; no other word changed.
//! - 2026-11-27T23:08:51Z @AI(typewright-v1 security landing SEC-9, on the owner's ruling "Exclude in dom-gen"): every member named in `html_sink_members` is left out of `kept`, so of every view, and its owner is recorded in `MemberCode::sunk`; a hand members file whose owner lost one carries the `sink_member_line`, last.
//! - 2026-11-28T22:22:05Z @AI(typewright-v1 TW-7 unions, on the owner's ruling "All of §2, arrays first (Recommended)"): use the array epoch for the earlier member views.
//! - 2026-11-29T03:03:42Z @AI(typewright-v1 TW-7 general unions, on the owner's ruling "Structural name (Recommended)"): date boolean-or-dictionary arguments on hand markers.
//! - 2026-11-29T19:27:07Z @AI(typewright-v1 TW-7 collections, on the owner's ruling "One tree, checked"): derive collection and pre-collection member views.
//! - 2026-11-29T20:12:31Z @AI(typewright-v1 TW-7 overloads, on the owner's ruling "Supplied JS arguments (Recommended)"): reject shadowed overloads and preserve generated history.
//! - 2026-11-29T21:33:36Z @AI(typewright-v1 TW-7 string or URLPatternInit, on the owner's ruling "Structural name (Recommended)"): every view before `items` holds each member's form before that union (`GeneratedMember::before_url_pattern_input`); its test, appended LAST.
//! - 2026-11-29T21:38:41Z @AI(typewright-v1 TW-7 overloads slice 2, on the owner's ruling "Checked args to Block::construct (Recommended)"): each generated class's overloaded constructor, by supplied width, into `MemberCode::constructors`, apart from every earlier view.
//! - 2026-12-03T20:38:38Z @AI(typewright-v1 tour gap G3, on the owner's ruling "Typed content model (Recommended)"): a concrete hand marker (`element_models`) ends its members file with its `ContentModel` impl, out of every earlier view, and the file carries the `content_model_line`, last; its test, appended LAST; this replaces the text door's earlier `PlainTextElement` impl.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-22T16:46:54Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Make it total (Recommended)"): the tests' markers are spelled `Other`, as `Absent` is gone.
//! - 2026-12-28T14:59:17Z @AI(typewright-v1 0.2.0 overlay constructors, on the owner's rulings "Generate single ctors (Recommended)" and "Parameterized only (Recommended)"): the constructors are rendered with whether the class declares exactly one construct signature; the overloaded-constructor test expects `Single`'s constructor.
//! - 2026-12-30T16:02:33Z @AI(typewright-v1 0.2.0 Phase D step (b), .hidden, on the owner's ruling "Generated, with duration (Recommended)"): a hand marker's member file takes `narrowed_write_line` after its node-writer line.

/// The member code for `dom`, given the file's `lines`, the `exclusions`, the hand `surface`, the marker `places`
/// (lib name to path and area, none for a hand marker; a path ends in its marker's Rust name), the areas' direct
/// `dependencies` and the buildable `dictionaries`.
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
  dictionaries: &std::collections::BTreeSet<std::string::String>,
) -> std::result::Result<crate::member_code::MemberCode, crate::dom_gen_error::DomGenError> {
  let lookup = crate::tag_lookup::tag_lookup(dom, lines)?;
  let sinks = crate::html_sink_members::html_sink_members(exclusions);
  let models = crate::element_models::element_models(dom);
  let mut sunk = std::collections::BTreeSet::new();
  let born =
    crate::array_born_dictionaries::array_born_dictionaries(dom, places, dictionaries, false);
  let born_paths: std::vec::Vec<std::string::String> = born
    .iter()
    .filter_map(|name| places.get(name).map(|(path, _)| path.clone()))
    .collect();
  let dictionary_paths: std::vec::Vec<std::string::String> = dictionaries
    .iter()
    .filter_map(|name| places.get(name).map(|(path, _)| path.clone()))
    .collect();
  let literal_paths: std::vec::Vec<std::string::String> = places
    .iter()
    .filter(|(name, _)| dom.type_aliases.contains_key(*name))
    .map(|(_, (path, _))| path.clone())
    .collect();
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
      owners.extend(crate::ancestors::ancestors(dom, marker));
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
  // The exclusions as the mechanisms before the typed content model read them: without `NODE_WRITERS`, which are left
  // out of the full text only.
  let unexcluded = |entry: &&crate::exclusion::Exclusion| {
    !crate::node_writers::NODE_WRITERS.contains(&(entry.owner.as_str(), entry.member.as_str()))
  };
  let earlier_exclusions = crate::exclusion_table::ExclusionTable {
    write: exclusions
      .write
      .iter()
      .filter(unexcluded)
      .cloned()
      .collect(),
    call: exclusions.call.iter().filter(unexcluded).cloned().collect(),
    ..exclusions.clone()
  };
  let mut kept_earlier: std::collections::BTreeMap<
    &str,
    std::vec::Vec<crate::generated_member::GeneratedMember>,
  > = std::collections::BTreeMap::new();
  let mut unwritten = std::collections::BTreeSet::new();
  for owner in places.keys() {
    let mine = receivers.get(owner.as_str()).unwrap_or(&no_receivers);
    let (members, earlier_members) = if dictionaries.contains(owner) {
      let reads = crate::dictionary_reads::dictionary_reads(dom, lines, places, owner);
      (reads.clone(), reads)
    } else {
      (
        crate::owner_members::owner_members(dom, lines, exclusions, places, owner, &lookup)?,
        crate::owner_members::owner_members(
          dom,
          lines,
          &earlier_exclusions,
          places,
          owner,
          &lookup,
        )?,
      )
    };
    let visible = |member: &crate::generated_member::GeneratedMember| {
      !surface.every_value.contains(member.rust())
        && !surface.members.iter().any(|hand| {
          let different = hand.rust_name == member.rust()
            && !(hand.dom_name == member.dom() && hand.access == member.access());
          (different || (member.is_overload() && hand.rust_name == member.rust()))
            && receivers
              .get(hand.receiver.as_str())
              .is_some_and(|theirs| !theirs.is_disjoint(mine))
        })
    };
    if let Some(member) = members.iter().find(|m| m.is_overload() && !visible(m)) {
      return Err(crate::dom_gen_error::DomGenError::Members {
        reason: std::format!("hand member shadows {owner}.{}", member.rust()),
      });
    }
    let members = members.into_iter().filter(visible);
    let (lost, members): (std::vec::Vec<_>, std::vec::Vec<_>) =
      members.partition(|member| sinks.contains(member.dom()));
    if !lost.is_empty() {
      sunk.insert(owner.clone());
    }
    let earlier_members: std::vec::Vec<_> = earlier_members
      .into_iter()
      .filter(visible)
      .filter(|member| !sinks.contains(member.dom()))
      .collect();
    if earlier_members.len() != members.len() {
      unwritten.insert(owner.clone());
    }
    kept.insert(owner.as_str(), members);
    kept_earlier.insert(owner.as_str(), earlier_members);
  }
  // Each owner's members as the mechanisms before `string | URLPatternInit` generated them, for every view but `items`;
  // the node writers the typed content model leaves out are still among them.
  let kept_before: std::collections::BTreeMap<
    &str,
    std::vec::Vec<crate::generated_member::GeneratedMember>,
  > = kept_earlier
    .iter()
    .map(|(owner, members)| {
      (
        *owner,
        members
          .iter()
          .filter_map(crate::generated_member::GeneratedMember::before_url_pattern_input)
          .collect(),
      )
    })
    .collect();
  let mut code = crate::member_code::MemberCode {
    sunk,
    unwritten,
    ..crate::member_code::MemberCode::default()
  };
  let mut prelude = std::vec::Vec::new();
  for (owner, members) in &kept {
    if members.is_empty() {
      continue;
    }
    let (path, area) = &places[*owner];
    let rust = path.rsplit("::").next().unwrap_or_default();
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
    code
      .items
      .entry(std::string::String::from(*owner))
      .or_default()
      .push_str(&crate::render_member_trait::render_member_trait(
        owner, &name, path, &gated, None,
      ));
    let historical: std::vec::Vec<(
      crate::generated_member::GeneratedMember,
      std::collections::BTreeSet<std::string::String>,
    )> = kept_before[*owner]
      .iter()
      .map(|member| {
        (
          member.clone(),
          member.areas().difference(&owned).cloned().collect(),
        )
      })
      .collect();
    for (keep, target, pre_array) in [
      (
        crate::generated_member::GeneratedMember::earlier
          as fn(&crate::generated_member::GeneratedMember) -> bool,
        &mut code.earlier,
        true,
      ),
      (
        crate::generated_member::GeneratedMember::before_promise,
        &mut code.before_promise,
        true,
      ),
      (|_| true, &mut code.before_arrays, true),
      (
        crate::generated_member::GeneratedMember::before_collections,
        &mut code.before_collections,
        false,
      ),
    ] {
      let chosen: std::vec::Vec<(
        crate::generated_member::GeneratedMember,
        std::collections::BTreeSet<std::string::String>,
      )> = historical
        .iter()
        .filter(|(member, _)| keep(member))
        .filter(|(member, _)| {
          !pre_array || (!born.contains(*owner) && member.before_arrays(&born_paths))
        })
        .cloned()
        .collect();
      if !chosen.is_empty() {
        target
          .entry(std::string::String::from(*owner))
          .or_default()
          .push_str(&crate::render_member_trait::render_member_trait(
            owner, &name, path, &chosen, None,
          ));
      }
    }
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
  for (keep, early, target, source) in [
    (
      crate::generated_member::GeneratedMember::earlier
        as fn(&crate::generated_member::GeneratedMember) -> bool,
      true,
      &mut code.earlier,
      &kept_before,
    ),
    (
      crate::generated_member::GeneratedMember::before_promise,
      true,
      &mut code.before_promise,
      &kept_before,
    ),
    (|_| true, true, &mut code.before_arrays, &kept_before),
    (
      crate::generated_member::GeneratedMember::before_collections,
      false,
      &mut code.before_collections,
      &kept_before,
    ),
    (|_| true, false, &mut code.items, &kept),
  ] {
    for (marker, owners) in &reach {
      if early && born.contains(*marker) {
        continue;
      }
      let mut by_name: std::collections::BTreeMap<
        &str,
        std::vec::Vec<(&str, &crate::generated_member::GeneratedMember)>,
      > = std::collections::BTreeMap::new();
      for owner in owners {
        for member in source
          .get(owner.as_str())
          .into_iter()
          .flatten()
          .filter(|member| keep(member))
          .filter(|member| !early || member.before_arrays(&born_paths))
        {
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
        let agreed = agreed || rest.iter().all(|(_, other)| first.same_overload(other));
        if !agreed && providers.iter().any(|(_, m)| m.is_overload()) {
          return Err(crate::dom_gen_error::DomGenError::Members {
            reason: std::format!("inequivalent inherited overloads named {marker}.{name}"),
          });
        }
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
      let text =
        crate::render_shared_members::render_shared_members(&places[*marker].0, &shared, "");
      if !text.is_empty() {
        target
          .entry(std::string::String::from(*marker))
          .or_default()
          .push_str(&text);
      }
    }
  }
  for owner in dictionaries {
    let builder = crate::dictionary_builder::dictionary_builder(
      dom,
      lines,
      places,
      owner,
      &places[owner].0,
      &closure(area_of(owner)),
      std::option::Option::None,
    );
    code
      .items
      .entry(owner.clone())
      .or_default()
      .push_str(&builder);
    code
      .before_collections
      .entry(owner.clone())
      .or_default()
      .push_str(&builder);
    if born.contains(owner) {
      continue;
    }
    // The builder as the mechanisms before arrays left it, for the views they read: no setter only arrays made
    // mappable.
    let builder = crate::dictionary_builder::dictionary_builder(
      dom,
      lines,
      places,
      owner,
      &places[owner].0,
      &closure(area_of(owner)),
      std::option::Option::Some(born_paths.as_slice()),
    );
    code
      .earlier
      .entry(owner.clone())
      .or_default()
      .push_str(&builder);
    code
      .before_promise
      .entry(owner.clone())
      .or_default()
      .push_str(&builder);
    code
      .before_arrays
      .entry(owner.clone())
      .or_default()
      .push_str(&builder);
  }
  for (owner, (path, _)) in places {
    let constants = crate::owner_constants::owner_constants(dom, lines, owner)?;
    if !constants.is_empty() {
      code.constants.insert(
        owner.clone(),
        crate::render_constants::render_constants(path, &constants),
      );
    }
  }
  for (owner, (path, area)) in places {
    if area.is_none() {
      continue;
    }
    let owned = closure(area_of(owner));
    let reads: std::vec::Vec<(
      crate::generated_member::GeneratedMember,
      std::collections::BTreeSet<std::string::String>,
    )> = crate::class_members::class_members(dom, lines, exclusions, places, owner)?
      .into_iter()
      .filter(|member| !surface.every_value.contains(member.rust()))
      .map(|member| {
        let areas = member.areas().difference(&owned).cloned().collect();
        (member, areas)
      })
      .collect();
    let text = crate::render_class_reads::render_class_reads(owner, path, &reads);
    if !text.is_empty() {
      code
        .class_and_global_items
        .entry(owner.clone())
        .or_default()
        .push_str(&text);
    }
    let early: std::vec::Vec<(
      crate::generated_member::GeneratedMember,
      std::collections::BTreeSet<std::string::String>,
    )> = reads
      .into_iter()
      .filter(|(member, _)| member.before_arrays(&born_paths))
      .collect();
    let text = crate::render_class_reads::render_class_reads(owner, path, &early);
    if !text.is_empty() {
      code
        .class_and_global_before_arrays
        .entry(owner.clone())
        .or_default()
        .push_str(&text);
    }
    let made: std::vec::Vec<(
      crate::generated_member::GeneratedMember,
      std::collections::BTreeSet<std::string::String>,
    )> = crate::constructor_selection::constructor_selection(
      dom,
      lines,
      places,
      owner,
      crate::zero_constructors::ZERO_CONSTRUCTORS,
    )?
    .calls
    .into_iter()
    .map(|call| {
      let areas = call.areas().difference(&owned).cloned().collect();
      (call, areas)
    })
    .collect();
    let single = dom
      .constructors
      .get(owner)
      .into_iter()
      .flat_map(|object| object.members.iter())
      .filter(|member| {
        std::matches!(
          member.kind,
          crate::member_kind::MemberKind::Constructor { .. }
        )
      })
      .count()
      == 1;
    let text = crate::render_constructors::render_constructors(owner, path, &made, single);
    if !text.is_empty() {
      code.constructors.insert(owner.clone(), text);
    }
  }
  for (home, members) in
    crate::global_members::global_members(dom, lines, exclusions, places, &surface.block_methods)?
  {
    let owned = closure(area_of(&home));
    let gated: std::vec::Vec<(
      crate::global_member::GlobalMember,
      std::collections::BTreeSet<std::string::String>,
    )> = members
      .into_iter()
      .map(|member| {
        let areas = member.areas().difference(&owned).cloned().collect();
        (member, areas)
      })
      .collect();
    code
      .class_and_global_items
      .entry(home.clone())
      .or_default()
      .push_str(&crate::render_globals::render_globals(&home, &gated));
    let early: std::vec::Vec<(
      crate::global_member::GlobalMember,
      std::collections::BTreeSet<std::string::String>,
    )> = gated
      .into_iter()
      .filter(|(member, _)| member.before_arrays(&born_paths))
      .collect();
    code
      .class_and_global_before_arrays
      .entry(home.clone())
      .or_default()
      .push_str(&crate::render_globals::render_globals(&home, &early));
  }
  // These histories coincide until a class read, global or dictionary first exposes a collection.
  for (owner, text) in code.class_and_global_items.iter().chain(
    dictionaries
      .iter()
      .filter_map(|owner| code.items.get_key_value(owner)),
  ) {
    if !crate::collection_line::collection_line(text, false).is_empty() {
      return Err(crate::dom_gen_error::DomGenError::Members {
        reason: std::format!(
          "collection in class, global or dictionary `{owner}` needs a historical view"
        ),
      });
    }
  }
  code
    .class_and_global_before_collections
    .clone_from(&code.class_and_global_items);
  for (marker, (_, area)) in places {
    if let std::option::Option::Some(text) =
      crate::listen_target_impl::listen_target_impl(dom, places, marker, &closure(area_of(marker)))
    {
      if area.is_some() {
        code.targets.insert(marker.clone(), text);
      } else {
        code
          .items
          .entry(marker.clone())
          .or_default()
          .push_str(&text);
        code
          .before_collections
          .entry(marker.clone())
          .or_default()
          .push_str(&text);
        code
          .before_arrays
          .entry(marker.clone())
          .or_default()
          .push_str(&text);
      }
    }
  }
  for marker in &surface.markers {
    let written: std::collections::BTreeSet<&str> = marker
      .extends
      .iter()
      .filter_map(|rust| hand_lib.get(rust.as_str()).copied())
      .collect();
    let edges: std::string::String = crate::ancestors::ancestors(dom, &marker.lib)
      .iter()
      .filter(|ancestor| places.contains_key(*ancestor) && !written.contains(ancestor.as_str()))
      .map(|ancestor| {
        let areas = [area_of(ancestor)]
          .into_iter()
          .filter(|area| *area != core)
          .collect();
        std::format!(
          "\n{}impl crate::rust::extends::Extends<{}> for {} {{}}\n",
          crate::render_cfg::render_cfg(&areas),
          places[ancestor].0,
          places[&marker.lib].0
        )
      })
      .collect();
    let edges_line = if edges.is_empty() {
      ""
    } else {
      "//! - 2026-11-22T01:55:38Z @AI(typewright-v1 TW-7 (c)-4, the hand markers' generated ancestors): the `Extends` impls to its lib ancestors with generated markers, generated.\n"
    };
    let constants = code.constants.remove(&marker.lib).unwrap_or_default();
    let earlier =
      edges.clone() + &code.earlier.remove(&marker.lib).unwrap_or_default() + &constants;
    let prior =
      edges.clone() + &code.before_promise.remove(&marker.lib).unwrap_or_default() + &constants;
    let items = edges.clone()
      + &code.items.remove(&marker.lib).unwrap_or_default()
      + &constants
      + &code
        .class_and_global_items
        .remove(&marker.lib)
        .unwrap_or_default();
    let before_collections = edges.clone()
      + &code
        .before_collections
        .remove(&marker.lib)
        .unwrap_or_default()
      + &constants
      + &code
        .class_and_global_before_collections
        .remove(&marker.lib)
        .unwrap_or_default();
    let early = edges
      + &code.before_arrays.remove(&marker.lib).unwrap_or_default()
      + &constants
      + &code
        .class_and_global_before_arrays
        .remove(&marker.lib)
        .unwrap_or_default();
    if !items.is_empty() {
      let line = dom
        .interfaces
        .get(&marker.lib)
        .and_then(|interface| interface.lines.first().copied())
        .unwrap_or_default();
      // Every line but the arrays line reads the items as the mechanisms before arrays left them, and the file holds
      // them all (the arrays extension of the owner's rulings "Earlier lines on earlier text" and "Out of every earlier
      // line").
      let (items, all) = (early, items);
      // The typed content model closes the file, in no earlier view.
      let all = match models.get(&marker.lib) {
        std::option::Option::Some(model) => {
          all + &crate::content_model_impl::content_model_impl(&places[&marker.lib].0, *model)
        }
        std::option::Option::None => all,
      };
      code.hand_files.push((
        crate::fold_member_name::fold_member_name(&marker.lib),
        crate::render_members_doc::render_members_doc(
          &marker.lib,
          &places[&marker.lib].0,
          line,
          &(std::string::String::from(crate::assignable_line::assignable_line(&earlier))
            + edges_line
            + crate::function_line::function_line(&earlier)
            + crate::dictionary_line::dictionary_line(&earlier, &dictionary_paths)
            + crate::literal_enum_line::literal_enum_line(&earlier, &literal_paths, false)
            + crate::constant_line::constant_line(&prior)
            + crate::trailing_line::trailing_line(&prior)
            + crate::promise_line::promise_line(&items)
            + crate::global_line::global_line(&items)
            + crate::listen_line::listen_line(&items)
            + crate::tag_line::tag_line(&items)
            + crate::array_line::array_line(&before_collections, &born_paths, false)
            + crate::sink_member_line::sink_member_line(code.sunk.contains(&marker.lib))),
        )
        .trim_end()
        .to_owned()
          + "\n"
          + crate::named_union_line::named_union_line(&before_collections)
          + crate::collection_line::collection_line(&all, false)
          + crate::overload_line::overload_line(&all, false)
          + crate::content_model_line::content_model_line(&all)
          + crate::node_writer_line::node_writer_line(code.unwritten.contains(&marker.lib))
          + crate::narrowed_write_line::narrowed_write_line(&all)
          + "\n"
          + &all,
      ));
    }
  }
  for name in crate::generic_marker_names::generic_marker_names(dom) {
    let module = crate::fold_member_name::fold_member_name(&name);
    let rust = crate::fold_type_name::fold_type_name(&name);
    prelude.push((
      core.clone(),
      std::format!("crate::rust::dom::core::{module}::{rust}Members"),
    ));
  }
  code.prelude = crate::render_prelude::render_prelude(&prelude);
  if kept.values().any(|members| {
    !members.is_empty()
      && members
        .iter()
        .all(crate::generated_member::GeneratedMember::is_overload)
  }) {
    code.prelude = code.prelude.replacen(
      "\n\n#[cfg",
      &std::format!("\n{}\n#[cfg", crate::overload_line::overload_line("", true)),
      1,
    );
  }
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
        spelling: crate::hand_spelling::HandSpelling::Other,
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
    for lib in ["A", "B", "C", "D", "E"] {
      places.insert(
        std::string::String::from(lib),
        (
          std::format!("crate::rust::dom::core::{}::{lib}", lib.to_lowercase()),
          std::option::Option::Some(std::string::String::from("core")),
        ),
      );
    }
    places.insert(
      std::string::String::from("Hand"),
      (
        std::string::String::from("crate::rust::hand::HandMarker"),
        std::option::Option::None,
      ),
    );
    let lines: std::vec::Vec<&str> = SOURCE.lines().collect();
    let code = match super::member_files(
      &dom,
      &lines,
      &exclusions,
      &surface,
      &places,
      &std::collections::BTreeMap::new(),
      &std::collections::BTreeSet::new(),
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

  const ANCESTRY: &str = "interface Base { }\ninterface Far { }\ninterface Bare { }\ninterface Mid extends Base { }\ninterface Leaf extends Mid, Far, Unplaced { }\n";

  #[test]
  fn a_hand_marker_extends_each_placed_ancestor_it_does_not_extend_by_hand_gated_on_its_area() {
    // Test: the hand `Leaf`, which extends the hand `Mid` by hand, gets a members file opening with the (c)-4 line
    // and `Extends` impls to `Far` (gated on `dom-html`) and to `Base` (core, so ungated), and none to `Mid` or to
    // `Unplaced`, which has no marker. The hand `Mid`, with no members, still gets a file for its `Base` impl; the
    // hand `Bare`, with neither members nor ancestors, gets none.
    // Justification: a hand type must reach every generated ancestor's trait, as a generated one does; an impl it
    // already writes by hand would conflict (E0119), one to a name with no marker names no type, and one to a type
    // outside core must compile only with that area on.
    let dom = match crate::parse_declarations::parse_declarations(ANCESTRY) {
      std::result::Result::Ok(dom) => dom,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    let exclusions = match crate::read_exclusions::read_exclusions("deprecated = \"old\"\n", &dom) {
      std::result::Result::Ok(table) => table,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    let hand = |lib: &str, extends: &[&str]| crate::hand_marker::HandMarker {
      name: std::format!("{lib}Marker"),
      lib: std::string::String::from(lib),
      spelling: crate::hand_spelling::HandSpelling::Other,
      extends: extends
        .iter()
        .map(|rust| std::string::String::from(*rust))
        .collect(),
      file: std::format!("src/rust/{}.rs", lib.to_lowercase()),
    };
    let surface = crate::hand_surface::HandSurface {
      markers: std::vec![
        hand("Mid", &[]),
        hand("Leaf", &["MidMarker"]),
        hand("Bare", &[])
      ],
      ..crate::hand_surface::HandSurface::default()
    };
    let mut places = std::collections::BTreeMap::new();
    for (lib, path, area) in [
      (
        "Base",
        "crate::rust::dom::core::base::Base",
        std::option::Option::Some("core"),
      ),
      (
        "Far",
        "crate::rust::dom::html::far::Far",
        std::option::Option::Some("html"),
      ),
      (
        "Mid",
        "crate::rust::mid::MidMarker",
        std::option::Option::None,
      ),
      (
        "Leaf",
        "crate::rust::leaf::LeafMarker",
        std::option::Option::None,
      ),
      (
        "Bare",
        "crate::rust::bare::BareMarker",
        std::option::Option::None,
      ),
    ] {
      places.insert(
        std::string::String::from(lib),
        (
          std::string::String::from(path),
          area.map(std::string::String::from),
        ),
      );
    }
    let lines: std::vec::Vec<&str> = ANCESTRY.lines().collect();
    let code = match super::member_files(
      &dom,
      &lines,
      &exclusions,
      &surface,
      &places,
      &std::collections::BTreeMap::new(),
      &std::collections::BTreeSet::new(),
    ) {
      std::result::Result::Ok(code) => code,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    let edges_line = "//! - 2026-11-22T01:55:38Z @AI(typewright-v1 TW-7 (c)-4, the hand markers' generated ancestors): the `Extends` impls to its lib ancestors with generated markers, generated.\n";
    std::assert_eq!(
      code.hand_files,
      std::vec![
        (
          std::string::String::from("mid"),
          crate::render_members_doc::render_members_doc(
            "Mid",
            "crate::rust::mid::MidMarker",
            4,
            edges_line
          ) + "\nimpl crate::rust::extends::Extends<crate::rust::dom::core::base::Base> for crate::rust::mid::MidMarker {}\n"
        ),
        (
          std::string::String::from("leaf"),
          crate::render_members_doc::render_members_doc(
            "Leaf",
            "crate::rust::leaf::LeafMarker",
            5,
            edges_line
          ) + "\n#[cfg(feature = \"dom-html\")]\nimpl crate::rust::extends::Extends<crate::rust::dom::html::far::Far> for crate::rust::leaf::LeafMarker {}\n\nimpl crate::rust::extends::Extends<crate::rust::dom::core::base::Base> for crate::rust::leaf::LeafMarker {}\n"
        ),
      ]
    );
  }

  const CONSTANTS: &str = "interface Node {\n    readonly ELEMENT_NODE: 1;\n}\ndeclare var Node: {\n    readonly ELEMENT_NODE: 1;\n};\ninterface Ext {\n    readonly ONLY: 0x1;\n}\ninterface Plain {\n    readonly id: string;\n}\ninterface Hand {\n    readonly AT_TARGET: 2;\n}\ndeclare var Hand: {\n    readonly AT_TARGET: 2;\n};\n";

  #[test]
  fn a_markers_constants_are_kept_apart_from_its_members_and_a_hand_markers_close_its_members_file()
  {
    // Test: the generated `Node` (with a class) and `Ext` (classless) each get the impl of their constants in
    // `constants`, and neither gets member items, since neither has a member; `Plain`, with a member and no
    // constant, gets items and no constants. The hand `Hand`'s constant is not left in `constants`: it closes the
    // hand members file (declared on line 13, the constant on line 14), whose history carries the constants line.
    // Justification: a marker file's member-trait history line is keyed on its member items, so constants among them
    // would give 24 lib.dom markers a line for an edit they never had; and a hand marker has no generated marker
    // file, so its constants must land in the file dom-gen does write for it, or they would not exist.
    let dom = match crate::parse_declarations::parse_declarations(CONSTANTS) {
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
        spelling: crate::hand_spelling::HandSpelling::Other,
        extends: std::vec::Vec::new(),
        file: std::string::String::from("src/rust/hand.rs"),
      }],
      ..crate::hand_surface::HandSurface::default()
    };
    let mut places = std::collections::BTreeMap::new();
    for (lib, path, area) in [
      (
        "Node",
        "crate::rust::dom::core::node::Node",
        std::option::Option::Some("core"),
      ),
      (
        "Ext",
        "crate::rust::dom::webgl::ext::Ext",
        std::option::Option::Some("webgl"),
      ),
      (
        "Plain",
        "crate::rust::dom::core::plain::Plain",
        std::option::Option::Some("core"),
      ),
      (
        "Hand",
        "crate::rust::hand::HandMarker",
        std::option::Option::None,
      ),
    ] {
      places.insert(
        std::string::String::from(lib),
        (
          std::string::String::from(path),
          area.map(std::string::String::from),
        ),
      );
    }
    let lines: std::vec::Vec<&str> = CONSTANTS.lines().collect();
    let code = match super::member_files(
      &dom,
      &lines,
      &exclusions,
      &surface,
      &places,
      &std::collections::BTreeMap::new(),
      &std::collections::BTreeSet::new(),
    ) {
      std::result::Result::Ok(code) => code,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    let constant =
      |name: &str, value: &str, line: u32| crate::generated_constant::GeneratedConstant {
        rust: std::string::String::from(name),
        dom: std::string::String::from(name),
        value: std::string::String::from(value),
        line,
      };
    std::assert_eq!(
      code.constants,
      [
        (
          "Ext",
          crate::render_constants::render_constants(
            "crate::rust::dom::webgl::ext::Ext",
            &[constant("ONLY", "0x1", 8)]
          )
        ),
        (
          "Node",
          crate::render_constants::render_constants(
            "crate::rust::dom::core::node::Node",
            &[constant("ELEMENT_NODE", "1", 2)]
          )
        ),
      ]
      .into_iter()
      .map(|(lib, text)| (std::string::String::from(lib), text))
      .collect()
    );
    std::assert!(
      !code.items.contains_key("Node") && !code.items.contains_key("Ext"),
      "{:?}",
      code.items.keys()
    );
    std::assert!(code.items.contains_key("Plain"), "{:?}", code.items.keys());
    std::assert_eq!(
      code.hand_files,
      std::vec![(
        std::string::String::from("hand"),
        crate::render_members_doc::render_members_doc(
          "Hand",
          "crate::rust::hand::HandMarker",
          13,
          crate::constant_line::constant_line("crate::rust::dom_constant::DomConstant<")
        ) + &crate::render_constants::render_constants(
          "crate::rust::hand::HandMarker",
          &[constant("AT_TARGET", "2", 14)]
        )
      )]
    );
  }

  const EARLIER: &str = "interface Opts { quick?: boolean; }\ndeclare var d: D;\ninterface Probe { readonly id: string; focus(options?: Opts): void; [index: number]: string; }\ninterface Fresh { scroll(x?: number): void; }\ninterface One { readonly size: number; go(x?: number): void; }\ninterface Two { readonly size: number; go(x?: number): void; }\ninterface Both extends One, Two { }\ninterface Hand { readonly title: string; pick(token: string, callback: (value: string) => void, options?: Opts): void; }\n";

  fn earlier_code() -> crate::member_code::MemberCode {
    code_of(
      EARLIER,
      &["Opts", "Probe", "Fresh", "One", "Two", "Both"],
      &["Opts"],
    )
  }

  fn code_of(source: &str, libs: &[&str], dictionaries: &[&str]) -> crate::member_code::MemberCode {
    let dom = match crate::parse_declarations::parse_declarations(source) {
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
        spelling: crate::hand_spelling::HandSpelling::Other,
        extends: std::vec::Vec::new(),
        file: std::string::String::from("src/rust/hand.rs"),
      }],
      ..crate::hand_surface::HandSurface::default()
    };
    let mut places = std::collections::BTreeMap::new();
    for &lib in libs {
      places.insert(
        std::string::String::from(lib),
        (
          std::format!(
            "crate::rust::dom::core::{}::{lib}",
            crate::fold_member_name::fold_member_name(lib)
          ),
          std::option::Option::Some(std::string::String::from("core")),
        ),
      );
    }
    places.insert(
      std::string::String::from("Hand"),
      (
        std::string::String::from("crate::rust::hand::HandMarker"),
        std::option::Option::None,
      ),
    );
    let lines: std::vec::Vec<&str> = source.lines().collect();
    match super::member_files(
      &dom,
      &lines,
      &exclusions,
      &surface,
      &places,
      &std::collections::BTreeMap::new(),
      &dictionaries
        .iter()
        .map(|lib| std::string::String::from(*lib))
        .collect(),
    ) {
      std::result::Result::Ok(code) => code,
      std::result::Result::Err(error) => std::panic!("{error}"),
    }
  }

  #[test]
  fn an_owners_earlier_items_leave_out_its_trailing_calls_and_index_read() {
    // Test: `Probe`'s items hold `id`, `focus` (an optional argument) and `index`, and its earlier items `id` alone;
    // `Fresh`, whose one call takes an optional argument, has items and no earlier items; `Both` gets the inherent
    // `size` and `go` that `One` and `Two` share in its items, and only `size` in its earlier items, since neither
    // `go` is earlier; and the dictionary `Opts`'s earlier items are its items, its reads and its builder.
    // Justification: a file's earlier revision lines are derived from its earlier items (the owner's ruling "Earlier
    // lines on earlier text"), so a member this mechanism added that stayed in them would stamp a line its mechanism
    // never earned, and a marker with no earlier member must not claim the (c)-2 members line.
    let code = earlier_code();
    let probe = code.items.get("Probe").cloned().unwrap_or_default();
    std::assert!(
      probe.contains("fn id(") && probe.contains("fn focus<") && probe.contains("fn index("),
      "{probe}"
    );
    let earlier = code.earlier.get("Probe").cloned().unwrap_or_default();
    std::assert!(
      earlier.contains("fn id(") && !earlier.contains("fn focus") && !earlier.contains("fn index("),
      "{earlier}"
    );
    std::assert!(
      code.items.contains_key("Fresh") && !code.earlier.contains_key("Fresh"),
      "{:?}",
      code.earlier.keys()
    );
    let both = code.items.get("Both").cloned().unwrap_or_default();
    std::assert!(
      both.contains("pub fn size(") && both.contains("pub fn go<"),
      "{both}"
    );
    let both = code.earlier.get("Both").cloned().unwrap_or_default();
    std::assert!(
      both.contains("pub fn size(") && !both.contains("fn go"),
      "{both}"
    );
    std::assert_eq!(code.earlier.get("Opts"), code.items.get("Opts"));
  }

  #[test]
  fn a_hand_members_files_earlier_lines_come_from_its_earlier_items() {
    // Test: the hand `Hand` (line 8) has the earlier read `title` and `pick`, which takes a `string` (`Assignable`),
    // a callback (`Fn1`) and the optional dictionary `Opts`. Its members file names all three, yet its history is
    // the optional and rest arguments line alone: no (c)-3, FnN or dictionaries line, since its earlier items name
    // none of them.
    // Justification: those mechanisms never changed this file; a line derived from all its items would claim an edit
    // they never made (the owner's ruling "Earlier lines on earlier text").
    let code = earlier_code();
    let [(file, text)] = code.hand_files.as_slice() else {
      std::panic!("{:?}", code.hand_files)
    };
    std::assert_eq!(file, "hand");
    std::assert!(
      text.starts_with(&crate::render_members_doc::render_members_doc(
        "Hand",
        "crate::rust::hand::HandMarker",
        8,
        crate::trailing_line::trailing_line("self.call_trailing(")
      )),
      "{text}"
    );
    std::assert!(
      [
        "fn pick<",
        "crate::rust::assignable::Assignable<",
        "crate::rust::fn1::Fn1<",
        "crate::rust::dom::core::opts::Opts",
      ]
      .iter()
      .all(|named| text.contains(named)),
      "{text}"
    );
    std::assert!(!text.contains("TW-7 (c) dictionaries"), "{text}");
  }

  const STATICS: &str = "interface Probe { a: string; }\ninterface Node { a: string; }\ndeclare var Probe: {\n    prototype: Probe;\n    new(): Probe;\n    readonly label: string;\n    near(): Node;\n};\ninterface Hand { a: string; }\ndeclare var Hand: {\n    prototype: Hand;\n    readonly label: string;\n};\ninterface Window { readonly innerWidth: number; readonly probe: Probe; }\ndeclare var innerWidth: number;\ndeclare var probe: Probe;\n";

  #[test]
  fn a_classs_statics_and_the_globals_are_kept_apart_from_member_code_and_gated_as_members_are() {
    // Test: the generated `Probe` (area `html`) gets its class reads `label` (line 6) and `near()` (line 7, gated on
    // `dom-svg`, where its `Node` is) in `class_and_global_items`, and nothing naming `ClassOf` in `items`, `earlier`
    // or `before_promise`; the hand `Hand`'s static `label` is generated nowhere; `Window` gets the globals
    // `innerWidth` (line 15) and `probe` (line 16, gated on `dom-html`).
    // Justification: a file's (c)-2 and earlier lines are derived from `earlier`, its constants and optional-and-rest
    // lines from `before_promise`, and whether it has a member trait from `items`, so a class read or a global kept in
    // any of them would stamp a line on a file those mechanisms never changed; a member naming a type outside its
    // home's areas must compile only with that area on; and a hand class's `ClassOf` has no generated home.
    let dom = match crate::parse_declarations::parse_declarations(STATICS) {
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
        spelling: crate::hand_spelling::HandSpelling::Other,
        extends: std::vec::Vec::new(),
        file: std::string::String::from("src/rust/hand.rs"),
      }],
      ..crate::hand_surface::HandSurface::default()
    };
    let places: std::collections::BTreeMap<
      std::string::String,
      (
        std::string::String,
        std::option::Option<std::string::String>,
      ),
    > = [
      (
        "Probe",
        "crate::rust::dom::html::probe::Probe",
        std::option::Option::Some("html"),
      ),
      (
        "Node",
        "crate::rust::dom::svg::node::Node",
        std::option::Option::Some("svg"),
      ),
      (
        "Hand",
        "crate::rust::hand::HandMarker",
        std::option::Option::None,
      ),
      (
        "Window",
        "crate::rust::dom::window::Window",
        std::option::Option::Some("window"),
      ),
    ]
    .into_iter()
    .map(|(lib, path, area)| {
      (
        std::string::String::from(lib),
        (
          std::string::String::from(path),
          area.map(std::string::String::from),
        ),
      )
    })
    .collect();
    let lines: std::vec::Vec<&str> = STATICS.lines().collect();
    let code = match super::member_files(
      &dom,
      &lines,
      &exclusions,
      &surface,
      &places,
      &std::collections::BTreeMap::new(),
      &std::collections::BTreeSet::new(),
    ) {
      std::result::Result::Ok(code) => code,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    let ty = |rust: &str, areas: &[&str]| crate::mapped_type::MappedType {
      rust: std::string::String::from(rust),
      areas: areas
        .iter()
        .map(|area| std::string::String::from(*area))
        .collect(),
      nullable: false,
    };
    let svg: std::collections::BTreeSet<std::string::String> =
      std::iter::once(std::string::String::from("svg")).collect();
    let html: std::collections::BTreeSet<std::string::String> =
      std::iter::once(std::string::String::from("html")).collect();
    let reads = crate::render_class_reads::render_class_reads(
      "Probe",
      "crate::rust::dom::html::probe::Probe",
      &[
        (
          crate::generated_member::GeneratedMember::Read {
            rust: std::string::String::from("label"),
            dom: std::string::String::from("label"),
            ty: ty("crate::rust::ts_string::TsString", &[]),
            line: 6,
          },
          std::collections::BTreeSet::new(),
        ),
        (
          crate::generated_member::GeneratedMember::Call {
            rust: std::string::String::from("near"),
            dom: std::string::String::from("near"),
            parameters: std::vec::Vec::new(),
            returns: ty("crate::rust::dom::svg::node::Node", &["svg"]),
            line: 7,
            trailing: crate::trailing::Trailing::default(),
          },
          svg,
        ),
      ],
    );
    std::assert_eq!(
      code
        .class_and_global_items
        .get("Probe")
        .map(std::string::String::as_str),
      std::option::Option::Some(reads.as_str())
    );
    std::assert!(
      code
        .items
        .get("Probe")
        .is_some_and(|items| !items.contains("ClassOf")),
      "{:?}",
      code.items.get("Probe")
    );
    for view in [&code.earlier, &code.before_promise] {
      std::assert!(
        view
          .get("Probe")
          .is_some_and(|items| !items.contains("ClassOf")),
        "{:?}",
        view.get("Probe")
      );
    }
    std::assert!(!code.class_and_global_items.contains_key("Hand"));
    std::assert!(
      code
        .hand_files
        .iter()
        .all(|(_, text)| !text.contains("ClassOf"))
    );
    let globals = crate::render_globals::render_globals(
      "Window",
      &[
        (
          crate::global_member::GlobalMember::Read {
            rust: std::string::String::from("inner_width"),
            dom: std::string::String::from("innerWidth"),
            ty: ty("crate::rust::ts_number::TsNumber", &[]),
            line: 15,
            everywhere: false,
          },
          std::collections::BTreeSet::new(),
        ),
        (
          crate::global_member::GlobalMember::Read {
            rust: std::string::String::from("probe"),
            dom: std::string::String::from("probe"),
            ty: ty("crate::rust::dom::html::probe::Probe", &["html"]),
            line: 16,
            everywhere: false,
          },
          html,
        ),
      ],
    );
    std::assert_eq!(
      code
        .class_and_global_items
        .get("Window")
        .map(std::string::String::as_str),
      std::option::Option::Some(globals.as_str())
    );
  }

  const HAND_GLOBAL: &str = "interface EventTarget {\n    dispatchEvent(event: Event): boolean;\n}\ninterface Event { a: string; }\ninterface Window extends EventTarget { }\ndeclare function dispatchEvent(event: Event): boolean;\n";

  #[test]
  fn a_hand_markers_members_file_takes_the_globals_it_declares_with_the_globals_line() {
    // Test: `dispatchEvent`, homed at the hand `EventTarget`, lands in `EventTarget`'s members file, which opens with
    // the `assignable_line` and the `global_line` and holds the global's call; nothing is left in
    // `class_and_global_items` for it.
    // Justification: a hand marker has no generated file, so its globals reach the build only through its members
    // file, and that file's history must say the globals mechanism altered it.
    let dom = match crate::parse_declarations::parse_declarations(HAND_GLOBAL) {
      std::result::Result::Ok(dom) => dom,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    let exclusions = match crate::read_exclusions::read_exclusions("deprecated = \"old\"\n", &dom) {
      std::result::Result::Ok(table) => table,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    let hand = |name: &str, file: &str| crate::hand_marker::HandMarker {
      name: std::string::String::from(name),
      lib: std::string::String::from(name),
      spelling: crate::hand_spelling::HandSpelling::Other,
      extends: std::vec::Vec::new(),
      file: std::string::String::from(file),
    };
    let surface = crate::hand_surface::HandSurface {
      markers: std::vec![
        hand("EventTarget", "src/rust/event_target.rs"),
        hand("Event", "src/rust/event.rs")
      ],
      ..crate::hand_surface::HandSurface::default()
    };
    let places: std::collections::BTreeMap<
      std::string::String,
      (
        std::string::String,
        std::option::Option<std::string::String>,
      ),
    > = [
      (
        "EventTarget",
        "crate::rust::event_target::EventTarget",
        std::option::Option::None,
      ),
      (
        "Event",
        "crate::rust::event::Event",
        std::option::Option::None,
      ),
      (
        "Window",
        "crate::rust::dom::window::Window",
        std::option::Option::Some("window"),
      ),
    ]
    .into_iter()
    .map(|(lib, path, area)| {
      (
        std::string::String::from(lib),
        (
          std::string::String::from(path),
          area.map(std::string::String::from),
        ),
      )
    })
    .collect();
    let lines: std::vec::Vec<&str> = HAND_GLOBAL.lines().collect();
    let code = match super::member_files(
      &dom,
      &lines,
      &exclusions,
      &surface,
      &places,
      &std::collections::BTreeMap::new(),
      &std::collections::BTreeSet::new(),
    ) {
      std::result::Result::Ok(code) => code,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    let std::option::Option::Some((_, text)) = code
      .hand_files
      .iter()
      .find(|(file, _)| file == "event_target")
    else {
      std::panic!("{:?}", code.hand_files)
    };
    std::assert!(
      text.starts_with(&crate::render_members_doc::render_members_doc(
        "EventTarget",
        "crate::rust::event_target::EventTarget",
        1,
        &(std::string::String::from(crate::assignable_line::assignable_line(
          "crate::rust::assignable::Assignable<"
        )) + crate::global_line::global_line("crate::rust::block::Block<'s, 'b, R, At> {"))
      )),
      "{text}"
    );
    std::assert!(
      text.contains(
        "self.global_call(\"dispatchEvent\", std::vec![event.expr().clone()], event.refs())"
      ),
      "{text}"
    );
    std::assert!(!code.class_and_global_items.contains_key("EventTarget"));
  }

  const PROMISED: &str = "interface Opts { quick?: boolean; }\ninterface Probe { readonly id: string; ready(): Promise<void>; }\ninterface Waiting { load(x?: number): Promise<void>; }\ninterface Fresh { scroll(x?: number): void; }\ninterface One { readonly size: number; done(x?: number): Promise<void>; }\ninterface Two { readonly size: number; done(x?: number): Promise<void>; }\ninterface Both extends One, Two { }\ninterface Hand { take(x?: number): Promise<void>; }\n";

  #[test]
  fn a_member_that_names_a_promise_is_in_the_items_and_in_neither_earlier_view() {
    // Test: `Probe`'s items hold `id` and `ready` (a promise), and both its `earlier` and its `before_promise` hold
    // `id` alone; `Waiting`, whose one call returns a promise and takes an optional argument, has items and neither
    // view; `Fresh`, whose one call takes an optional argument, has a `before_promise` entry and no `earlier` one;
    // `Both`'s inherent `size` and `done` are in its items, and only `size` in either view; and the hand `Hand`, whose
    // one call returns a promise and takes an optional argument, has a members file whose history is the promise
    // line alone (line 8), with no optional-and-rest line; the dictionary `Opts`'s `before_promise` entry is its
    // items, its reads and its builder.
    // Justification: the earlier lines are derived from `earlier`, and the constants and optional-and-rest lines
    // from `before_promise`, so a member that names a promise kept in either would stamp a line on a file those
    // mechanisms never changed (the owner's ruling "Out of every earlier line"); and a call that takes an optional
    // argument but names no promise must still count for the optional-and-rest line.
    let code = code_of(
      PROMISED,
      &["Opts", "Probe", "Waiting", "Fresh", "One", "Two", "Both"],
      &["Opts"],
    );
    let probe = code.items.get("Probe").cloned().unwrap_or_default();
    std::assert!(
      probe.contains("fn id(") && probe.contains("fn ready("),
      "{probe}"
    );
    for view in [&code.earlier, &code.before_promise] {
      let probe = view.get("Probe").cloned().unwrap_or_default();
      std::assert!(
        probe.contains("fn id(") && !probe.contains("fn ready("),
        "{probe}"
      );
      std::assert!(!view.contains_key("Waiting"), "{:?}", view.keys());
      let both = view.get("Both").cloned().unwrap_or_default();
      std::assert!(
        both.contains("pub fn size(") && !both.contains("fn done"),
        "{both}"
      );
    }
    std::assert!(code.items.contains_key("Waiting"));
    std::assert!(
      code.before_promise.contains_key("Fresh") && !code.earlier.contains_key("Fresh"),
      "{:?}",
      code.before_promise.keys()
    );
    let both = code.items.get("Both").cloned().unwrap_or_default();
    std::assert!(
      both.contains("pub fn size(") && both.contains("pub fn done<"),
      "{both}"
    );
    let [(file, text)] = code.hand_files.as_slice() else {
      std::panic!("{:?}", code.hand_files)
    };
    std::assert_eq!(file, "hand");
    std::assert!(
      text.starts_with(&crate::render_members_doc::render_members_doc(
        "Hand",
        "crate::rust::hand::HandMarker",
        8,
        crate::promise_line::promise_line("crate::rust::promise::Promise<")
      )),
      "{text}"
    );
    std::assert!(text.contains("fn take<"), "{text}");
    std::assert_eq!(code.before_promise.get("Opts"), code.items.get("Opts"));
  }

  #[test]
  fn a_keyed_target_gets_its_listen_target_impl_apart_from_its_members_and_a_hand_one_in_its_file()
  {
    // Test: with the event map `TMap` placed in core, the generated `T`, keyed by it, gets its `ListenTarget` impl in
    // `targets` and not among its items (which hold its member trait for `id`); the hand `H`, keyed by it too and with
    // no members, gets a members file of the impl alone, whose header carries the EventIn/listen line; `TMap` itself
    // has no items.
    // Justification: a generated marker's impl counted as member code would document a member trait it lacks; a hand
    // marker has no generated file but its members file to hold the impl; and a map is no owner.
    let source = "interface TMap { \"a\": T; }\ninterface T { addEventListener<K extends keyof TMap>(type: K): void; id: string; }\ninterface H { addEventListener<K extends keyof TMap>(type: K): void; }\n";
    let dom = match crate::parse_declarations::parse_declarations(source) {
      std::result::Result::Ok(dom) => dom,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    let exclusions = match crate::read_exclusions::read_exclusions("deprecated = \"old\"\n", &dom) {
      std::result::Result::Ok(table) => table,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    let surface = crate::hand_surface::HandSurface {
      markers: std::vec![crate::hand_marker::HandMarker {
        name: std::string::String::from("HMarker"),
        lib: std::string::String::from("H"),
        spelling: crate::hand_spelling::HandSpelling::Other,
        extends: std::vec::Vec::new(),
        file: std::string::String::from("src/rust/h.rs"),
      }],
      ..crate::hand_surface::HandSurface::default()
    };
    let s = std::string::String::from;
    let places = [
      (
        s("TMap"),
        (
          s("crate::rust::dom::core::t_map::TMap"),
          std::option::Option::Some(s("core")),
        ),
      ),
      (
        s("T"),
        (
          s("crate::rust::dom::core::t::T"),
          std::option::Option::Some(s("core")),
        ),
      ),
      (
        s("H"),
        (s("crate::rust::h::HMarker"), std::option::Option::None),
      ),
    ]
    .into_iter()
    .collect();
    let lines: std::vec::Vec<&str> = source.lines().collect();
    let code = match super::member_files(
      &dom,
      &lines,
      &exclusions,
      &surface,
      &places,
      &std::collections::BTreeMap::new(),
      &std::collections::BTreeSet::new(),
    ) {
      std::result::Result::Ok(code) => code,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    std::assert!(
      !code.items.contains_key("TMap"),
      "{:?}",
      code.items.get("TMap")
    );
    std::assert_eq!(
      code.targets.get("T").map(std::string::String::as_str),
      std::option::Option::Some(
        "\nimpl crate::rust::listen_target::ListenTarget for crate::rust::dom::core::t::T {\n  type Map = crate::rust::dom::core::t_map::TMap;\n}\n"
      )
    );
    std::assert!(
      !code.items["T"].contains("ListenTarget"),
      "{}",
      code.items["T"]
    );
    let [(file, text)] = code.hand_files.as_slice() else {
      std::panic!("{:?}", code.hand_files)
    };
    std::assert_eq!(file, "h");
    std::assert_eq!(
      text,
      &(crate::render_members_doc::render_members_doc(
        "H",
        "crate::rust::h::HMarker",
        3,
        crate::listen_line::listen_line("impl crate::rust::listen_target::ListenTarget for "),
      ) + "\nimpl crate::rust::listen_target::ListenTarget for crate::rust::h::HMarker {\n  type Map = crate::rust::dom::core::t_map::TMap;\n}\n")
    );
  }

  const ARRAYED: &str = "interface Opts { quick?: boolean; names?: string[]; born?: Born; }\ninterface BornA { size?: number; }\ninterface BornB { size?: number; }\ninterface Born extends BornA, BornB { list: string[]; count?: number; }\ninterface Probe { readonly id: string; readonly names: string[]; ready(): Promise<ReadonlyArray<string>>; take(born: Born): void; }\ninterface Waiting { readonly list: ReadonlyArray<string>; }\ninterface One { readonly size: number; readonly all: string[]; }\ninterface Two { readonly size: number; readonly all: string[]; }\ninterface Both extends One, Two { }\ndeclare var Probe: {\n    prototype: Probe;\n    new(): Probe;\n    readonly label: string;\n    readonly kinds: ReadonlyArray<string>;\n};\ninterface Window { readonly innerWidth: number; readonly kinds: string[]; }\ndeclare var innerWidth: number;\ndeclare var kinds: string[];\ninterface Hand { readonly title: string; readonly names: string[]; load(): Promise<string[]>; }\n";

  #[test]
  fn what_arrays_generated_is_in_the_items_and_in_no_view_before_arrays() {
    // Test: `Probe`'s items hold `id`, the array read `names`, `ready` (a promise of a readonly array) and `take`
    // (taking `Born`, which only arrays made buildable), and `earlier`, `before_promise` and `before_arrays` each hold
    // `id` alone; `Waiting`, whose one read is an array, and `Born` itself, with its reads (`count` too, which names no
    // array), builder and the inherent `size` its ancestors share, are in no view before arrays; the dictionary
    // `Opts`'s views before arrays hold its read and setter of `quick` and neither of `names` nor `born`; `Both`'s
    // inherent `size` and `all` are in its items, and only `size` in a view before arrays; `Probe`'s class reads
    // `label` and `kinds` and `Window`'s globals `innerWidth` and `kinds` are in `class_and_global_items`, and only
    // `label` and `innerWidth` before arrays; and the hand `Hand`, whose `names` is an array and whose `load` gives a
    // promise of one, has a members file whose history is the arrays line alone (line 19), with no promise line.
    // Justification: every earlier line is derived from a view before arrays, so a member the arrays mechanism
    // generated, by an array or by a dictionary only arrays made buildable, kept in one would stamp a line on a file
    // those mechanisms never changed (the arrays extension of the owner's rulings "Earlier lines on earlier text" and
    // "Out of every earlier line"); and what an earlier mechanism generated must stay in them.
    let code = code_of(
      ARRAYED,
      &[
        "Opts", "BornA", "BornB", "Born", "Probe", "Waiting", "One", "Two", "Both", "Window",
      ],
      &["Opts", "BornA", "BornB", "Born"],
    );
    let probe = code.items.get("Probe").cloned().unwrap_or_default();
    std::assert!(
      ["fn id(", "fn names(", "fn ready(", "fn take<"]
        .iter()
        .all(|named| probe.contains(named)),
      "{probe}"
    );
    for view in [&code.earlier, &code.before_promise, &code.before_arrays] {
      let probe = view.get("Probe").cloned().unwrap_or_default();
      std::assert!(
        probe.contains("fn id(")
          && !probe.contains("fn names(")
          && !probe.contains("fn ready(")
          && !probe.contains("fn take<"),
        "{probe}"
      );
      std::assert!(
        !view.contains_key("Waiting") && !view.contains_key("Born"),
        "{:?}",
        view.keys()
      );
      let opts = view.get("Opts").cloned().unwrap_or_default();
      std::assert!(
        opts.contains("fn quick(")
          && opts.contains("pub fn quick<")
          && !opts.contains("fn names")
          && !opts.contains("fn born"),
        "{opts}"
      );
      let both = view.get("Both").cloned().unwrap_or_default();
      std::assert!(
        both.contains("pub fn size(") && !both.contains("fn all("),
        "{both}"
      );
    }
    std::assert!(
      code.items.contains_key("Waiting")
        && code
          .items
          .get("Born")
          .is_some_and(|born| born.contains("pub fn size(")),
      "{:?}",
      code.items.get("Born")
    );
    let opts = code.items.get("Opts").cloned().unwrap_or_default();
    std::assert!(
      opts.contains("pub fn names<") && opts.contains("pub fn born<"),
      "{opts}"
    );
    let both = code.items.get("Both").cloned().unwrap_or_default();
    std::assert!(
      both.contains("pub fn size(") && both.contains("pub fn all("),
      "{both}"
    );
    for (lib, early, late) in [
      ("Probe", "pub fn label(", "pub fn kinds("),
      ("Window", "pub fn inner_width(", "pub fn kinds("),
    ] {
      let all = code
        .class_and_global_items
        .get(lib)
        .cloned()
        .unwrap_or_default();
      std::assert!(all.contains(early) && all.contains(late), "{all}");
      let before = code
        .class_and_global_before_arrays
        .get(lib)
        .cloned()
        .unwrap_or_default();
      std::assert!(before.contains(early) && !before.contains(late), "{before}");
    }
    let [(file, text)] = code.hand_files.as_slice() else {
      std::panic!("{:?}", code.hand_files)
    };
    std::assert_eq!(file, "hand");
    std::assert!(
      text.starts_with(&crate::render_members_doc::render_members_doc(
        "Hand",
        "crate::rust::hand::HandMarker",
        19,
        crate::array_line::array_line("crate::rust::ts_array::TsArray<", &[], false)
      )) && text.contains("fn names(")
        && text.contains("fn load("),
      "{text}"
    );
  }

  #[test]
  fn collection_history_refuses_unrepresented_dictionary_class_and_global_views() {
    // Test: add a collection to a dictionary, a class read and a global in three independent inputs.
    // Justification: accepting any of these would attach earlier revision lines to new collection code.
    for (extra, dictionary, owner) in [
      ("", true, "Probe"),
      (
        "declare var Probe: {prototype:Probe; readonly values:NodeListOf<Node>};",
        false,
        "Probe",
      ),
      (
        "declare var values:NodeListOf<Node>;\ninterface Window {readonly values:NodeListOf<Node>;}",
        false,
        "Window",
      ),
    ] {
      let source = std::format!(
        "interface Probe {{children:NodeListOf<Node>;}}\ntype Start = string;\ninterface Node {{}}\ninterface NodeListOf<TNode extends Node> extends NodeList {{}}\n{extra}"
      );
      let dom = crate::parse_declarations::parse_declarations(&source).unwrap();
      let places = ["Probe", "Node", "Window"]
        .into_iter()
        .map(|name| {
          (
            name.to_owned(),
            (std::format!("path::{name}"), Some("core".to_owned())),
          )
        })
        .collect();
      let dict = if dictionary {
        std::collections::BTreeSet::from(["Probe".to_owned()])
      } else {
        std::collections::BTreeSet::new()
      };
      let result = super::member_files(
        &dom,
        &source.lines().collect::<std::vec::Vec<_>>(),
        &crate::read_exclusions::read_exclusions("deprecated=\"old\"", &dom).unwrap(),
        &crate::hand_surface::HandSurface::default(),
        &places,
        &std::collections::BTreeMap::new(),
        &dict,
      );
      assert_eq!(
        result.unwrap_err(),
        crate::dom_gen_error::DomGenError::Members {
          reason: std::format!(
            "collection in class, global or dictionary `{owner}` needs a historical view"
          )
        }
      );
    }
  }
  #[test]
  fn overload_names_are_checked_on_the_receiver_and_each_descendant() {
    // Test: collide with a folded property on the owner, an inherited name and a hand method.
    // Justification: every public prelude path must preserve the same call contract.
    let source = "type Tag = string;\ninterface Camera { play(): void; play(n:number):void; }\ninterface Child extends Camera { play0:string; }";
    let build = |source: &str, every: bool| {
      let dom = crate::parse_declarations::parse_declarations(source).unwrap();
      let surface = crate::hand_surface::HandSurface {
        every_value: if every {
          std::collections::BTreeSet::from(["play_0".to_owned()])
        } else {
          Default::default()
        },
        ..Default::default()
      };
      let places = ["Camera", "Child"]
        .into_iter()
        .map(|n| (n.to_owned(), (n.to_owned(), Some("core".to_owned()))))
        .collect();
      let exclusions =
        crate::read_exclusions::read_exclusions("deprecated = \"old\"", &dom).unwrap();
      super::member_files(
        &dom,
        &source.lines().collect::<std::vec::Vec<_>>(),
        &exclusions,
        &surface,
        &places,
        &Default::default(),
        &Default::default(),
      )
    };
    assert!(
      build(source, false)
        .unwrap_err()
        .to_string()
        .contains("inequivalent inherited overloads named Child.play_0")
    );
    let own = source.replace("play(n:number):void;", "play(n:number):void; play0:string;");
    assert!(
      build(&own, false)
        .unwrap_err()
        .to_string()
        .contains("would both be `play_0`")
    );
    assert!(
      build(&own.replace("play", "type"), false)
        .is_err_and(|e| e.to_string().contains("would both be `type_0`"))
    );
    for conflicting in ["play(x:number):void;", "play(x:string):string;"] {
      let parents = std::format!(
        "type Stop=number; interface Camera {{ play():void; play(x:string):void; }} interface Child extends Camera {{ play():void; {conflicting} }}"
      );
      assert!(build(&parents, false).is_err_and(|e| {
        e.to_string()
          .contains("inequivalent inherited overloads named Child.play_1")
      }));
    }
    let single = source.replace("play0:string;", "");
    assert!(
      build(&single, true)
        .unwrap_err()
        .to_string()
        .contains("hand member shadows Camera.play_0")
    );
    let code = build(&single, false).unwrap();
    assert!(
      code.prelude.contains("finite overloads by supplied width")
        && code.prelude.contains("CameraMembers")
    );
    assert!(
      code.items["Camera"].contains("Supplied-width overload.")
        && !code.before_collections.contains_key("Camera")
    );
  }
  #[test]
  fn inherited_overloads_with_different_parameter_names_share_one_forwarder() {
    // Test: two parents declare the same complete tuples using different argument names.
    // Justification: a prelude call forwards once with the same argument types, order and JS name.
    let code = code_of(
      "type Stop = number;\ninterface Left { run(a:string):number; run():void; }\ninterface Right { run(b:string):number; run():void; }\ninterface Both extends Left, Right {}\ninterface Hand {}",
      &["Left", "Right", "Both"],
      &[],
    );
    assert!(
      code.items["Both"].contains("pub fn run_1<") && code.items["Both"].contains("pub fn run_0(")
    );
  }
  #[test]
  fn an_overloaded_constructor_is_its_classs_alone_and_in_no_earlier_view() {
    // Test: `Probe`'s two construct signatures give `new_1` and `new_3` in `constructors`, with its `Constructed`
    // impl; `Single`, with one construct signature, gets `new_1` as a single-signature constructor; the hand `Hand`, with
    // two, gets none; no view of the members, class reads or globals holds a constructor.
    // Justification: the constructors are a later mechanism, so an earlier view that held one would date a class
    // file's older lines from text they never saw; a single constructor is selected as an overloaded one is (the
    // owner's ruling "Parameterized only (Recommended)"), and a hand marker's file is not generated.
    let code = code_of(
      "interface Probe { readonly id: string; }
declare var Probe: {
    prototype: Probe;
    new(label: string): Probe;
    new(a: number, b: number, c: number): Probe;
};
interface Single { }
declare var Single: {
    new(a: number): Single;
};
interface Hand { }
declare var Hand: {
    new(a: string): Hand;
    new(a: number, b: number): Hand;
};
",
      &["Probe", "Single"],
      &[],
    );
    std::assert_eq!(
      code.constructors.keys().collect::<std::vec::Vec<_>>(),
      ["Probe", "Single"]
    );
    let single = &code.constructors["Single"];
    std::assert!(
      single.contains("pub fn new_1<'s,") && single.contains("Single-signature constructor."),
      "{single}"
    );
    let probe = &code.constructors["Probe"];
    std::assert!(
      probe.contains("pub fn new_1<'s, A0: crate::rust::assignable::Assignable<crate::rust::ts_string::TsString>>(label: &crate::rust::ex::Ex<'s, A0>)")
        && probe.contains("pub fn new_3<'s,")
        && probe.contains("impl crate::rust::constructed::Constructed for crate::rust::dom::core::probe::Probe {"),
      "{probe}"
    );
    for view in [
      &code.items,
      &code.earlier,
      &code.before_promise,
      &code.before_arrays,
      &code.before_collections,
      &code.class_and_global_items,
      &code.class_and_global_before_arrays,
      &code.class_and_global_before_collections,
    ] {
      std::assert!(
        view
          .values()
          .all(|text| !text.contains("Supplied-width constructor.")
            && !text.contains("Single-signature constructor.")),
        "{view:?}"
      );
    }
  }

  #[test]
  fn every_view_before_items_holds_a_members_form_before_the_url_pattern_input() {
    // Test: `Pattern`'s `test` takes the union at its first optional parameter and its `last` reads the union; `One`
    // and `Two` each offer the same `check` of an optional union and the same `input` read of it, which `Both` shares.
    // `items` holds the widened calls and both reads. Every earlier view holds `Pattern.test` and the shared
    // `Both.check` as they stopped before the union, with their waiting docs, and neither read; no earlier view
    // names the union at all.
    // Justification: every earlier revision line is derived from these views, so a member the union opened, or the
    // part of a call it widened, kept in one would stamp an earlier line on a file that mechanism never changed,
    // and dropping a widened call would take away the line its earlier form earned.
    let code = code_of(
      "interface URLPatternInit { pathname?: string; }\ntype URLPatternInput = string | URLPatternInit;\ninterface Pattern { readonly hash: string; readonly last: URLPatternInput; test(input?: URLPatternInput, base?: string): boolean; }\ninterface One { readonly input: URLPatternInput; check(input?: URLPatternInput): boolean; }\ninterface Two { readonly input: URLPatternInput; check(input?: URLPatternInput): boolean; }\ninterface Both extends One, Two { }\ninterface Hand {}\n",
      &["URLPatternInit", "Pattern", "One", "Two", "Both"],
      &["URLPatternInit"],
    );
    let union = "crate::rust::string_or_url_pattern_init::StringOrUrlPatternInit";
    let pattern = &code.items["Pattern"];
    assert!(
      pattern.contains(union)
        && pattern.contains("self.call_trailing(")
        && pattern.contains("fn last("),
      "{pattern}"
    );
    let both = &code.items["Both"];
    assert!(
      both.contains("pub fn check<") && both.contains("pub fn input(") && both.contains(union),
      "{both}"
    );
    for (view, name) in [
      (&code.before_collections, "before_collections"),
      (&code.before_arrays, "before_arrays"),
      (&code.before_promise, "before_promise"),
    ] {
      let pattern = &view["Pattern"];
      assert!(
        pattern.contains("fn test(")
          && pattern.contains("; it does not take `input?`, `base?` yet.")
          && pattern.contains("fn hash(")
          && !pattern.contains("fn last("),
        "{name}: {pattern}"
      );
      let both = &view["Both"];
      assert!(
        both.contains("pub fn check(") && !both.contains("pub fn input("),
        "{name}: {both}"
      );
    }
    let earlier = &code.earlier["Pattern"];
    assert!(
      earlier.contains("fn hash(") && !earlier.contains("fn last(") && !earlier.contains("fn test"),
      "{earlier}"
    );
    assert!(
      !code.earlier.contains_key("Both"),
      "{:?}",
      code.earlier.get("Both")
    );
    for view in [
      &code.earlier,
      &code.before_promise,
      &code.before_arrays,
      &code.before_collections,
    ] {
      assert!(view.values().all(|text| !text.contains(union)));
    }
  }

  #[test]
  fn a_concrete_hand_marker_the_table_names_ends_its_members_file_with_its_content_model_and_another_does_not()
   {
    // Test: the hand `Video` (lib `HTMLVideoElement`, a class leaf below `Element` that `CONTENT_MODELS` names
    // `Transparent`) gets a members file that ends with its `ContentModel` impl naming `Transparent`, and whose header
    // ends with the content model's line; the hand `Vid` (lib `HTMLVid`, a class leaf the table does not name) gets a
    // members file that never names the trait.
    // Justification: `HTMLVideoElement` is a hand marker, so its impl can only be in its members file; and an element
    // the table does not name must have no model, so that no writer opens on it before it is reviewed.
    let source = "interface Element { id: string; }\ndeclare var Element: { prototype: Element; };\ninterface HTMLVideoElement extends Element { muted: boolean; }\ndeclare var HTMLVideoElement: { prototype: HTMLVideoElement; };\ninterface HTMLVid extends Element { loop: boolean; }\ndeclare var HTMLVid: { prototype: HTMLVid; };\n";
    let dom = match crate::parse_declarations::parse_declarations(source) {
      std::result::Result::Ok(dom) => dom,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    let exclusions = match crate::read_exclusions::read_exclusions("deprecated = \"old\"\n", &dom) {
      std::result::Result::Ok(table) => table,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    let hand = |name: &str, lib: &str, file: &str| crate::hand_marker::HandMarker {
      name: std::string::String::from(name),
      lib: std::string::String::from(lib),
      spelling: crate::hand_spelling::HandSpelling::Other,
      extends: std::vec::Vec::new(),
      file: std::string::String::from(file),
    };
    let surface = crate::hand_surface::HandSurface {
      markers: std::vec![
        hand("Video", "HTMLVideoElement", "src/rust/video.rs"),
        hand("Vid", "HTMLVid", "src/rust/vid.rs"),
      ],
      ..crate::hand_surface::HandSurface::default()
    };
    let s = std::string::String::from;
    let places = [
      (
        s("Element"),
        (
          s("crate::rust::dom::core::element::Element"),
          std::option::Option::Some(s("core")),
        ),
      ),
      (
        s("HTMLVideoElement"),
        (s("crate::rust::video::Video"), std::option::Option::None),
      ),
      (
        s("HTMLVid"),
        (s("crate::rust::vid::Vid"), std::option::Option::None),
      ),
    ]
    .into_iter()
    .collect();
    let lines: std::vec::Vec<&str> = source.lines().collect();
    let code = match super::member_files(
      &dom,
      &lines,
      &exclusions,
      &surface,
      &places,
      &std::collections::BTreeMap::new(),
      &std::collections::BTreeSet::new(),
    ) {
      std::result::Result::Ok(code) => code,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    let file = |module: &str| match code.hand_files.iter().find(|(file, _)| file == module) {
      std::option::Option::Some((_, text)) => text.clone(),
      std::option::Option::None => std::panic!("{module}: {:?}", code.hand_files),
    };
    let video = file("html_video_element");
    std::assert!(
      video.ends_with(
        "\nimpl crate::rust::content_model::ContentModel for crate::rust::video::Video {\n  type Model = crate::rust::transparent::Transparent;\n}\n"
      ),
      "{video}"
    );
    let (header, _) = video.split_once("\n\n").unwrap_or_default();
    std::assert!(
      header.ends_with(
        crate::content_model_line::content_model_line(
          "impl crate::rust::content_model::ContentModel for "
        )
        .trim_end()
      ),
      "{header}"
    );
    let vid = file("html_vid");
    std::assert!(!vid.contains("ContentModel"), "{vid}");
  }
}
