//! `render_constructors`: a class's checked constructor arguments, one public function per supplied width.
//!
//! Each call `constructor_selection` gives is an associated function of the class's marker,
//! `OfflineAudioContext::new_3(&channels, &length, &rate)`, that takes each argument as an `Ex` `Assignable` to its
//! parameter, as a member call does, and gives `CtorArgs<'s, Self>`: the operands in declared order with every read of
//! each, which only `Block::construct` turns into `new OfflineAudioContext(channels, length, rate)` (the owner's ruling
//! "Checked args to Block::construct (Recommended)"). The marker is `Constructed`, its own class, so the block reads
//! that class. Each function is gated on the areas its types need beyond its class's own.
//!
//! A class with one construct signature (the owner's rulings "Generate single ctors (Recommended)" and "Parameterized only
//! (Recommended)") is rendered under the heading `The constructor of`, each function documented as a single-signature
//! constructor, so its file earns `single_constructor_line` and not the overloaded constructors' line.
//!
//! Revision History
//! - 2026-11-29T21:37:10Z @AI(typewright-v1 TW-7 overloads slice 2, on the owner's ruling "Checked args to Block::construct (Recommended)"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-28T14:59:17Z @AI(typewright-v1 0.2.0 overlay constructors, on the owner's rulings "Generate single ctors (Recommended)" and "Parameterized only (Recommended)"): a class with one construct signature is rendered with a single-signature heading and doc, from the flag its caller passes, so its file earns its own revision line; an overloaded class renders as before.

/// The inherent impl of the class `lib`'s `marker` declaring the constructor `calls`, each with the areas its `cfg`
/// line names, and the marker's `Constructed` impl; nothing when there are none. A member that is not a call renders
/// nothing.
pub fn render_constructors(
  lib: &str,
  marker: &str,
  calls: &[(
    crate::generated_member::GeneratedMember,
    std::collections::BTreeSet<std::string::String>,
  )],
  single: bool,
) -> std::string::String {
  if calls.is_empty() {
    return std::string::String::new();
  }
  let (kind, heading) = if single {
    ("Single-signature constructor.", "constructor")
  } else {
    ("Supplied-width constructor.", "constructor overloads")
  };
  let mut functions = std::string::String::new();
  for (call, areas) in calls {
    if let crate::generated_member::GeneratedMember::Call {
      rust,
      parameters,
      line,
      ..
    } = call
    {
      let names: std::vec::Vec<&str> = parameters.iter().map(|(name, _)| name.as_str()).collect();
      let generics: std::string::String = parameters
        .iter()
        .enumerate()
        .map(|(index, (_, ty))| {
          std::format!(
            ", A{index}: crate::rust::assignable::Assignable<{}>",
            ty.rust
          )
        })
        .collect();
      let arguments: std::vec::Vec<std::string::String> = names
        .iter()
        .enumerate()
        .map(|(index, name)| std::format!("{name}: &crate::rust::ex::Ex<'s, A{index}>"))
        .collect();
      let operands: std::vec::Vec<std::string::String> = names
        .iter()
        .map(|name| std::format!("{name}.expr().clone()"))
        .collect();
      let reads: std::vec::Vec<std::string::String> = names
        .iter()
        .map(|name| std::format!("{name}.refs()"))
        .collect();
      let (operands, reads) = match reads.as_slice() {
        [] => (
          std::string::String::from("std::vec::Vec::new()"),
          std::string::String::from("&[]"),
        ),
        [one] => (
          std::format!("std::vec![{}]", operands.join(", ")),
          one.clone(),
        ),
        _ => (
          std::format!("std::vec![{}]", operands.join(", ")),
          std::format!("&[{}].concat()", reads.join(", ")),
        ),
      };
      functions.push_str(&std::format!(
        "/// `new {lib}({})` (lib.dom.d.ts line {line}). {kind}\n{}pub fn {rust}<'s{generics}>({}) -> crate::rust::ctor_args::CtorArgs<'s, Self> {{\ncrate::rust::ctor_args::CtorArgs::new({operands}, {reads})\n}}\n",
        names.join(", "),
        crate::render_cfg::render_cfg(areas),
        arguments.join(", ")
      ));
    }
  }
  std::format!(
    "\n// The {heading} of `{lib}`, each the arguments of one supplied width (`Block::construct`).\nimpl {marker} {{\n{functions}}}\n\nimpl crate::rust::constructed::Constructed for {marker} {{\ntype Class = Self;\n}}\n"
  )
}

#[cfg(test)]
mod tests {
  fn call(
    rust: &str,
    parameters: &[(&str, &str)],
    line: u32,
  ) -> crate::generated_member::GeneratedMember {
    crate::generated_member::GeneratedMember::Call {
      rust: std::string::String::from(rust),
      dom: std::string::String::from("new"),
      parameters: parameters
        .iter()
        .map(|(name, ty)| {
          (
            std::string::String::from(*name),
            crate::mapped_type::MappedType {
              rust: std::string::String::from(*ty),
              areas: std::collections::BTreeSet::new(),
              nullable: false,
            },
          )
        })
        .collect(),
      returns: crate::mapped_type::MappedType {
        rust: std::string::String::from("Ctx"),
        areas: std::collections::BTreeSet::new(),
        nullable: false,
      },
      line,
      trailing: crate::trailing::Trailing::default(),
    }
  }

  #[test]
  fn each_width_is_one_public_function_giving_its_classs_arguments_in_order() {
    // Test: no calls render nothing; a zero-, a one- and a three-argument call render one inherent impl of the
    // marker, each function public, documented as `new` of the lib name with its line, gated as its types are,
    // taking `Assignable` arguments and giving `CtorArgs<'s, Self>` of its operands and reads in order, then the
    // marker's `Constructed` impl naming itself.
    // Justification: these strings are the generated Rust: an operand out of order would construct a different
    // value, a read left out would escape the scope check, and a missing `Constructed` impl would leave the
    // arguments with no class to read.
    std::assert_eq!(super::render_constructors("OAC", "Ctx", &[], false), "");
    let rendered = super::render_constructors(
      "OAC",
      "Ctx",
      &[
        (call("new_0", &[], 3), std::collections::BTreeSet::new()),
        (
          call("new_1", &[("options", "Opts")], 4),
          std::iter::once(std::string::String::from("html")).collect(),
        ),
        (
          call("new_3", &[("a", "N"), ("b", "N"), ("c", "N")], 5),
          std::collections::BTreeSet::new(),
        ),
        (
          crate::generated_member::GeneratedMember::Index {
            value: crate::mapped_type::MappedType {
              rust: std::string::String::from("N"),
              areas: std::collections::BTreeSet::new(),
              nullable: false,
            },
            line: 6,
          },
          std::collections::BTreeSet::new(),
        ),
      ],
      false,
    );
    std::assert_eq!(
      rendered,
      "\n// The constructor overloads of `OAC`, each the arguments of one supplied width (`Block::construct`).\nimpl Ctx {\n/// `new OAC()` (lib.dom.d.ts line 3). Supplied-width constructor.\npub fn new_0<'s>() -> crate::rust::ctor_args::CtorArgs<'s, Self> {\ncrate::rust::ctor_args::CtorArgs::new(std::vec::Vec::new(), &[])\n}\n/// `new OAC(options)` (lib.dom.d.ts line 4). Supplied-width constructor.\n#[cfg(feature = \"dom-html\")]\npub fn new_1<'s, A0: crate::rust::assignable::Assignable<Opts>>(options: &crate::rust::ex::Ex<'s, A0>) -> crate::rust::ctor_args::CtorArgs<'s, Self> {\ncrate::rust::ctor_args::CtorArgs::new(std::vec![options.expr().clone()], options.refs())\n}\n/// `new OAC(a, b, c)` (lib.dom.d.ts line 5). Supplied-width constructor.\npub fn new_3<'s, A0: crate::rust::assignable::Assignable<N>, A1: crate::rust::assignable::Assignable<N>, A2: crate::rust::assignable::Assignable<N>>(a: &crate::rust::ex::Ex<'s, A0>, b: &crate::rust::ex::Ex<'s, A1>, c: &crate::rust::ex::Ex<'s, A2>) -> crate::rust::ctor_args::CtorArgs<'s, Self> {\ncrate::rust::ctor_args::CtorArgs::new(std::vec![a.expr().clone(), b.expr().clone(), c.expr().clone()], &[a.refs(), b.refs(), c.refs()].concat())\n}\n}\n\nimpl crate::rust::constructed::Constructed for Ctx {\ntype Class = Self;\n}\n"
    );
  }
}
