//! `class_members`: the statics of one class that its class read can offer today.
//!
//! A class's statics are the members of its constructor object, `declare var X: { ... }`. A read-only property or a
//! getter is a read and a method is a call, each generated when every type it names maps (`map_type`, `map_call`)
//! and it is none of these: a name declared more than once (an overloaded method, a getter with its setter); optional;
//! marked `@deprecated`; listed in the `static` exclusions of `dom-gen/exclusions.toml`; a constant
//! (`readonly ABORT_ERR: 20`), which `Block::class_constant` reads; a writable property (`prototype` is the one),
//! which a script does not assign; a construct or call signature. A method's optional and rest parameters are taken
//! as `map_call` gives them, as an interface's are. Two whose Rust names fold together are refused, since one would
//! hide the other.
//!
//! Revision History
//! - 2026-11-25T16:58:35Z @AI(typewright-v1 TW-7 (c) class reads): NEW.
//! - 2026-11-29T03:10:57Z @AI(typewright-v1 TW-7 general unions, on the owner's ruling "Structural name (Recommended)"): keep the unmappable test inputs wider than the supported primitive pairs.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The statics of the class `owner` of `dom` to generate, in the file's order, given the file's `lines`, the
/// `exclusions` and the marker `places` (as `map_type` takes them); none when `owner` has no constructor object.
pub fn class_members(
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
  let std::option::Option::Some(constructor) = dom.constructors.get(owner) else {
    return std::result::Result::Ok(std::vec::Vec::new());
  };
  let mut generated: std::vec::Vec<crate::generated_member::GeneratedMember> = std::vec::Vec::new();
  for member in &constructor.members {
    let crate::member_key::MemberKey::Name(name) = &member.key else {
      continue;
    };
    let excluded = exclusions
      .statics
      .iter()
      .any(|entry| entry.owner == owner && entry.member == *name);
    let declarations = constructor
      .members
      .iter()
      .filter(|other| other.key == member.key)
      .count();
    if excluded || declarations > 1 || crate::is_deprecated::is_deprecated(lines, member.line) {
      continue;
    }
    let rust = crate::fold_member_name::fold_member_name(name);
    let offered = match &member.kind {
      crate::member_kind::MemberKind::ReadonlyProperty {
        ty,
        optional: false,
      }
      | crate::member_kind::MemberKind::Getter { ty } => crate::map_type::map_type(dom, places, ty)
        .map(|ty| crate::generated_member::GeneratedMember::Read {
          rust,
          dom: name.clone(),
          ty,
          line: member.line,
        }),
      crate::member_kind::MemberKind::Method {
        signature,
        optional: false,
      } => {
        crate::map_call::map_call(dom, places, signature).map(|(parameters, returns, trailing)| {
          crate::generated_member::GeneratedMember::Call {
            rust,
            dom: name.clone(),
            parameters,
            returns,
            line: member.line,
            trailing,
          }
        })
      }
      _ => std::option::Option::None,
    };
    generated.extend(offered);
  }
  let mut seen = std::collections::BTreeMap::new();
  for member in &generated {
    if let std::option::Option::Some(other) = seen.insert(member.rust(), member.dom()) {
      return std::result::Result::Err(crate::dom_gen_error::DomGenError::Members {
        reason: std::format!(
          "the statics `{owner}.{other}` and `{owner}.{}` would both be `{}`",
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
  const SOURCE: &str = "interface Probe { }\ninterface Node { a: string; }\ndeclare var Probe: {\n    prototype: Probe;\n    new(): Probe;\n    readonly ZERO: 0;\n    readonly label: string;\n    readonly maybe?: string;\n    /** @deprecated */\n    readonly old: string;\n    readonly wide: string | number | boolean;\n    find(key: string): Node | null;\n    stop(): void;\n    over(a: string): void;\n    over(a: number): void;\n    pick<T>(a: T): T;\n    unsafe(markup: string): Node;\n    maybeRun?(): void;\n    get size(): number;\n    set size(value: number);\n    get count(): number;\n};\n";

  fn generated(
    source: &str,
    exclusions: &str,
    owner: &str,
  ) -> std::result::Result<
    std::vec::Vec<crate::generated_member::GeneratedMember>,
    crate::dom_gen_error::DomGenError,
  > {
    let dom = match crate::parse_declarations::parse_declarations(source) {
      std::result::Result::Ok(dom) => dom,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    let table = match crate::read_exclusions::read_exclusions(exclusions, &dom) {
      std::result::Result::Ok(table) => table,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    let places = std::collections::BTreeMap::from([(
      std::string::String::from("Node"),
      (
        std::string::String::from("N"),
        std::option::Option::Some(std::string::String::from("core")),
      ),
    )]);
    let lines: std::vec::Vec<&str> = source.lines().collect();
    super::class_members(&dom, &lines, &table, &places, owner)
  }

  #[test]
  fn only_mapped_undeprecated_unexcluded_single_statics_are_offered() {
    // Test: of `Probe`'s constructor object, the read `label` (line 7), the calls `find(key)` (line 12, giving
    // `Node | null`) and `stop()` (line 13), and the lone getter `count` (line 21) are offered; `prototype`, the construct signature, the constant `ZERO`,
    // the optional `maybe`, the deprecated `old`, the unmapped `wide`, the overloaded `over`, the generic `pick`, the
    // excluded `unsafe`, the optional method `maybeRun` and the getter with a setter `size` are not; a name with no
    // constructor object has no statics.
    // Justification: a static is generated exactly when the class has it in one mapped shape a script may use, so
    // each of these must be left out for its own reason, or the class would offer a member it does not have in that
    // shape, or one the exclusions keep out.
    let offered = match generated(
      SOURCE,
      "deprecated = \"old\"\n\n[[static]]\nowner = \"Probe\"\nmember = \"unsafe\"\nreason = \"html\"\n",
      "Probe",
    ) {
      std::result::Result::Ok(offered) => offered,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    let ty = |rust: &str, areas: &[&str], nullable: bool| crate::mapped_type::MappedType {
      rust: std::string::String::from(rust),
      areas: areas
        .iter()
        .map(|area| std::string::String::from(*area))
        .collect(),
      nullable,
    };
    std::assert_eq!(
      offered,
      [
        crate::generated_member::GeneratedMember::Read {
          rust: std::string::String::from("label"),
          dom: std::string::String::from("label"),
          ty: ty("crate::rust::ts_string::TsString", &[], false),
          line: 7,
        },
        crate::generated_member::GeneratedMember::Call {
          rust: std::string::String::from("find"),
          dom: std::string::String::from("find"),
          parameters: std::vec![(
            std::string::String::from("key"),
            ty("crate::rust::ts_string::TsString", &[], false)
          )],
          returns: ty("crate::rust::nullable::Nullable<N>", &["core"], true),
          line: 12,
          trailing: crate::trailing::Trailing::default(),
        },
        crate::generated_member::GeneratedMember::Call {
          rust: std::string::String::from("stop"),
          dom: std::string::String::from("stop"),
          parameters: std::vec::Vec::new(),
          returns: ty("crate::rust::ts_void::TsVoid", &[], false),
          line: 13,
          trailing: crate::trailing::Trailing::default(),
        },
        crate::generated_member::GeneratedMember::Read {
          rust: std::string::String::from("count"),
          dom: std::string::String::from("count"),
          ty: ty("crate::rust::ts_number::TsNumber", &[], false),
          line: 21,
        },
      ]
    );
    std::assert_eq!(
      generated(SOURCE, "deprecated = \"old\"\n", "Node"),
      std::result::Result::Ok(std::vec::Vec::new())
    );
  }

  #[test]
  fn two_statics_that_fold_to_one_name_are_refused() {
    // Test: `readonly fooBar: string` and `readonly foo_bar: string` on one constructor object are refused, naming
    // both and the Rust name they share.
    // Justification: two inherent methods of one name on the class's `Ex` do not compile, and silently dropping one
    // would hide a static the class has.
    std::assert_eq!(
      generated(
        "interface Probe { }\ndeclare var Probe: {\n    readonly fooBar: string;\n    readonly foo_bar: string;\n};\n",
        "deprecated = \"old\"\n",
        "Probe",
      ),
      std::result::Result::Err(crate::dom_gen_error::DomGenError::Members {
        reason: std::string::String::from(
          "the statics `Probe.fooBar` and `Probe.foo_bar` would both be `foo_bar`"
        ),
      })
    );
  }
}
