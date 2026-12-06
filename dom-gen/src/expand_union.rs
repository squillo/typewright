//! Expand transparent aliases before comparing the members of a union.
//!
//! Revision History
//! - 2026-11-29T03:08:18Z @AI(typewright-v1 TW-7 general unions, on the owner's ruling "Structural name (Recommended)"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Expand bare non-generic aliases in union and array arms. A recursive arm has no finite expansion.
pub(crate) fn expand_union<'a>(
  ty: &'a crate::lib_type::LibType,
  aliases: &'a std::collections::BTreeMap<std::string::String, crate::type_alias::TypeAlias>,
  active: &mut std::collections::BTreeSet<&'a str>,
) -> std::option::Option<crate::lib_type::LibType> {
  match ty {
    crate::lib_type::LibType::Reference { name, arguments }
      if arguments.is_empty()
        && let std::option::Option::Some(alias) = aliases.get(name)
        && alias.type_parameters.is_empty() =>
    {
      if !active.insert(name) {
        return std::option::Option::None;
      }
      let expanded = expand_union(&alias.ty, aliases, active);
      active.remove(name.as_str());
      expanded
    }
    crate::lib_type::LibType::Union(arms) => {
      std::option::Option::Some(crate::lib_type::LibType::Union(
        arms
          .iter()
          .map(|arm| expand_union(arm, aliases, active))
          .collect::<std::option::Option<_>>()?,
      ))
    }
    crate::lib_type::LibType::Array(element) => {
      std::option::Option::Some(crate::lib_type::LibType::Array(std::boxed::Box::new(
        expand_union(element, aliases, active)?,
      )))
    }
    other => std::option::Option::Some(other.clone()),
  }
}
