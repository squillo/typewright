//! `ancestors`: every interface an interface extends, directly or not.
//!
//! Revision History
//! - 2026-11-20T19:13:55Z @AI(typewright-v1 TW-7 step (a), on the owner's rulings "New dom-gen/ root", "Whole file, by area" and "Agreement check"): NEW.
//! - 2026-11-21T00:40:48Z @AI(typewright-v1 TW-7 step (a), mutation review): a test that a nearer level is listed before a deeper one across branches (kills DG156).
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The proper ancestors of the interface `name`, breadth first in `extends` order, each once. A heritage that names
/// no interface of `declarations` (`Error`, from the ES library) is listed and not walked further.
pub fn ancestors(
  declarations: &crate::declarations::Declarations,
  name: &str,
) -> std::vec::Vec<std::string::String> {
  let mut found: std::vec::Vec<std::string::String> = std::vec::Vec::new();
  let mut queue = std::collections::VecDeque::from([std::string::String::from(name)]);
  while let std::option::Option::Some(next) = queue.pop_front() {
    let std::option::Option::Some(interface) = declarations.interfaces.get(&next) else {
      continue;
    };
    for heritage in &interface.extends {
      if heritage.name != name && !found.contains(&heritage.name) {
        found.push(heritage.name.clone());
        queue.push_back(heritage.name.clone());
      }
    }
  }
  found
}

#[cfg(test)]
mod tests {
  #[test]
  fn the_walk_is_breadth_first_once_each_and_stops_at_an_undeclared_name() {
    // Test: D extends B, C; B extends A, Error; C extends A: the ancestors of D are B, C, A, Error (A once); an
    // interface extending itself through a cycle does not list itself; an undeclared name has none.
    // Justification: the agreement check proves subtyping and finds a member's owner through this walk; a missed
    // level is a false refusal, and a repeated or self-listed name a false "subset".
    match crate::parse_declarations::parse_declarations(
      "interface A {}\ninterface B extends A, Error {}\ninterface C extends A {}\ninterface D extends B, C {}\ninterface X extends Y {}\ninterface Y extends X {}\n",
    ) {
      std::result::Result::Ok(declarations) => {
        std::assert_eq!(
          super::ancestors(&declarations, "D"),
          ["B", "C", "A", "Error"]
        );
        std::assert_eq!(super::ancestors(&declarations, "X"), ["Y"]);
        std::assert!(super::ancestors(&declarations, "Nowhere").is_empty());
      }
      std::result::Result::Err(error) => std::panic!("{error}"),
    }
  }

  #[test]
  fn a_nearer_level_is_listed_before_a_deeper_one_whatever_the_branch() {
    // Test: D extends B, C; B extends A; C extends E: the ancestors of D are B, C, A, E, so B's parent A comes before
    // C's parent E, and both after the level B, C.
    // Justification: the nearest owner of a member is found by walking this list in order; a depth-first walk would
    // list E before A, and a member both declare would be read from the farther one.
    match crate::parse_declarations::parse_declarations(
      "interface A {}\ninterface E {}\ninterface B extends A {}\ninterface C extends E {}\ninterface D extends B, C {}\n",
    ) {
      std::result::Result::Ok(declarations) => {
        std::assert_eq!(super::ancestors(&declarations, "D"), ["B", "C", "A", "E"]);
      }
      std::result::Result::Err(error) => std::panic!("{error}"),
    }
  }
}
