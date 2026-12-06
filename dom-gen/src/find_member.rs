//! `find_member`: the interface that declares a member for a receiver, and that member's declarations.
//!
//! The receiver first, then its `ancestors` breadth first: the first interface declaring the name is the one whose
//! declaration TypeScript resolves (a nearer declaration shadows a farther one), and every declaration of it there is
//! returned, so a method's overloads stay together.
//!
//! Revision History
//! - 2026-11-20T19:13:55Z @AI(typewright-v1 TW-7 step (a), on the owner's rulings "New dom-gen/ root", "Whole file, by area" and "Agreement check"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The name of the interface that declares `name` for a value of interface `receiver`, with its declarations
/// (members keyed by that identifier or that string), or nothing if no interface on the way declares it.
pub fn find_member<'d>(
  declarations: &'d crate::declarations::Declarations,
  receiver: &str,
  name: &str,
) -> std::option::Option<(
  std::string::String,
  std::vec::Vec<&'d crate::member::Member>,
)> {
  let mut walk = std::vec![std::string::String::from(receiver)];
  walk.extend(crate::ancestors::ancestors(declarations, receiver));
  walk.into_iter().find_map(|owner| {
    let interface = declarations.interfaces.get(&owner)?;
    let found: std::vec::Vec<&crate::member::Member> = interface
      .members
      .iter()
      .filter(|member| match &member.key {
        crate::member_key::MemberKey::Name(key) | crate::member_key::MemberKey::Text(key) => {
          key == name
        }
        crate::member_key::MemberKey::Symbol(_) | crate::member_key::MemberKey::Unnamed => false,
      })
      .collect();
    (!found.is_empty()).then_some((owner, found))
  })
}

#[cfg(test)]
mod tests {
  #[test]
  fn the_nearest_declaration_wins_with_all_its_overloads() {
    // Test: C extends B extends A; A and B both declare `m` (B twice), C declares `"t"`: `m` on C is B's two
    // declarations; `t` on C is C's; `a` (only on A) is A's; a symbol member named `iterator` is not `iterator`;
    // an absent name and an unknown receiver are nothing.
    // Justification: a hand member's owner is checked against this answer; a farther declaration would hide a
    // narrowing the nearer one makes, and a lost overload could make a hand call look unmatched.
    match crate::parse_declarations::parse_declarations(
      "interface A { m(): void; a: number; [Symbol.iterator](): void; }\ninterface B extends A { m(): void; m(x: number): void; }\ninterface C extends B { \"t\": number; }\n",
    ) {
      std::result::Result::Ok(declarations) => {
        let lines = |found: std::option::Option<(
          std::string::String,
          std::vec::Vec<&crate::member::Member>,
        )>| {
          found.map(|(owner, members)| {
            (
              owner,
              members
                .iter()
                .map(|member| member.line)
                .collect::<std::vec::Vec<_>>(),
            )
          })
        };
        std::assert_eq!(
          lines(super::find_member(&declarations, "C", "m")),
          std::option::Option::Some((std::string::String::from("B"), std::vec![2, 2]))
        );
        std::assert_eq!(
          lines(super::find_member(&declarations, "C", "t")),
          std::option::Option::Some((std::string::String::from("C"), std::vec![3]))
        );
        std::assert_eq!(
          lines(super::find_member(&declarations, "C", "a")),
          std::option::Option::Some((std::string::String::from("A"), std::vec![1]))
        );
        std::assert_eq!(
          lines(super::find_member(&declarations, "C", "iterator")),
          std::option::Option::None
        );
        std::assert_eq!(
          lines(super::find_member(&declarations, "C", "absent")),
          std::option::Option::None
        );
        std::assert_eq!(
          lines(super::find_member(&declarations, "Nowhere", "m")),
          std::option::Option::None
        );
      }
      std::result::Result::Err(error) => std::panic!("{error}"),
    }
  }
}
