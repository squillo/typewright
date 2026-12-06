//! `normalize_type`: a type with its unions as sets, so `null | Element` and `Element | null` are one type.
//!
//! Unions are flattened, sorted and deduplicated through references, arrays and unions, which is where the types the
//! agreement check compares put them. A union of one member is that member.
//!
//! Revision History
//! - 2026-11-20T19:13:55Z @AI(typewright-v1 TW-7 step (a), on the owner's rulings "New dom-gen/ root", "Whole file, by area" and "Agreement check"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The order-free form of `ty`.
pub fn normalize_type(ty: &crate::lib_type::LibType) -> crate::lib_type::LibType {
  match ty {
    crate::lib_type::LibType::Union(members) => {
      let mut flat = std::vec::Vec::new();
      for member in members {
        match normalize_type(member) {
          crate::lib_type::LibType::Union(inner) => flat.extend(inner),
          other => flat.push(other),
        }
      }
      flat.sort();
      flat.dedup();
      match <[crate::lib_type::LibType; 1]>::try_from(flat) {
        std::result::Result::Ok([single]) => single,
        std::result::Result::Err(many) => crate::lib_type::LibType::Union(many),
      }
    }
    crate::lib_type::LibType::Reference { name, arguments } => {
      crate::lib_type::LibType::Reference {
        name: name.clone(),
        arguments: arguments.iter().map(normalize_type).collect(),
      }
    }
    crate::lib_type::LibType::Array(element) => {
      crate::lib_type::LibType::Array(std::boxed::Box::new(normalize_type(element)))
    }
    other => other.clone(),
  }
}

#[cfg(test)]
mod tests {
  fn named(
    name: &str,
    arguments: std::vec::Vec<crate::lib_type::LibType>,
  ) -> crate::lib_type::LibType {
    crate::lib_type::LibType::Reference {
      name: std::string::String::from(name),
      arguments,
    }
  }

  #[test]
  fn unions_compare_as_sets_at_every_depth_the_check_reads() {
    // Test: `null | A` and `A | null` normalize alike; `A | (B | A)` is `A | B`; `A | A` is `A`; and a union inside a
    // reference argument and inside an array is normalized too.
    // Justification: the hand spells `Nullable<Element>` and the file `Element | null`; order is not a type fact.
    let null = crate::lib_type::LibType::Keyword(crate::keyword::Keyword::Null);
    let a = named("A", std::vec::Vec::new());
    let b = named("B", std::vec::Vec::new());
    let union =
      |members: std::vec::Vec<crate::lib_type::LibType>| crate::lib_type::LibType::Union(members);
    std::assert_eq!(
      super::normalize_type(&union(std::vec![null.clone(), a.clone()])),
      super::normalize_type(&union(std::vec![a.clone(), null.clone()]))
    );
    std::assert_eq!(
      super::normalize_type(&union(std::vec![
        a.clone(),
        union(std::vec![b.clone(), a.clone()])
      ])),
      super::normalize_type(&union(std::vec![a.clone(), b.clone()]))
    );
    std::assert_eq!(
      super::normalize_type(&union(std::vec![a.clone(), a.clone()])),
      a
    );
    std::assert_eq!(
      super::normalize_type(&named(
        "P",
        std::vec![union(std::vec![b.clone(), a.clone()])]
      )),
      named("P", std::vec![union(std::vec![a.clone(), b.clone()])])
    );
    std::assert_eq!(
      super::normalize_type(&crate::lib_type::LibType::Array(std::boxed::Box::new(
        union(std::vec![b.clone(), a.clone()])
      ))),
      crate::lib_type::LibType::Array(std::boxed::Box::new(union(std::vec![a, b])))
    );
  }
}
