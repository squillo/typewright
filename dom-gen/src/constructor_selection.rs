//! `constructor_selection`: the supplied widths of a class's constructor.
//!
//! A class whose constructor object declares construct signatures gets one checked-arguments function per accepted
//! supplied width, chosen as an overloaded method's calls are (`OverloadSelection::select`, under the
//! JS name `new`): every declaration takes part in the naming and in the result check, two complete tuples of one
//! width each get their reviewed label (`overload_label`) whether or not both map, a prefix stops at its first
//! unmapped argument, and a deprecated, variadic, generic or seven-formal declaration is refused (the owner's rulings
//! "Supplied JS arguments (Recommended)" and "Stable type suffix each (Recommended)").
//!
//! Two rules are the constructor's own. A family in which any declaration constructs an application of its class
//! (`ReadableStream<R>`, `ReadableStream<Uint8Array<ArrayBuffer>>`) waits, whole, for the generic release: the
//! arguments would have to prove the application, and the class read alone proves only the bare class. A width of
//! zero is refused unless the WebIDL-cited allowlist names the class, even when zero is reached through optional
//! slots (`zero_constructors`). A class with one construct signature takes the same path (the owner's ruling
//! "Parameterized only (Recommended)"): lib.dom.d.ts writes `new(): X` for an interface with no WebIDL constructor as
//! well as for one with `constructor()`, so its width of zero is refused like any other, while a parameter is written
//! only from a WebIDL constructor.
//!
//! Revision History
//! - 2026-11-29T21:35:26Z @AI(typewright-v1 TW-7 overloads slice 2, on the owner's ruling "Checked args to Block::construct (Recommended)"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-28T14:26:03Z @AI(typewright-v1 0.2.0 overlay constructors, on the owner's rulings "Generate single ctors (Recommended)" and "Parameterized only (Recommended)"): a class with one construct signature is selected as an overloaded one is, so its widths with a parameter are generated and its width of zero is refused off the allowlist.

/// The constructor calls of the class `owner` of `dom`, given the file's `lines`, the marker `places` (as `map_type`
/// takes them) and the classes `zero` admits at width zero: each call is named `new_` and its width (and label), its
/// JS name is `new`, and its result is the class. A class with no constructor object, or one with no construct
/// signature, has neither calls nor refusals.
///
/// # Errors
///
/// `DomGenError::Members` when two complete tuples of one width have no reviewed label, or two inequivalent tuples
/// fold to one name (`OverloadSelection::select`).
pub fn constructor_selection(
  dom: &crate::declarations::Declarations,
  lines: &[&str],
  places: &std::collections::BTreeMap<
    std::string::String,
    (
      std::string::String,
      std::option::Option<std::string::String>,
    ),
  >,
  owner: &str,
  zero: &[&str],
) -> std::result::Result<
  crate::overload_selection::OverloadSelection,
  crate::dom_gen_error::DomGenError,
> {
  let declared: std::vec::Vec<crate::member::Member> = dom
    .constructors
    .get(owner)
    .into_iter()
    .flat_map(|object| object.members.iter())
    .filter_map(|member| match &member.kind {
      crate::member_kind::MemberKind::Constructor { signature } => {
        std::option::Option::Some(crate::member::Member {
          key: crate::member_key::MemberKey::Name(std::string::String::from("new")),
          kind: crate::member_kind::MemberKind::Method {
            signature: signature.clone(),
            optional: false,
          },
          line: member.line,
        })
      }
      _ => std::option::Option::None,
    })
    .collect();
  let mut selection = crate::overload_selection::OverloadSelection::default();
  let bare = crate::lib_type::LibType::Reference {
    name: std::string::String::from(owner),
    arguments: std::vec::Vec::new(),
  };
  let specialized = declared.iter().any(|member| {
    !std::matches!(
      &member.kind,
      crate::member_kind::MemberKind::Method { signature, .. } if signature.returns == bare
    )
  });
  if specialized {
    selection.refused = declared
      .iter()
      .map(|member| {
        (
          member.line,
          std::option::Option::None,
          "specialized result (generic release)",
        )
      })
      .collect();
    return std::result::Result::Ok(selection);
  }
  let family: std::vec::Vec<&crate::member::Member> = declared.iter().collect();
  let chosen = crate::overload_selection::OverloadSelection::select(
    dom, lines, places, owner, "new", &family, false,
  )?;
  selection.refused = chosen.refused;
  for call in chosen.calls {
    match &call {
      crate::generated_member::GeneratedMember::Call {
        parameters, line, ..
      } if parameters.is_empty() && !zero.contains(&owner) => selection.refused.push((
        *line,
        std::option::Option::Some(0),
        "zero width off the WebIDL allowlist",
      )),
      _ => selection.calls.push(call),
    }
  }
  std::result::Result::Ok(selection)
}

#[cfg(test)]
mod tests {
  fn select(
    source: &str,
    owner: &str,
    places: &[&str],
    zero: &[&str],
  ) -> std::result::Result<
    crate::overload_selection::OverloadSelection,
    crate::dom_gen_error::DomGenError,
  > {
    let dom = match crate::parse_declarations::parse_declarations(source) {
      std::result::Result::Ok(dom) => dom,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    let places = places
      .iter()
      .map(|name| {
        (
          std::string::String::from(*name),
          (
            std::string::String::from(*name),
            std::option::Option::Some(name.to_lowercase()),
          ),
        )
      })
      .collect();
    let lines: std::vec::Vec<&str> = source.lines().collect();
    super::constructor_selection(&dom, &lines, &places, owner, zero)
  }

  fn names(selection: &crate::overload_selection::OverloadSelection) -> std::vec::Vec<&str> {
    selection
      .calls
      .iter()
      .map(crate::generated_member::GeneratedMember::rust)
      .collect()
  }

  #[test]
  fn each_accepted_width_is_one_call_of_its_declarations_operands_in_order() {
    // Test: an options declaration (line 4) and a three-number declaration (line 5) give `new_1` and `new_3`, each
    // printing `new`, with its operands in declared order, its line and the class as its result; a width neither
    // declares (two) is absent.
    // Justification: the Rust function picks the native signature, so its width, its operand order and its line
    // must be the declaration's, and a width no declaration accepts has no meaning to give it.
    let source = "interface Probe { }\ninterface ProbeOptions { length: number; }\ndeclare var Probe: {\n    new(options: ProbeOptions): Probe;\n    new(channels: number, length: number, rate: number): Probe;\n    prototype: Probe;\n};\n";
    let selection = match select(source, "Probe", &["Probe", "ProbeOptions"], &[]) {
      std::result::Result::Ok(selection) => selection,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    std::assert_eq!(names(&selection), ["new_1", "new_3"]);
    std::assert!(selection.refused.is_empty(), "{:?}", selection.refused);
    let shapes: std::vec::Vec<(&str, std::vec::Vec<&str>, u32, &str)> = selection
      .calls
      .iter()
      .map(|call| match call {
        crate::generated_member::GeneratedMember::Call {
          dom,
          parameters,
          line,
          returns,
          ..
        } => (
          dom.as_str(),
          parameters.iter().map(|(name, _)| name.as_str()).collect(),
          *line,
          returns.rust.as_str(),
        ),
        other => std::panic!("{other:?}"),
      })
      .collect();
    std::assert_eq!(
      shapes,
      [
        ("new", std::vec!["options"], 4, "Probe"),
        ("new", std::vec!["channels", "length", "rate"], 5, "Probe"),
      ]
    );
  }

  #[test]
  fn equal_widths_take_their_labels_and_zero_waits_for_the_allowlist() {
    // Test: `MediaStream`'s three declarations give `new_1_stream` and `new_1_tracks`, and its `new()` (line 4) is
    // refused at width zero; with the class on the allowlist, `new_0` comes first.
    // Justification: two one-argument constructors need two names, and a constructor from nothing is generated
    // only where the WebIDL-cited allowlist names the class (the owner's ruling on zero-argument `new()`).
    let source = "interface MediaStream { }\ninterface MediaStreamTrack { }\ndeclare var MediaStream: {\n    new(): MediaStream;\n    new(stream: MediaStream): MediaStream;\n    new(tracks: MediaStreamTrack[]): MediaStream;\n};\n";
    let places = ["MediaStream", "MediaStreamTrack"];
    let refused = match select(source, "MediaStream", &places, &[]) {
      std::result::Result::Ok(selection) => selection,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    std::assert_eq!(names(&refused), ["new_1_stream", "new_1_tracks"]);
    std::assert_eq!(
      refused.refused,
      [(
        4,
        std::option::Option::Some(0),
        "zero width off the WebIDL allowlist"
      )]
    );
    let admitted = match select(source, "MediaStream", &places, &["MediaStream"]) {
      std::result::Result::Ok(selection) => selection,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    std::assert_eq!(names(&admitted), ["new_0", "new_1_stream", "new_1_tracks"]);
    std::assert!(admitted.refused.is_empty(), "{:?}", admitted.refused);
  }

  #[test]
  fn zero_reached_through_optional_slots_is_refused_too() {
    // Test: a declaration whose one parameter is optional gives `new_1`, and its width zero is refused unless the
    // allowlist names the class; another class on the allowlist does not admit it.
    // Justification: `new Probe()` is a constructor from nothing whether the declaration says `new()` or leaves
    // every argument out (the owner's ruling on zero-argument `new()`).
    let source = "interface Probe { }\ndeclare var Probe: {\n    new(input?: string): Probe;\n    new(a: number, b: number): Probe;\n};\n";
    for zero in [&[][..], &["Other"][..]] {
      let selection = match select(source, "Probe", &["Probe"], zero) {
        std::result::Result::Ok(selection) => selection,
        std::result::Result::Err(error) => std::panic!("{error}"),
      };
      std::assert_eq!(names(&selection), ["new_1", "new_2"]);
      std::assert_eq!(
        selection.refused,
        [(
          3,
          std::option::Option::Some(0),
          "zero width off the WebIDL allowlist"
        )]
      );
    }
    let admitted = match select(source, "Probe", &["Probe"], &["Probe"]) {
      std::result::Result::Ok(selection) => selection,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    std::assert_eq!(names(&admitted), ["new_0", "new_1", "new_2"]);
  }

  #[test]
  fn a_family_that_constructs_an_application_waits_whole() {
    // Test: a family with one bare and one generic declaration, and one whose declarations all construct an
    // application, are each refused at every line; neither has a call.
    // Justification: `ReadableStream<R>` needs arguments that prove `R`, which the generic release brings; a bare
    // sibling at the same width could be the one TypeScript picks for an argument the other also takes.
    for (source, lines) in [
      (
        "interface Stream { }\ninterface Bytes { }\ndeclare var Stream: {\n    new(source: Bytes): Stream<Bytes>;\n    new<R = any>(source?: R): Stream<R>;\n};\n",
        [4, 5],
      ),
      (
        "interface Stream { }\ndeclare var Stream: {\n    new(size: number): Stream;\n    new<R = any>(source: R, size?: number): Stream<R>;\n};\n",
        [3, 4],
      ),
    ] {
      let selection = match select(source, "Stream", &["Stream", "Bytes"], &["Stream"]) {
        std::result::Result::Ok(selection) => selection,
        std::result::Result::Err(error) => std::panic!("{error}"),
      };
      std::assert!(selection.calls.is_empty(), "{:?}", selection.calls);
      std::assert_eq!(
        selection.refused,
        lines.map(|line| (
          line,
          std::option::Option::None,
          "specialized result (generic release)"
        ))
      );
    }
  }

  #[test]
  fn an_unmapped_sibling_still_names_the_width_it_shares() {
    // Test: `ImageData`'s size declaration gives `new_2_size` and `new_3_size`, and its data declaration (line 5),
    // whose first argument does not map, is refused whole.
    // Justification: labels are decided from every declaration, so mapping the data branch later renames nothing
    // (the owner's ruling "Stable type suffix each (Recommended)").
    let source = "interface ImageData { }\ninterface ImageDataSettings { colorSpace?: string; }\ndeclare var ImageData: {\n    new(sw: number, sh: number, settings?: ImageDataSettings): ImageData;\n    new(data: Missing, sw: number, sh?: number, settings?: ImageDataSettings): ImageData;\n};\n";
    let selection = match select(
      source,
      "ImageData",
      &["ImageData", "ImageDataSettings"],
      &[],
    ) {
      std::result::Result::Ok(selection) => selection,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    std::assert_eq!(names(&selection), ["new_2_size", "new_3_size"]);
    std::assert_eq!(
      selection.refused,
      [(
        5,
        std::option::Option::None,
        "unmapped required tuple or result"
      )]
    );
  }

  #[test]
  fn a_single_signature_is_selected_and_no_constructor_or_an_unreviewed_tie_generates_nothing() {
    // Test: a class whose one construct signature takes a number gives `new_1` and no refusal; one whose one construct
    // signature takes nothing (line 3) is refused at width zero, off the allowlist; a name with no constructor object
    // gives no call and no refusal; two one-argument constructors with no reviewed label fail.
    // Justification: lib.dom.d.ts writes a parameter only from a WebIDL constructor, but writes `new()` also for an
    // interface a browser refuses as an illegal constructor (the owner's ruling "Parameterized only (Recommended)");
    // a name with no constructor has nothing to call, and a tie with no reviewed name must not invent a public one.
    let single = "interface Probe { }\ndeclare var Probe: {\n    new(a: number): Probe;\n};\n";
    let selection = match select(single, "Probe", &["Probe"], &[]) {
      std::result::Result::Ok(selection) => selection,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    std::assert_eq!(names(&selection), ["new_1"]);
    std::assert!(selection.refused.is_empty(), "{:?}", selection.refused);
    let bare = "interface Probe { }\ndeclare var Probe: {\n    new(): Probe;\n};\n";
    let selection = match select(bare, "Probe", &["Probe"], &[]) {
      std::result::Result::Ok(selection) => selection,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    std::assert!(selection.calls.is_empty(), "{:?}", names(&selection));
    std::assert_eq!(
      selection.refused,
      [(
        3,
        std::option::Option::Some(0),
        "zero width off the WebIDL allowlist"
      )]
    );
    let selection = match select(single, "Missing", &["Probe"], &["Probe"]) {
      std::result::Result::Ok(selection) => selection,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    std::assert!(
      selection.calls.is_empty() && selection.refused.is_empty(),
      "{:?}",
      selection.refused
    );
    let tie = "interface Probe { }\ndeclare var Probe: {\n    new(a: number): Probe;\n    new(b: string): Probe;\n};\n";
    std::assert!(select(tie, "Probe", &["Probe"], &[]).is_err());
  }
}
