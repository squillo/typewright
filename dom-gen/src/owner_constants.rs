//! `owner_constants`: the constants a marker holds (TW-7 (c) constants).
//!
//! A constant is a `readonly` property of a numeric literal type (`MemberKind::Constant`): `readonly ELEMENT_NODE: 1;`.
//! lib.dom.d.ts declares one on an interface, where a value of the type reads it (`node.ELEMENT_NODE`), on the
//! interface's `declare var` constructor object, where the class reads it (`Node.ELEMENT_NODE`), or on both. The
//! owner's marker holds one associated const per name, which both reads share (`DomConstant`). That is sound only
//! where the two sides agree, so an owner with a class is refused unless:
//!
//! - each constant its interface declares, its class declares too, with the same value; and
//! - each constant its class declares, its interface or an ancestor's declares too, with the same value, so a value
//!   of the type has it (`WebGLRenderingContext`'s 297 class constants are its `WebGLRenderingContextBase`'s).
//!
//! lib.dom.d.ts passes both for every owner. An owner with no class (a mixin, a WebGL extension) holds its
//! interface's constants, which only a value reads. The constants come in the file's order, the interface's first and
//! then those only the class declares, each with the line that declares it. A deprecated constant is left out, as a
//! deprecated member is; none is marked today.
//!
//! The Rust name is the file's, upper-cased: rustc's `non_upper_case_globals` warns on an associated const with a
//! lower-case letter, and no `allow` is permitted, so `FLOAT_MAT2x3` is `FLOAT_MAT2X3` (40 names). Two names of one
//! owner that upper-case to one are refused, since one const would hide the other.
//!
//! Revision History
//! - 2026-11-24T16:05:04Z @AI(typewright-v1 TW-7 (c) constants, on the owner's rulings "Read by name" and "Upper-case it"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The constants of the marker of `owner` in `dom`, given the file's `lines`.
pub fn owner_constants(
  dom: &crate::declarations::Declarations,
  lines: &[&str],
  owner: &str,
) -> std::result::Result<
  std::vec::Vec<crate::generated_constant::GeneratedConstant>,
  crate::dom_gen_error::DomGenError,
> {
  let constants = |members: &[crate::member::Member]| {
    members
      .iter()
      .filter_map(|member| match (&member.key, &member.kind) {
        (
          crate::member_key::MemberKey::Name(name),
          crate::member_kind::MemberKind::Constant {
            value: crate::literal::Literal::Number(text),
          },
        ) => std::option::Option::Some((name.clone(), text.clone(), member.line)),
        _ => std::option::Option::None,
      })
      .collect::<std::vec::Vec<(std::string::String, std::string::String, u32)>>()
  };
  let has = |list: &[(std::string::String, std::string::String, u32)], name: &str, value: &str| {
    list
      .iter()
      .any(|(other, text, _)| other == name && text == value)
  };
  let mut found = dom
    .interfaces
    .get(owner)
    .map(|interface| constants(&interface.members))
    .unwrap_or_default();
  if let std::option::Option::Some(constructor) = dom.constructors.get(owner) {
    let class = constants(&constructor.members);
    if let std::option::Option::Some((name, value, _)) = found
      .iter()
      .find(|(name, value, _)| !has(&class, name, value))
    {
      return std::result::Result::Err(crate::dom_gen_error::DomGenError::Members {
        reason: std::format!(
          "`{owner}.{name}: {value}` is declared on its instances but not on its class"
        ),
      });
    }
    let inherited: std::vec::Vec<(std::string::String, std::string::String, u32)> =
      crate::ancestors::ancestors(dom, owner)
        .iter()
        .filter_map(|ancestor| dom.interfaces.get(ancestor))
        .flat_map(|interface| constants(&interface.members))
        .collect();
    for (name, value, line) in class {
      if has(&found, &name, &value) {
        continue;
      }
      if !has(&inherited, &name, &value) {
        return std::result::Result::Err(crate::dom_gen_error::DomGenError::Members {
          reason: std::format!(
            "`{owner}.{name}: {value}` is declared on its class but not on its instances"
          ),
        });
      }
      found.push((name, value, line));
    }
  }
  let mut seen: std::collections::BTreeMap<std::string::String, std::string::String> =
    std::collections::BTreeMap::new();
  let mut generated = std::vec::Vec::new();
  for (name, value, line) in found {
    if crate::is_deprecated::is_deprecated(lines, line) {
      continue;
    }
    let rust = name.to_ascii_uppercase();
    if let std::option::Option::Some(other) = seen.insert(rust.clone(), name.clone()) {
      return std::result::Result::Err(crate::dom_gen_error::DomGenError::Members {
        reason: std::format!("`{owner}.{other}` and `{owner}.{name}` would both be `{rust}`"),
      });
    }
    generated.push(crate::generated_constant::GeneratedConstant {
      rust,
      dom: name,
      value,
      line,
    });
  }
  std::result::Result::Ok(generated)
}

#[cfg(test)]
mod tests {
  const SOURCE: &str = "interface Base {\n    readonly INHERITED: 0x10;\n}\ninterface Probe extends Base {\n    readonly ONE: 1;\n    readonly MAT2x3: 0x8B65;\n    readonly MINUS: -1;\n    readonly kind: \"file\";\n    readonly maybe?: 2;\n    count: 3;\n    readonly name: string;\n    /** @deprecated */\n    readonly OLD: 4;\n}\ndeclare var Probe: {\n    prototype: Probe;\n    new(): Probe;\n    readonly ONE: 1;\n    readonly MAT2x3: 0x8B65;\n    readonly MINUS: -1;\n    readonly OLD: 4;\n    readonly INHERITED: 0x10;\n};\ninterface Mixin {\n    readonly MIXED: 2;\n}\n";

  fn constants(
    source: &str,
    owner: &str,
  ) -> std::result::Result<
    std::vec::Vec<(
      std::string::String,
      std::string::String,
      std::string::String,
      u32,
    )>,
    crate::dom_gen_error::DomGenError,
  > {
    let dom = match crate::parse_declarations::parse_declarations(source) {
      std::result::Result::Ok(dom) => dom,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    let lines: std::vec::Vec<&str> = source.lines().collect();
    super::owner_constants(&dom, &lines, owner).map(|found| {
      found
        .into_iter()
        .map(|constant| (constant.rust, constant.dom, constant.value, constant.line))
        .collect()
    })
  }

  fn row(
    rust: &str,
    dom: &str,
    value: &str,
    line: u32,
  ) -> (
    std::string::String,
    std::string::String,
    std::string::String,
    u32,
  ) {
    (
      std::string::String::from(rust),
      std::string::String::from(dom),
      std::string::String::from(value),
      line,
    )
  }

  #[test]
  fn a_class_and_its_instances_share_each_constant_once_in_the_files_order() {
    // Test: `Probe` holds `ONE`, `MAT2X3` (the file's `MAT2x3`), `MINUS` (`-1`) at their interface lines 5 to 7, then
    // `INHERITED`, which only its class declares and its ancestor `Base` declares for its instances, at the class's
    // line 22. Not held: a readonly string literal, an optional and a writable numeric literal (properties, not
    // constants), a string property, and the deprecated `OLD`. The classless `Mixin` holds `MIXED`; `Base` holds
    // `INHERITED` at line 2; an owner the file does not declare holds none.
    // Justification: a constant on both sides is one const, or the marker would declare it twice (E0592); a class's
    // constant its instances reach only through an ancestor is still one a value has (the shape of
    // `WebGLRenderingContext`); a value's text is what the doc quotes, sign and hex kept; and a property that is not a
    // constant must not become one.
    std::assert_eq!(
      constants(SOURCE, "Probe"),
      std::result::Result::Ok(std::vec![
        row("ONE", "ONE", "1", 5),
        row("MAT2X3", "MAT2x3", "0x8B65", 6),
        row("MINUS", "MINUS", "-1", 7),
        row("INHERITED", "INHERITED", "0x10", 22),
      ])
    );
    std::assert_eq!(
      constants(SOURCE, "Mixin"),
      std::result::Result::Ok(std::vec![row("MIXED", "MIXED", "2", 25)])
    );
    std::assert_eq!(
      constants(SOURCE, "Base"),
      std::result::Result::Ok(std::vec![row("INHERITED", "INHERITED", "0x10", 2)])
    );
    std::assert_eq!(
      constants(SOURCE, "Missing"),
      std::result::Result::Ok(std::vec::Vec::new())
    );
  }

  #[test]
  fn a_class_and_its_instances_that_disagree_on_a_constant_are_refused() {
    // Test: an instance constant the class lacks (`P.B: 2`), one the class declares with another value (`P.A: 1`
    // against `2`), and a class constant no instance reaches (`P.C: 3`) are each `Members`, naming the owner, the
    // constant, its value and the side that has it.
    // Justification: one const serves the class read and the value read, so a constant only one side has would
    // print a read TypeScript refuses (`P.B` is `undefined` on the class), and one with two values would print
    // either value for both; lib.dom.d.ts has none, so only this test holds each refusal.
    let refused = |reason: &str| {
      std::result::Result::Err(crate::dom_gen_error::DomGenError::Members {
        reason: std::string::String::from(reason),
      })
    };
    std::assert_eq!(
      constants(
        "interface P {\n    readonly A: 1;\n    readonly B: 2;\n}\ndeclare var P: {\n    readonly A: 1;\n};\n",
        "P"
      ),
      refused("`P.B: 2` is declared on its instances but not on its class")
    );
    std::assert_eq!(
      constants(
        "interface P {\n    readonly A: 1;\n}\ndeclare var P: {\n    readonly A: 2;\n};\n",
        "P"
      ),
      refused("`P.A: 1` is declared on its instances but not on its class")
    );
    std::assert_eq!(
      constants(
        "interface P {\n    readonly A: 1;\n}\ndeclare var P: {\n    readonly A: 1;\n    readonly C: 3;\n};\n",
        "P"
      ),
      refused("`P.C: 3` is declared on its class but not on its instances")
    );
  }

  #[test]
  fn two_constants_that_upper_case_to_one_name_are_refused() {
    // Test: `Ax` beside `AX` on one interface is `Members`, naming both and the Rust name `AX` they share.
    // Justification: one associated const for two constants would make one of them unreachable; lib.dom.d.ts has no
    // such pair, so only this test holds the refusal.
    std::assert_eq!(
      constants(
        "interface P {\n    readonly Ax: 1;\n    readonly AX: 2;\n}\n",
        "P"
      ),
      std::result::Result::Err(crate::dom_gen_error::DomGenError::Members {
        reason: std::string::String::from("`P.Ax` and `P.AX` would both be `AX`"),
      })
    );
  }
}
