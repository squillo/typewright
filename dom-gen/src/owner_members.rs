//! `owner_members`: the members one interface declares that its member trait can offer today.
//!
//! A member is offered when every type it names maps (`map_type`), and it is none of these: marked `@deprecated`
//! (a getter's mark covers its setter); excluded in `dom-gen/exclusions.toml` (a `write` entry drops only the write);
//! optional; a method with overloads, type parameters, a `this` type, or an optional or rest parameter; a method of
//! more than six parameters (with `&self` past the seven arguments clippy allows a function); a constant. Each of
//! those waits for its mechanism or its ruling. A writable property gives a read and a write (`set_` and its
//! name); a getter and setter pair gives the same. Two offered members whose Rust names fold together are refused,
//! since one would hide the other.
//!
//! Revision History
//! - 2026-11-21T14:33:06Z @AI(PRD-875-EXT TW-7 (c)-2, on Scott's rulings "Traits + prelude", "Exclude them too" and "Generated pub use file"): NEW.

/// The members of the interface `owner` of `dom` to generate, in the file's order, given the file's `lines`, the
/// `exclusions` and the marker `places` (as `map_type` takes them).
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
        member.key == crate::member_key::MemberKey::Name(std::string::String::from(name))
      })
      .collect();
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
      && let std::option::Option::Some(ty) = write.and_then(map)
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
      && signature.type_parameters.is_empty()
      && signature.this.is_none()
      && signature.parameters.len() <= 6
      && signature
        .parameters
        .iter()
        .all(|parameter| !parameter.optional && !parameter.rest)
    {
      let parameters: std::option::Option<
        std::vec::Vec<(std::string::String, crate::mapped_type::MappedType)>,
      > = signature
        .parameters
        .iter()
        .map(|parameter| {
          map(&parameter.ty).map(|ty| {
            (
              crate::fold_member_name::fold_member_name(&parameter.name),
              ty,
            )
          })
        })
        .collect();
      let returns = match &signature.returns {
        crate::lib_type::LibType::Keyword(crate::keyword::Keyword::Void) => {
          std::option::Option::Some(crate::mapped_type::MappedType {
            rust: std::string::String::from("crate::rust::ts_void::TsVoid"),
            areas: std::collections::BTreeSet::new(),
            nullable: false,
          })
        }
        other => map(other),
      };
      if let (std::option::Option::Some(parameters), std::option::Option::Some(returns)) =
        (parameters, returns)
      {
        generated.push(crate::generated_member::GeneratedMember::Call {
          rust: rust.clone(),
          dom: std::string::String::from(name),
          parameters,
          returns,
          line,
        });
      }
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
  const SOURCE: &str = "interface Probe {\n    readonly id: string;\n    title: string;\n    get size(): number;\n    set size(value: number);\n    type: string;\n    readonly maybe?: string;\n    /** @deprecated */\n    old: string;\n    /** @deprecated */\n    get gone(): string;\n    set gone(value: string);\n    readonly ZERO: 0;\n    has(key: string, deep: boolean): boolean;\n    stop(): void;\n    over(a: string): void;\n    over(a: number): void;\n    pick<T>(a: T): T;\n    tail(...rest: string[]): void;\n    maybeArg(a?: string): void;\n    optionalMethod?(): void;\n    find(key: string): Node | null;\n    wide(a: string | number): void;\n    html: string;\n    run(code: string): void;\n    readonly wider: string | number;\n}\ninterface Node { a: string; }\n";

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
    super::owner_members(&dom, &lines, &table, &places, "Probe")
  }

  #[test]
  fn only_mapped_undeprecated_unexcluded_single_members_are_offered() {
    // Test: with `html`'s write and `run` excluded, the offered members are, in order: `id` (a read), `title` and
    // `size` (a read and a write each, the second from a getter and setter), `type` (`type_` and `set_type`),
    // `has` (two parameters), `stop` (void), `find` (a nullable marker), and `html`'s read. Not offered: an optional
    // property, two deprecated members (one a getter, which takes its setter with it), a constant, an overload, a
    // generic, a rest parameter, an optional parameter, an optional method, a parameter or a property of a union
    // type, and the excluded call.
    // Justification: each skipped kind waits for a mechanism or a ruling, and an excluded write is a sink.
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
              | crate::generated_member::GeneratedMember::Call { line, .. } => *line,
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
        "Missing"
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
        "Probe"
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
    // Test: an optional writable property, a generic method, a method with a `this` type and a method whose rest
    // parameter's type maps are each not offered, though every type they name maps; `plain` beside them is called.
    // Justification: each shape means something a plain member does not (a value that may be absent, a type
    // argument, a receiver type, a spread), and the vendored file today gives none of them a type that maps, so
    // only this test holds each guard to its rule until the mechanism for that shape lands.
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
    )
    .map(|members| {
      members
        .iter()
        .map(|member| std::string::String::from(member.rust()))
        .collect()
    });
    std::assert_eq!(
      offered,
      std::result::Result::Ok(std::vec![std::string::String::from("plain")])
    );
  }
}
