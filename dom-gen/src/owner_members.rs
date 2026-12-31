//! `owner_members`: the members one interface declares that its member trait can offer today.
//!
//! A member is offered when every type it names maps (`map_type`), and it is none of these: marked `@deprecated`
//! (a getter's mark covers its setter); excluded in `dom-gen/exclusions.toml` (a `write` entry drops only the write);
//! optional; a singleton method with type parameters or a `this` type; a method of more than six parameters (with
//! `&self` past the seven arguments clippy allows a function); a constant. Each of those waits for its mechanism or
//! its ruling. A writable property gives a read and a write (`set_` and its name); a getter and setter pair gives the
//! same. A method's optional and rest parameters are taken as `trailing_parameters` gives them, up to the first that
//! does not map, so only its required parameters and its return must map. A listed parameter is narrowed first
//! (`narrowed_signature`): `Animatable.animate`'s keyframes keep their `Keyframe[]` arm. A listed write is narrowed too
//! (`narrowed_write`): `HTMLElement.hidden` is written as a `boolean`, and its read, which is not narrowed, is not
//! offered. A `[index: number]: T`
//! signature whose `T` maps and is not nullable gives an index read, `index`, after the named members; a string
//! index signature gives none. Two offered members whose Rust names fold together are refused, since one would
//! hide the other.
//!
//! A member lib.dom.d.ts overloads per tag map is offered as one keyed call (`keyed_member`), unless excluded as a
//! call, whatever its other overloads are: `createElement`'s deprecated overload, which would skip the name, is not
//! one of its keyed ones.
//!
//! Revision History
//! - 2026-11-21T14:33:06Z @AI(typewright-v1 TW-7 (c)-2, on the owner's rulings "Traits + prelude", "Exclude them too" and "Generated pub use file"): NEW.
//! - 2026-11-25T03:53:57Z @AI(typewright-v1 TW-7 (c) optional and rest arguments, on the owner's rulings "Given or None", "Stop at first unmapped" and "Re-pin the two"): a method with optional or rest parameters is offered, its required parameters mapped as before and its trailing ones taken by `trailing_parameters`; the first test's expected list gains `tail` and `maybe_arg`, and the waiting-shapes test's gains `tail`, by that ruling; the trailing call's test, appended LAST.
//! - 2026-11-25T03:53:57Z @AI(typewright-v1 TW-7 (c) index reads, on the owner's ruling "Plain Ex, like TsArray"): a number index signature whose type maps and is not nullable is an index read, after the named members; the first test's match names the variant; the index tests, appended LAST.
//! - 2026-11-25T16:58:35Z @AI(typewright-v1 TW-7 (c) class reads): a method's shape and types, its trailing parameters included, are mapped by `map_call`, where the rule moved whole so the class reads and the globals share it; no rule and no expected value changes.
//! - 2026-11-25T20:09:15Z @AI(typewright-v1 TW-7 (c) TagKey, on the owner's rulings "`TagIn<M>` + first-wins TagKey", "Checked ledger" and "Required-parameter shapes"): the tag maps' `lookup` order, a parameter appended LAST; a keyed member is offered before the deprecated check, and the tests pass no lookup but the new one.
//! - 2026-11-29T03:10:57Z @AI(typewright-v1 TW-7 general unions, on the owner's ruling "Structural name (Recommended)"): keep the unmappable test inputs wider than the supported primitive pairs.
//! - 2026-11-29T20:11:12Z @AI(typewright-v1 TW-7 overloads, on the owner's ruling "Supplied JS arguments (Recommended)"): dispatch merged methods before singleton deprecation.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-28T17:35:44Z @AI(typewright-v1 0.2.0 overlay animate, on the owner's ruling "Generated, with duration (Recommended)"): a method's listed parameters are narrowed before they are mapped (`narrowed_signature`).
//! - 2026-12-30T16:02:33Z @AI(typewright-v1 0.2.0 Phase D step (b), .hidden, on the owner's ruling "Generated, with duration (Recommended)"): a listed write is narrowed first (`narrowed_write`): `HTMLElement.hidden` is written as a `boolean`. A test, appended last.

/// The members of the interface `owner` of `dom` to generate, in the file's order, given the file's `lines`, the
/// `exclusions`, the marker `places` (as `map_type` takes them) and the tag maps' `lookup` order.
pub fn owner_members(
  dom: &crate::declarations::Declarations,
  lines: &[&str],
  exclusions: &crate::exclusion_table::ExclusionTable,
  places: &std::collections::BTreeMap<
    std::string::String,
    (
      std::string::String,
      std::option::Option<std::string::String>,
    ),
  >,
  owner: &str,
  lookup: &[std::string::String],
) -> std::result::Result<
  std::vec::Vec<crate::generated_member::GeneratedMember>,
  crate::dom_gen_error::DomGenError,
> {
  let std::option::Option::Some(interface) = dom.interfaces.get(owner) else {
    return std::result::Result::Ok(std::vec::Vec::new());
  };
  let excluded = |list: &[crate::exclusion::Exclusion], name: &str| {
    list
      .iter()
      .any(|entry| entry.owner == owner && entry.member == name)
  };
  let map = |ty: &crate::lib_type::LibType| crate::map_type::map_type(dom, places, ty);
  let mut names: std::vec::Vec<&str> = std::vec::Vec::new();
  for member in &interface.members {
    if let crate::member_key::MemberKey::Name(name) = &member.key
      && !names.contains(&name.as_str())
    {
      names.push(name);
    }
  }
  let mut generated: std::vec::Vec<crate::generated_member::GeneratedMember> = std::vec::Vec::new();
  for name in names {
    let declared: std::vec::Vec<&crate::member::Member> = interface
      .members
      .iter()
      .filter(|member| {
        matches!(&member.key, crate::member_key::MemberKey::Name(key) | crate::member_key::MemberKey::Text(key) if key == name)
      })
      .collect();
    if let std::option::Option::Some(keyed) =
      crate::keyed_member::keyed_member(lines, places, lookup, name, &declared)
      && !excluded(exclusions.call.as_slice(), name)
    {
      generated.push(keyed);
    }
    if declared.len() > 1
      && declared
        .iter()
        .all(|member| matches!(member.kind, crate::member_kind::MemberKind::Method { .. }))
    {
      generated.extend(
        crate::overload_selection::OverloadSelection::select(
          dom,
          lines,
          places,
          owner,
          name,
          &declared,
          excluded(&exclusions.call, name)
            || crate::html_sink_members::html_sink_members(exclusions).contains(name),
        )?
        .calls,
      );
      continue;
    }
    if declared
      .iter()
      .any(|member| crate::is_deprecated::is_deprecated(lines, member.line))
    {
      continue;
    }
    let rust = crate::fold_member_name::fold_member_name(name);
    let line = declared
      .first()
      .map(|member| member.line)
      .unwrap_or_default();
    let mut read = std::option::Option::None;
    let mut write = std::option::Option::None;
    let mut methods = std::vec::Vec::new();
    for member in &declared {
      match &member.kind {
        crate::member_kind::MemberKind::ReadonlyProperty {
          ty,
          optional: false,
        }
        | crate::member_kind::MemberKind::Getter { ty } => read = std::option::Option::Some(ty),
        crate::member_kind::MemberKind::WritableProperty {
          ty,
          optional: false,
        } => {
          read = std::option::Option::Some(ty);
          write = std::option::Option::Some(ty);
        }
        crate::member_kind::MemberKind::Setter { parameter } => {
          write = std::option::Option::Some(&parameter.ty)
        }
        crate::member_kind::MemberKind::Method {
          signature,
          optional,
        } => methods.push((signature, *optional)),
        _ => {}
      }
    }
    if let std::option::Option::Some(ty) = read.and_then(map) {
      generated.push(crate::generated_member::GeneratedMember::Read {
        rust: rust.clone(),
        dom: std::string::String::from(name),
        ty,
        line,
      });
    }
    if !excluded(&exclusions.write, name)
      && let std::option::Option::Some(ty) = write
        .map(|ty| crate::narrowed_write::narrowed_write(owner, name, ty))
        .as_ref()
        .and_then(map)
    {
      generated.push(crate::generated_member::GeneratedMember::Write {
        rust: std::format!("set_{}", rust.trim_end_matches('_')),
        dom: std::string::String::from(name),
        ty,
        line,
      });
    }
    if let [(signature, false)] = methods.as_slice()
      && !excluded(&exclusions.call, name)
      && let std::option::Option::Some((parameters, returns, trailing)) = crate::map_call::map_call(
        dom,
        places,
        &crate::narrowed_signature::narrowed_signature(owner, name, signature),
      )
    {
      generated.push(crate::generated_member::GeneratedMember::Call {
        rust: rust.clone(),
        dom: std::string::String::from(name),
        parameters,
        returns,
        line,
        trailing,
      });
    }
  }
  for member in &interface.members {
    if let crate::member_kind::MemberKind::Index { key, value, .. } = &member.kind
      && key.ty == crate::lib_type::LibType::Keyword(crate::keyword::Keyword::Number)
      && !crate::is_deprecated::is_deprecated(lines, member.line)
      && let std::option::Option::Some(value) = map(value).filter(|value| !value.nullable)
    {
      generated.push(crate::generated_member::GeneratedMember::Index {
        value,
        line: member.line,
      });
    }
  }
  let mut seen = std::collections::BTreeMap::new();
  for member in &generated {
    if let std::option::Option::Some(other) = seen.insert(member.rust(), member.dom()) {
      return std::result::Result::Err(crate::dom_gen_error::DomGenError::Members {
        reason: std::format!(
          "`{owner}.{other}` and `{owner}.{}` would both be `{}`",
          member.dom(),
          member.rust()
        ),
      });
    }
  }
  std::result::Result::Ok(generated)
}

#[cfg(test)]
mod tests {
  const SOURCE: &str = "interface Probe {\n    readonly id: string;\n    title: string;\n    get size(): number;\n    set size(value: number);\n    type: string;\n    readonly maybe?: string;\n    /** @deprecated */\n    old: string;\n    /** @deprecated */\n    get gone(): string;\n    set gone(value: string);\n    readonly ZERO: 0;\n    has(key: string, deep: boolean): boolean;\n    stop(): void;\n    over(a: string): void;\n    over(a: number): void;\n    pick<T>(a: T): T;\n    tail(...rest: string[]): void;\n    maybeArg(a?: string): void;\n    optionalMethod?(): void;\n    find(key: string): Node | null;\n    wide(a: string | number | boolean): void;\n    html: string;\n    run(code: string): void;\n    readonly wider: string | number | boolean;\n}\ninterface Node { a: string; }\n";

  fn generated(
    exclusions: &str,
  ) -> std::result::Result<
    std::vec::Vec<crate::generated_member::GeneratedMember>,
    crate::dom_gen_error::DomGenError,
  > {
    let dom = match crate::parse_declarations::parse_declarations(SOURCE) {
      std::result::Result::Ok(dom) => dom,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    let table = match crate::read_exclusions::read_exclusions(exclusions, &dom) {
      std::result::Result::Ok(table) => table,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    let places = std::iter::once((
      std::string::String::from("Node"),
      (
        std::string::String::from("N"),
        std::option::Option::Some(std::string::String::from("core")),
      ),
    ))
    .collect();
    let lines: std::vec::Vec<&str> = SOURCE.lines().collect();
    super::owner_members(&dom, &lines, &table, &places, "Probe", &[])
  }

  #[test]
  fn only_mapped_undeprecated_unexcluded_single_members_are_offered() {
    // Test: with `html`'s write and `run` excluded, the offered members are, in order: `id` (a read), `title` and
    // `size` (a read and a write each, the second from a getter and setter), `type` (`type_` and `set_type`),
    // `has` (two parameters), `stop` (void), `tail` (a rest parameter), `maybe_arg` (an optional parameter), `find`
    // (a nullable marker), and `html`'s read. Not offered: an optional property, two deprecated members (one a
    // getter, which takes its setter with it), a constant, a generic, an optional method, a parameter or
    // a property of a union type, and the excluded call.
    // Justification: each skipped kind waits for a mechanism or a ruling, and an excluded write is a sink; a rest or
    // optional parameter of a type that maps no longer waits (the owner's ruling "Given or None", re-pinned by "Re-pin
    // the two").
    let names: std::vec::Vec<(std::string::String, crate::hand_access::HandAccess, u32)> =
      match generated(
        "deprecated = \"old\"\n[[write]]\nowner = \"Probe\"\nmember = \"html\"\nreason = \"sink\"\n[[call]]\nowner = \"Probe\"\nmember = \"run\"\nreason = \"sink\"\n",
      ) {
        std::result::Result::Ok(members) => members
          .iter()
          .map(|member| {
            let line = match member {
              crate::generated_member::GeneratedMember::Read { line, .. }
              | crate::generated_member::GeneratedMember::Write { line, .. }
              | crate::generated_member::GeneratedMember::Call { line, .. }
              | crate::generated_member::GeneratedMember::Index { line, .. }
              | crate::generated_member::GeneratedMember::Keyed { line, .. } => *line,
            };
            (
              std::string::String::from(member.rust()),
              member.access(),
              line,
            )
          })
          .collect(),
        std::result::Result::Err(error) => std::panic!("{error}"),
      };
    let read = crate::hand_access::HandAccess::Read;
    let write = crate::hand_access::HandAccess::Write;
    let call = crate::hand_access::HandAccess::Call;
    std::assert_eq!(
      names,
      [
        ("id", read, 2),
        ("title", read, 3),
        ("set_title", write, 3),
        ("size", read, 4),
        ("set_size", write, 4),
        ("type_", read, 6),
        ("set_type", write, 6),
        ("has", call, 14),
        ("stop", call, 15),
        ("over_1_string", call, 16),
        ("over_1_number", call, 17),
        ("tail", call, 19),
        ("maybe_arg", call, 20),
        ("find", call, 22),
        ("html", read, 24),
      ]
      .map(|(rust, access, line)| (std::string::String::from(rust), access, line))
    );
  }

  #[test]
  fn a_call_carries_its_parameters_and_return_and_an_unknown_owner_has_none() {
    // Test: `has` has its two parameters, folded, with their types, and returns `TsBoolean`; `stop` returns
    // `TsVoid`; `find` returns `Nullable<N>` with N's area; an owner the file does not declare has no members.
    // Justification: the signature is the typing rule, so a parameter or return mapped to the wrong marker is a
    // member whose call has the wrong type.
    let members = match generated("deprecated = \"old\"\n") {
      std::result::Result::Ok(members) => members,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    let call = |rust: &str| {
      members.iter().find_map(|member| match member {
        crate::generated_member::GeneratedMember::Call {
          rust: name,
          parameters,
          returns,
          ..
        } if name == rust => std::option::Option::Some((
          parameters
            .iter()
            .map(|(name, ty)| (name.clone(), ty.rust.clone()))
            .collect::<std::vec::Vec<_>>(),
          returns.rust.clone(),
          returns.areas.iter().cloned().collect::<std::vec::Vec<_>>(),
        )),
        _ => std::option::Option::None,
      })
    };
    let s = std::string::String::from;
    std::assert_eq!(
      call("has"),
      std::option::Option::Some((
        std::vec![
          (s("key"), s("crate::rust::ts_string::TsString")),
          (s("deep"), s("crate::rust::ts_boolean::TsBoolean"))
        ],
        s("crate::rust::ts_boolean::TsBoolean"),
        std::vec::Vec::new()
      ))
    );
    std::assert_eq!(
      call("stop"),
      std::option::Option::Some((
        std::vec::Vec::new(),
        s("crate::rust::ts_void::TsVoid"),
        std::vec::Vec::new()
      ))
    );
    std::assert_eq!(
      call("find"),
      std::option::Option::Some((
        std::vec![(s("key"), s("crate::rust::ts_string::TsString"))],
        s("crate::rust::nullable::Nullable<N>"),
        std::vec![s("core")]
      ))
    );
    std::assert!(std::matches!(call("run"), std::option::Option::Some(_)));
    let dom = match crate::parse_declarations::parse_declarations(SOURCE) {
      std::result::Result::Ok(dom) => dom,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    let table = match crate::read_exclusions::read_exclusions("deprecated = \"old\"\n", &dom) {
      std::result::Result::Ok(table) => table,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    std::assert_eq!(
      super::owner_members(
        &dom,
        &[],
        &table,
        &std::collections::BTreeMap::new(),
        "Missing",
        &[]
      ),
      std::result::Result::Ok(std::vec::Vec::new())
    );
  }

  #[test]
  fn two_members_that_fold_to_one_name_are_refused() {
    // Test: a writable `x` (whose write is `set_x`) beside a method `setX` is `Members`, naming both.
    // Justification: one Rust name for two members would make one of them unreachable.
    let dom = match crate::parse_declarations::parse_declarations(
      "interface Probe { x: string; setX(value: string): void; }\n",
    ) {
      std::result::Result::Ok(dom) => dom,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    let table = match crate::read_exclusions::read_exclusions("deprecated = \"old\"\n", &dom) {
      std::result::Result::Ok(table) => table,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    std::assert_eq!(
      super::owner_members(
        &dom,
        &[],
        &table,
        &std::collections::BTreeMap::new(),
        "Probe",
        &[]
      ),
      std::result::Result::Err(crate::dom_gen_error::DomGenError::Members {
        reason: std::string::String::from("`Probe.x` and `Probe.setX` would both be `set_x`"),
      })
    );
  }

  #[test]
  fn a_call_of_six_parameters_is_offered_and_one_of_seven_is_not() {
    // Test: of `six(a, b, c, d, e, f)` and `seven(a, b, c, d, e, f, g)`, only `six` is offered.
    // Justification: with `&self`, a seventh parameter is an eighth argument, past the seven clippy allows a
    // function, and the generated trait must pass clippy with no `allow`; WebGL's `blitFramebuffer` and its kin wait
    // for a mechanism that takes their arguments as one value.
    let dom = match crate::parse_declarations::parse_declarations(
      "interface Probe { six(a: string, b: string, c: string, d: string, e: string, f: string): void; seven(a: string, b: string, c: string, d: string, e: string, f: string, g: string): void; }\n",
    ) {
      std::result::Result::Ok(dom) => dom,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    let table = match crate::read_exclusions::read_exclusions("deprecated = \"old\"\n", &dom) {
      std::result::Result::Ok(table) => table,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    let offered: std::result::Result<std::vec::Vec<std::string::String>, _> = super::owner_members(
      &dom,
      &[],
      &table,
      &std::collections::BTreeMap::new(),
      "Probe",
      &[],
    )
    .map(|members| {
      members
        .iter()
        .map(|member| std::string::String::from(member.rust()))
        .collect()
    });
    std::assert_eq!(
      offered,
      std::result::Result::Ok(std::vec![std::string::String::from("six")])
    );
  }

  #[test]
  fn a_shape_that_waits_is_not_offered_even_when_its_types_map() {
    // Test: an optional writable property, a generic method and a method with a `this` type are each not offered,
    // though every type they name maps; `plain` beside them is called, and so is `tail`, whose rest parameter is not
    // written as an array and is left out (`tail()`), as an unmapped trailing parameter is.
    // Justification: each shape that waits means something a plain member does not (a value that may be absent, a
    // type argument, a receiver type), and the vendored file today gives none of them a type that maps, so only this
    // test holds each guard to its rule until the mechanism for that shape lands. A rest parameter no longer waits
    // (the owner's ruling "Given or None", re-pinned by "Re-pin the two"); one the call cannot take is left out, and
    // a call without it is one TypeScript accepts.
    let dom = match crate::parse_declarations::parse_declarations(
      "interface Probe { maybe?: string; same<T>(a: string): void; bound(this: Probe, a: string): void; tail(...rest: string): void; plain(a: string): void; }\n",
    ) {
      std::result::Result::Ok(dom) => dom,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    let table = match crate::read_exclusions::read_exclusions("deprecated = \"old\"\n", &dom) {
      std::result::Result::Ok(table) => table,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    let offered: std::result::Result<std::vec::Vec<std::string::String>, _> = super::owner_members(
      &dom,
      &[],
      &table,
      &std::collections::BTreeMap::new(),
      "Probe",
      &[],
    )
    .map(|members| {
      members
        .iter()
        .map(|member| std::string::String::from(member.rust()))
        .collect()
    });
    std::assert_eq!(
      offered,
      std::result::Result::Ok(std::vec![
        std::string::String::from("tail"),
        std::string::String::from("plain")
      ])
    );
  }

  #[test]
  fn a_call_takes_its_trailing_parameters_up_to_the_first_that_does_not_map() {
    // Test: `scroll(x: number, y?: number, ...names: string[])` is a call of the required `x`, the optional `y` and
    // the rest `names`, leaving none waiting; `cut(a?: any, b?: string)` is a call of none, since `a` does not map and
    // ends them, so `a?` and `b?` wait; `late(a: any, b?: string)` is not offered, since a required parameter does
    // not map; and `join(...parts: string[])` is a call of the rest `parts` alone.
    // Justification: an optional or rest parameter may be left out, so the call stops at the first it cannot take,
    // which TypeScript accepts; a required one cannot be left out, so the method waits for its type.
    let dom = match crate::parse_declarations::parse_declarations(
      "interface Probe { scroll(x: number, y?: number, ...names: string[]): void; cut(a?: any, b?: string): void; late(a: any, b?: string): void; join(...parts: string[]): void; }\n",
    ) {
      std::result::Result::Ok(dom) => dom,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    let table = match crate::read_exclusions::read_exclusions("deprecated = \"old\"\n", &dom) {
      std::result::Result::Ok(table) => table,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    let names = |list: &[(std::string::String, crate::mapped_type::MappedType)]| {
      list
        .iter()
        .map(|(name, _)| name.as_str())
        .collect::<std::vec::Vec<&str>>()
        .join(", ")
    };
    let calls: std::result::Result<std::vec::Vec<std::string::String>, _> = super::owner_members(
      &dom,
      &[],
      &table,
      &std::collections::BTreeMap::new(),
      "Probe",
      &[],
    )
    .map(|members| {
      members
        .iter()
        .filter_map(|member| match member {
          crate::generated_member::GeneratedMember::Call {
            rust,
            parameters,
            trailing,
            ..
          } => std::option::Option::Some(std::format!(
            "{rust}: [{}] [{}] [{}] [{}]",
            names(parameters),
            names(&trailing.optional),
            names(trailing.rest.as_slice()),
            trailing.waiting.join(", ")
          )),
          _ => std::option::Option::None,
        })
        .collect()
    });
    std::assert_eq!(
      calls,
      std::result::Result::Ok(std::vec![
        std::string::String::from("scroll: [x] [y] [names] []"),
        std::string::String::from("cut: [] [] [] [a?, b?]"),
        std::string::String::from("join: [] [] [parts] []"),
      ])
    );
  }

  const INDEXED: &str = "interface Probe {\n    [index: number]: Node;\n    [name: string]: string;\n}\ninterface Nulls { [index: number]: Node | null; }\ninterface Wide { [index: number]: string | number | boolean; }\ninterface Old {\n    /** @deprecated */\n    [index: number]: string;\n}\ninterface Node { a: string; }\n";

  #[test]
  fn a_number_index_signature_of_a_mapped_non_null_type_is_an_index_read() {
    // Test: `Probe`'s `[index: number]: Node` (line 2) is an index read of `Node` with `Node`'s area, and its string
    // index signature gives nothing; `Nulls` (a nullable value), `Wide` (a union) and `Old` (deprecated) give none.
    // Justification: the read is `T | undefined`, which has no spelling when `T` is itself nullable; a value that
    // does not map has no marker to read as; a string key is not a run-time index into a list; and a deprecated
    // member is never generated.
    let dom = match crate::parse_declarations::parse_declarations(INDEXED) {
      std::result::Result::Ok(dom) => dom,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    let table = match crate::read_exclusions::read_exclusions("deprecated = \"old\"\n", &dom) {
      std::result::Result::Ok(table) => table,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    let places = std::collections::BTreeMap::from([(
      std::string::String::from("Node"),
      (
        std::string::String::from("crate::rust::dom::core::node::Node"),
        std::option::Option::Some(std::string::String::from("core")),
      ),
    )]);
    let lines: std::vec::Vec<&str> = INDEXED.lines().collect();
    let members = |owner: &str| super::owner_members(&dom, &lines, &table, &places, owner, &[]);
    std::assert_eq!(
      members("Probe"),
      std::result::Result::Ok(std::vec![crate::generated_member::GeneratedMember::Index {
        value: crate::mapped_type::MappedType {
          rust: std::string::String::from("crate::rust::dom::core::node::Node"),
          areas: std::collections::BTreeSet::from([std::string::String::from("core")]),
          nullable: false,
        },
        line: 2,
      }])
    );
    for owner in ["Nulls", "Wide", "Old"] {
      std::assert_eq!(
        members(owner),
        std::result::Result::Ok(std::vec::Vec::new()),
        "{owner}"
      );
    }
  }

  #[test]
  fn an_index_read_beside_a_member_named_index_is_refused() {
    // Test: an interface with both `[index: number]: string` and a method `index(name: string): string` is
    // `Members`, naming the method and the index signature.
    // Justification: both would be `index`, and one would hide the other.
    let dom = match crate::parse_declarations::parse_declarations(
      "interface Probe { [index: number]: string; index(name: string): string; }\n",
    ) {
      std::result::Result::Ok(dom) => dom,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    let table = match crate::read_exclusions::read_exclusions("deprecated = \"old\"\n", &dom) {
      std::result::Result::Ok(table) => table,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    std::assert_eq!(
      super::owner_members(
        &dom,
        &[],
        &table,
        &std::collections::BTreeMap::new(),
        "Probe",
        &[]
      ),
      std::result::Result::Err(crate::dom_gen_error::DomGenError::Members {
        reason: std::string::String::from(
          "`Probe.index` and `Probe.[number]` would both be `index`"
        ),
      })
    );
  }

  #[test]
  fn a_keyed_member_is_offered_beside_a_deprecated_overload_and_an_excluded_one_is_not() {
    // Test: `make`, keyed by the generated `ATagNameMap` beside a deprecated overload keyed by `OldTagNameMap` and an
    // untyped one, is offered as one keyed member; with `make` excluded as a call, nothing is.
    // Justification: `createElement` has exactly this shape, and its deprecated overload must not hide the keyed one;
    // an excluded call is a sink, which no form of the member may reach.
    let source = "interface ATagNameMap { \"a\": A; }\ninterface OldTagNameMap { \"x\": X; }\ninterface Probe {\n    make<K extends keyof ATagNameMap>(tag: K): ATagNameMap[K];\n    /** @deprecated */\n    make<K extends keyof OldTagNameMap>(tag: K): OldTagNameMap[K];\n    make(tag: string): A;\n}\n";
    let dom = match crate::parse_declarations::parse_declarations(source) {
      std::result::Result::Ok(dom) => dom,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    let lines: std::vec::Vec<&str> = source.lines().collect();
    let s = std::string::String::from;
    let places = std::iter::once((
      s("ATagNameMap"),
      (s("m::ATagNameMap"), std::option::Option::Some(s("core"))),
    ))
    .collect();
    let lookup = [s("ATagNameMap")];
    let offered = |exclusions: &str| {
      let table = match crate::read_exclusions::read_exclusions(exclusions, &dom) {
        std::result::Result::Ok(table) => table,
        std::result::Result::Err(error) => std::panic!("{error}"),
      };
      match super::owner_members(&dom, &lines, &table, &places, "Probe", &lookup) {
        std::result::Result::Ok(members) => members,
        std::result::Result::Err(error) => std::panic!("{error}"),
      }
    };
    let members = offered("deprecated = \"old\"\n");
    std::assert!(
      std::matches!(
        members.as_slice(),
        [crate::generated_member::GeneratedMember::Keyed { rust, line: 4, .. }] if rust == "make"
      ),
      "{members:?}"
    );
    std::assert_eq!(
      offered(
        "deprecated = \"old\"\n[[call]]\nowner = \"Probe\"\nmember = \"make\"\nreason = \"sink\"\n"
      ),
      std::vec::Vec::new()
    );
  }
  #[test]
  fn an_excluded_open_suppresses_every_overload() {
    // Test: with two reopened methods, a checked call exclusion removes both supplied widths.
    // Justification: applying policy after renaming would expose the excluded navigation capability.
    let source =
      "interface Document { open(): void; }\ninterface Document { open(url:string):void; }";
    let dom = crate::parse_declarations::parse_declarations(source).unwrap();
    let table=crate::read_exclusions::read_exclusions("deprecated = \"old\"\n[[call]]\nowner = \"Document\"\nmember = \"open\"\nreason = \"navigation\"",&dom).unwrap();
    assert!(
      super::owner_members(
        &dom,
        &source.lines().collect::<std::vec::Vec<_>>(),
        &table,
        &Default::default(),
        "Document",
        &[]
      )
      .unwrap()
      .is_empty()
    );
  }
  #[test]
  fn a_sink_name_is_refused_before_overload_naming() {
    // Test: another owner's HTML sink has two unlabelled, otherwise mappable signatures on Probe.
    // Justification: suffixing before applying the sink policy could expose the call or fail generation for a dead name.
    let source = "interface Sink { load(s:string): void; }\ninterface Probe { load(s:string):void; load(n:number):void; }";
    let dom = crate::parse_declarations::parse_declarations(source).unwrap();
    let table=crate::read_exclusions::read_exclusions("deprecated = \"old\"\n[[call]]\nowner = \"Sink\"\nmember = \"load\"\nreason = \"an HTML sink\"",&dom).unwrap();
    assert!(
      super::owner_members(
        &dom,
        &source.lines().collect::<std::vec::Vec<_>>(),
        &table,
        &Default::default(),
        "Probe",
        &[]
      )
      .unwrap()
      .is_empty()
    );
  }
  #[test]
  fn hiddens_write_takes_its_boolean_arm_and_its_read_is_not_offered() {
    // Test: `HTMLElement`'s `hidden: boolean | "until-found"` is offered as the write `set_hidden` only, beside the
    // read and write of `inert: boolean`; the same `hidden` on another owner is offered as neither.
    // Justification: a write narrowed to one arm takes only values lib accepts, so `set_hidden` is sound, while a read
    // narrowed to `boolean` would promise less than the element may hold; on an owner nobody listed, the union maps
    // to nothing.
    let offered = |owner: &str| {
      let dom = match crate::parse_declarations::parse_declarations(&std::format!(
        "interface {owner} {{ hidden: boolean | \"until-found\"; inert: boolean; }}\n"
      )) {
        std::result::Result::Ok(dom) => dom,
        std::result::Result::Err(error) => std::panic!("{error}"),
      };
      let table = match crate::read_exclusions::read_exclusions("deprecated = \"old\"\n", &dom) {
        std::result::Result::Ok(table) => table,
        std::result::Result::Err(error) => std::panic!("{error}"),
      };
      super::owner_members(
        &dom,
        &[],
        &table,
        &std::collections::BTreeMap::new(),
        owner,
        &[],
      )
      .map(|members| {
        members
          .iter()
          .map(|member| std::string::String::from(member.rust()))
          .collect::<std::vec::Vec<_>>()
      })
    };
    let names = |names: &[&str]| {
      std::result::Result::Ok(
        names
          .iter()
          .map(|name| std::string::String::from(*name))
          .collect::<std::vec::Vec<_>>(),
      )
    };
    std::assert_eq!(
      offered("HTMLElement"),
      names(&["set_hidden", "inert", "set_inert"])
    );
    std::assert_eq!(offered("SVGElement"), names(&["inert", "set_inert"]));
  }
}
