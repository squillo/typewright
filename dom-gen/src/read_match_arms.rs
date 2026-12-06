//! `read_match_arms`: a `match self` of enum variants to literals, as a table.
//!
//! `DomInterface::text` and `DomInterface::is_node` are written `match self { DomInterface::A | DomInterface::B =>
//! literal, .. }`. Each variant gets the value of the first arm that names it, as Rust's match does.
//!
//! Revision History
//! - 2026-11-20T19:13:55Z @AI(typewright-v1 TW-7 step (a), on the owner's rulings "New dom-gen/ root", "Whole file, by area" and "Agreement check"): NEW.
//! - 2026-11-21T01:08:15Z @AI(typewright-v1 TW-7 step (b), on the owner's rulings "Refuse every lib name" and "Two tables"): an arm whose pattern binds a variant's field (`DomInterface::Lib(class) => …`) is skipped: that variant holds a generated table, which `tests/fresh.rs` checks.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Each variant named in `function`'s trailing `match` with its arm's literal, or nothing if the body is not such a
/// match or an arm is not variant paths to a literal `value` reads.
pub fn read_match_arms<T>(
  function: &syn::ImplItemFn,
  value: fn(&syn::Lit) -> std::option::Option<T>,
) -> std::option::Option<std::collections::BTreeMap<std::string::String, T>>
where
  T: Clone,
{
  let std::option::Option::Some(syn::Expr::Match(matched)) =
    crate::syn_trailing_expr::syn_trailing_expr(function)
  else {
    return std::option::Option::None;
  };
  let mut table = std::collections::BTreeMap::new();
  for arm in &matched.arms {
    if std::matches!(arm.pat, syn::Pat::TupleStruct(_)) {
      continue;
    }
    let syn::Expr::Lit(literal) = arm.body.as_ref() else {
      return std::option::Option::None;
    };
    let answer = value(&literal.lit)?;
    let cases: std::vec::Vec<&syn::Pat> = match &arm.pat {
      syn::Pat::Or(alternatives) => alternatives.cases.iter().collect(),
      single => std::vec![single],
    };
    for case in cases {
      let syn::Pat::Path(path) = case else {
        return std::option::Option::None;
      };
      let variant = path.path.segments.last()?.ident.to_string();
      table.entry(variant).or_insert_with(|| answer.clone());
    }
  }
  std::option::Option::Some(table)
}

#[cfg(test)]
mod tests {
  fn flags(
    body: &str,
  ) -> std::option::Option<std::collections::BTreeMap<std::string::String, bool>> {
    match syn::parse_str::<syn::ImplItemFn>(&std::format!(
      "const fn is_node(self) -> bool {{ {body} }}"
    )) {
      std::result::Result::Ok(function) => {
        super::read_match_arms(&function, |literal| match literal {
          syn::Lit::Bool(flag) => std::option::Option::Some(flag.value),
          _ => std::option::Option::None,
        })
      }
      std::result::Result::Err(error) => std::panic!("{body}: {error}"),
    }
  }

  #[test]
  fn variants_map_to_their_first_arms_literal() {
    // Test: `D::A | D::B => true, D::C => false, D::A => false` maps A and B to true (A's first arm wins) and C to
    // false; a body that is not a trailing match, an arm whose body is not a literal or not a bool, and an arm whose
    // pattern is not a path are nothing.
    // Justification: `is_node` and `text` are checked per variant through this table; a variant given another
    // arm's value would check the wrong fact.
    let table = flags("match self { D::A | D::B => true, D::C => false, D::A => false }");
    let expected: std::collections::BTreeMap<std::string::String, bool> =
      [("A", true), ("B", true), ("C", false)]
        .into_iter()
        .map(|(variant, flag)| (std::string::String::from(variant), flag))
        .collect();
    std::assert_eq!(table, std::option::Option::Some(expected));
    for refused in [
      "true",
      "match self { D::A => f() }",
      "match self { D::A => 1 }",
      "match self { _ => true }",
      "match self { D::A | _ => true }",
      "match self { D::A => true };",
    ] {
      std::assert_eq!(flags(refused), std::option::Option::None, "{refused}");
    }
  }

  #[test]
  fn an_arm_over_a_variant_with_a_field_is_skipped() {
    // Test: `D::A => true, D::Lib(class) => class.flag(), D::B => false` maps A to true and B to false, and has no
    // entry for `Lib`.
    // Justification: `DomInterface::Lib` holds the generated `LibClass` and answers through it; the hand table is the
    // unit variants, and refusing the whole fn because of the delegating arm would stop the agreement check.
    let table = flags("match self { D::A => true, D::Lib(class) => class.flag(), D::B => false }");
    let expected: std::collections::BTreeMap<std::string::String, bool> = [
      (std::string::String::from("A"), true),
      (std::string::String::from("B"), false),
    ]
    .into_iter()
    .collect();
    std::assert_eq!(table, std::option::Option::Some(expected));
  }
}
