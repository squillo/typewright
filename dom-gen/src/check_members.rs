//! `check_members`: each hand member against the member it reaches.
//!
//! For a member `m` of the marker `O` (naming the lib interface `L`), reaching the lib member `name`:
//! - `O::m name`: `m` is the naming rule's name for `name` (`set_` and it for a write);
//! - `O::m owner`: `L` declares `name` itself (`find_member`); a farther declaring interface is `owner-subtype`
//!   (it is an ancestor of `L` by the walk), and also `redeclared` when an identical hand member sits on a hand
//!   ancestor of `O` that names the declaring interface;
//! - `O::m access`: the declaration can be reached that way: a call reaches a method that is not optional, a read a
//!   property, getter or constant, a write a writable property or setter;
//! - a read's `return` is the declaration's type (`| undefined` for an optional property);
//! - a write's `parameter 1` is the declaration's type, or a subtype of it (`parameter-subtype`);
//! - a call is matched to an overload whose arity admits its argument count (trailing optional parameters omitted, a
//!   rest parameter never filled) and whose return is the hand's, preferring one whose parameters are all the hand's
//!   over one whose parameters merely take them; defaulted type parameters are substituted. Its `parameter i`
//!   facts are then each exact or `parameter-subtype`, and its `return` agrees. With no such overload, `signature`
//!   fails.
//!
//! A generic owner (`TsMap<T>`, `generic_owners`) names its type parameters as themselves, and each lib type is read on
//! its instantiation (`instantiated`): `this` is `Map<string, T>`, and the receiver's own `K` and `V` are `string` and `T`.
//!
//! Revision History
//! - 2026-11-20T19:13:55Z @AI(typewright-v1 TW-7 step (a), on the owner's rulings "New dom-gen/ root", "Whole file, by area" and "Agreement check"): NEW.
//! - 2026-11-21T00:43:54Z @AI(typewright-v1 TW-7 step (a), mutation review): a test that a constant, a reordered union and each arity bound are read as the file declares them (kills DG320, DG325, DG351-354).
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-22T16:46:54Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Make it total (Recommended)"): the test's markers give `spelling`, the one required `Ty` item, in place of `ts_type`.
//! - 2026-12-30T06:00:13Z @AI(typewright-v1 0.2.0 Phase D step (b), Map and Set under the ES check, on the owner's ruling "Check in place (Recommended)"): a generic owner names its type parameters as themselves, and each lib type is read on its instantiation (`instantiated`, appended last), with a test. The test of the unsound members takes `Opaque<TsString>` as the type the check cannot compare, since `TsMap<TsString>` now compares (the owner's ruling "Swap the type (Recommended)").

fn same(
  hand: std::option::Option<&crate::lib_type::LibType>,
  lib: &crate::lib_type::LibType,
) -> bool {
  hand.is_some_and(|hand| {
    crate::normalize_type::normalize_type(hand) == crate::normalize_type::normalize_type(lib)
  })
}

fn subtype(
  declarations: &crate::declarations::Declarations,
  hand: std::option::Option<&crate::lib_type::LibType>,
  lib: &crate::lib_type::LibType,
) -> bool {
  hand.is_some_and(|hand| crate::is_subtype::is_subtype(declarations, hand, lib))
}

fn text(
  hand: &crate::hand_type::HandType,
  lib_names: &std::collections::BTreeMap<std::string::String, std::string::String>,
) -> std::string::String {
  crate::hand_lib_type::hand_lib_type(hand, lib_names)
    .map(|ty| crate::render_type::render_type(&ty))
    .unwrap_or_else(|| crate::hand_type_text::hand_type_text(hand))
}

fn with_undefined(ty: &crate::lib_type::LibType, optional: bool) -> crate::lib_type::LibType {
  if optional {
    crate::lib_type::LibType::Union(std::vec![
      ty.clone(),
      crate::lib_type::LibType::Keyword(crate::keyword::Keyword::Undefined)
    ])
  } else {
    ty.clone()
  }
}

fn read_type(
  kind: &crate::member_kind::MemberKind,
) -> std::option::Option<crate::lib_type::LibType> {
  match kind {
    crate::member_kind::MemberKind::ReadonlyProperty { ty, optional }
    | crate::member_kind::MemberKind::WritableProperty { ty, optional } => {
      std::option::Option::Some(with_undefined(ty, *optional))
    }
    crate::member_kind::MemberKind::Getter { ty } => std::option::Option::Some(ty.clone()),
    crate::member_kind::MemberKind::Constant { value } => {
      std::option::Option::Some(crate::lib_type::LibType::Literal(value.clone()))
    }
    _ => std::option::Option::None,
  }
}

fn write_type(
  kind: &crate::member_kind::MemberKind,
) -> std::option::Option<crate::lib_type::LibType> {
  match kind {
    crate::member_kind::MemberKind::WritableProperty { ty, optional } => {
      std::option::Option::Some(with_undefined(ty, *optional))
    }
    crate::member_kind::MemberKind::Setter { parameter } => {
      std::option::Option::Some(parameter.ty.clone())
    }
    _ => std::option::Option::None,
  }
}

fn call_signature(
  kind: &crate::member_kind::MemberKind,
) -> std::option::Option<&crate::signature::Signature> {
  match kind {
    crate::member_kind::MemberKind::Method {
      signature,
      optional: false,
    } => std::option::Option::Some(signature),
    _ => std::option::Option::None,
  }
}

/// The findings for every member of `surface` against `declarations`.
pub fn check_members(
  declarations: &crate::declarations::Declarations,
  surface: &crate::hand_surface::HandSurface,
  lib_names: &std::collections::BTreeMap<std::string::String, std::string::String>,
) -> std::vec::Vec<crate::finding::Finding> {
  let mut findings = std::vec::Vec::new();
  for member in &surface.members {
    let fact = |what: &str| std::format!("{}::{} {what}", member.owner, member.rust_name);
    let folded = crate::fold_member_name::fold_member_name(&member.dom_name);
    let expected = match member.access {
      crate::hand_access::HandAccess::Write => std::format!("set_{folded}"),
      crate::hand_access::HandAccess::Call | crate::hand_access::HandAccess::Read => folded,
    };
    findings.push(crate::finding::Finding {
      fact: fact("name"),
      hand: member.rust_name.clone(),
      agrees: member.rust_name == expected,
      lib: expected,
      sound: std::vec::Vec::new(),
    });
    let std::option::Option::Some((declaring, members)) =
      crate::find_member::find_member(declarations, &member.receiver, &member.dom_name)
    else {
      findings.push(crate::finding::Finding {
        fact: fact("owner"),
        hand: member.receiver.clone(),
        lib: std::format!(
          "(no `{}` on {} or its ancestors)",
          member.dom_name,
          member.receiver
        ),
        agrees: false,
        sound: std::vec::Vec::new(),
      });
      continue;
    };
    let generic = surface.generic_owners.get(&member.owner);
    let names: std::borrow::Cow<
      '_,
      std::collections::BTreeMap<std::string::String, std::string::String>,
    > = match generic {
      std::option::Option::None => std::borrow::Cow::Borrowed(lib_names),
      std::option::Option::Some(generic) => {
        let mut names = lib_names.clone();
        for parameter in &generic.parameters {
          names.insert(parameter.clone(), parameter.clone());
        }
        std::borrow::Cow::Owned(names)
      }
    };
    let lib_names: &std::collections::BTreeMap<std::string::String, std::string::String> = &names;
    let instantiation = generic
      .filter(|_| declaring == member.receiver)
      .and_then(|generic| {
        crate::hand_lib_type::hand_lib_type(
          &crate::hand_type::HandType {
            name: member.owner.clone(),
            arguments: generic.arguments.clone(),
          },
          lib_names,
        )
      });
    let receiver = declarations
      .interfaces
      .get(&member.receiver)
      .map(|interface| interface.type_parameters.as_slice())
      .unwrap_or_default();
    let on_receiver =
      |ty: &crate::lib_type::LibType| instantiated(ty, receiver, instantiation.as_ref());
    let extends = surface
      .markers
      .iter()
      .find(|marker| marker.name == member.owner)
      .map(|marker| marker.extends.as_slice())
      .unwrap_or_default();
    let shape = |other: &crate::hand_member::HandMember| {
      (
        other.dom_name.clone(),
        other.access,
        other.parameters.clone(),
        other.returns.clone(),
      )
    };
    let redeclared = surface.members.iter().any(|other| {
      other.receiver == declaring && extends.contains(&other.owner) && shape(other) == shape(member)
    });
    let mut sound = std::vec![crate::deviation_kind::DeviationKind::OwnerSubtype];
    if redeclared {
      sound.push(crate::deviation_kind::DeviationKind::Redeclared);
    }
    findings.push(crate::finding::Finding {
      fact: fact("owner"),
      hand: member.receiver.clone(),
      agrees: declaring == member.receiver,
      lib: declaring.clone(),
      sound,
    });
    let access = |found: bool| crate::finding::Finding {
      fact: fact("access"),
      hand: std::string::String::from(member.access.text()),
      lib: if found {
        std::string::String::from(member.access.text())
      } else {
        std::format!("(nothing on {declaring} to {})", member.access.text())
      },
      agrees: found,
      sound: std::vec::Vec::new(),
    };
    let hand_parameters: std::vec::Vec<std::option::Option<crate::lib_type::LibType>> = member
      .parameters
      .iter()
      .map(|parameter| crate::hand_lib_type::hand_lib_type(parameter, lib_names))
      .collect();
    let hand_return = member
      .returns
      .as_ref()
      .and_then(|returns| crate::hand_lib_type::hand_lib_type(returns, lib_names));
    let return_text = member
      .returns
      .as_ref()
      .map(|returns| text(returns, lib_names))
      .unwrap_or_default();
    let parameter = |at: usize,
                     hand: &crate::hand_type::HandType,
                     mapped: std::option::Option<&crate::lib_type::LibType>,
                     lib: &crate::lib_type::LibType| crate::finding::Finding {
      fact: fact(&std::format!("parameter {}", at + 1)),
      hand: text(hand, lib_names),
      lib: crate::render_type::render_type(lib),
      agrees: same(mapped, lib),
      sound: if subtype(declarations, mapped, lib) {
        std::vec![crate::deviation_kind::DeviationKind::ParameterSubtype]
      } else {
        std::vec::Vec::new()
      },
    };
    let kinds = members.iter().map(|declaration| &declaration.kind);
    match member.access {
      crate::hand_access::HandAccess::Read => {
        let ty = kinds
          .filter_map(read_type)
          .next()
          .map(|ty| on_receiver(&ty));
        findings.push(access(ty.is_some()));
        if let std::option::Option::Some(ty) = ty {
          findings.push(crate::finding::Finding {
            fact: fact("return"),
            hand: return_text,
            lib: crate::render_type::render_type(&ty),
            agrees: same(hand_return.as_ref(), &ty),
            sound: std::vec::Vec::new(),
          });
        }
      }
      crate::hand_access::HandAccess::Write => {
        let ty = kinds
          .filter_map(write_type)
          .next()
          .map(|ty| on_receiver(&ty));
        findings.push(access(ty.is_some()));
        if let std::option::Option::Some(ty) = ty {
          for (at, (hand, mapped)) in member.parameters.iter().zip(&hand_parameters).enumerate() {
            findings.push(parameter(at, hand, mapped.as_ref(), &ty));
          }
        }
      }
      crate::hand_access::HandAccess::Call => {
        let overloads: std::vec::Vec<&crate::signature::Signature> =
          kinds.filter_map(call_signature).collect();
        findings.push(access(!overloads.is_empty()));
        let count = member.parameters.len();
        let fitted: std::vec::Vec<(
          std::vec::Vec<crate::lib_type::LibType>,
          crate::lib_type::LibType,
        )> = overloads
          .iter()
          .filter(|overload| {
            let required = overload
              .parameters
              .iter()
              .filter(|each| !each.optional && !each.rest)
              .count();
            let fixed = overload.parameters.iter().filter(|each| !each.rest).count();
            required <= count && count <= fixed
          })
          .map(|overload| {
            let substituted = |ty| {
              crate::substitute_defaults::substitute_defaults(
                &on_receiver(ty),
                &overload.type_parameters,
              )
            };
            (
              overload
                .parameters
                .iter()
                .take(count)
                .map(|each| substituted(&each.ty))
                .collect(),
              substituted(&overload.returns),
            )
          })
          .collect();
        let matches = |(parameters, returns): &(
          std::vec::Vec<crate::lib_type::LibType>,
          crate::lib_type::LibType,
        ),
                       loose: bool| {
          same(hand_return.as_ref(), returns)
            && hand_parameters.iter().zip(parameters).all(|(hand, lib)| {
              same(hand.as_ref(), lib) || (loose && subtype(declarations, hand.as_ref(), lib))
            })
        };
        let chosen = fitted
          .iter()
          .find(|overload| matches(overload, false))
          .or_else(|| fitted.iter().find(|overload| matches(overload, true)));
        match chosen {
          std::option::Option::Some((parameters, returns)) => {
            for (at, ((hand, mapped), lib)) in member
              .parameters
              .iter()
              .zip(&hand_parameters)
              .zip(parameters)
              .enumerate()
            {
              findings.push(parameter(at, hand, mapped.as_ref(), lib));
            }
            findings.push(crate::finding::Finding {
              fact: fact("return"),
              hand: return_text,
              lib: crate::render_type::render_type(returns),
              agrees: true,
              sound: std::vec::Vec::new(),
            });
          }
          std::option::Option::None => {
            let hand_texts: std::vec::Vec<std::string::String> = member
              .parameters
              .iter()
              .map(|hand| text(hand, lib_names))
              .collect();
            let lib_texts: std::vec::Vec<std::string::String> = overloads
              .iter()
              .map(|overload| {
                crate::render_type::render_type(&crate::lib_type::LibType::Function(
                  std::boxed::Box::new((*overload).clone()),
                ))
              })
              .collect();
            findings.push(crate::finding::Finding {
              fact: fact("signature"),
              hand: std::format!("({}) => {return_text}", hand_texts.join(", ")),
              lib: lib_texts.join(" / "),
              agrees: false,
              sound: std::vec::Vec::new(),
            });
          }
        }
      }
    }
  }
  findings
}

/// `ty` read on the receiver `instantiation` (`Map<string, T>`): `this` is the instantiation, and each of the receiver's
/// own type parameters (`K`, `V`) is the instantiation's argument at its place, as far as `substitute_defaults` reaches.
/// With no instantiation (the owner is not generic), `ty` is as written.
fn instantiated(
  ty: &crate::lib_type::LibType,
  receiver: &[crate::type_parameter::TypeParameter],
  instantiation: std::option::Option<&crate::lib_type::LibType>,
) -> crate::lib_type::LibType {
  match (ty, instantiation) {
    (crate::lib_type::LibType::This, std::option::Option::Some(instantiation)) => {
      instantiation.clone()
    }
    (_, std::option::Option::Some(crate::lib_type::LibType::Reference { arguments, .. })) => {
      let parameters: std::vec::Vec<crate::type_parameter::TypeParameter> = receiver
        .iter()
        .zip(arguments)
        .map(
          |(parameter, argument)| crate::type_parameter::TypeParameter {
            name: parameter.name.clone(),
            constraint: parameter.constraint.clone(),
            default: std::option::Option::Some(argument.clone()),
          },
        )
        .collect();
      crate::substitute_defaults::substitute_defaults(ty, &parameters)
    }
    _ => ty.clone(),
  }
}

#[cfg(test)]
mod tests {
  const LIB: &str = "
interface EventTarget {}
interface Node extends EventTarget { contains(other: Node | null): boolean; }
interface Mixin { focus(options?: FocusOptions): void; }
interface Element extends Node, Mixin {
  closest<K extends keyof M>(selector: K): M[K] | null;
  closest<E extends Element = Element>(selectors: string): E | null;
  getAttribute(name: string): string | null;
  readonly tagName: string;
  id: string;
  slot?: string;
  get size(): number;
  set size(value: number);
  readonly KIND: 1;
  m(a: Node): void;
  m(a: Element): void;
  maybe?(): void;
  rest(...a: string[]): void;
  two(a: string, b?: string): void;
  method(): void;
  readonly order: null | string;
}
interface Event { readonly target: EventTarget | null; }
interface UIEvent extends Event {}
interface MouseEvent extends UIEvent { readonly button: number; }
interface PointerEvent extends MouseEvent {}
interface WheelEvent extends MouseEvent {}
";

  fn call(name: &str, dom: &str, parameters: &str, returns: &str) -> std::string::String {
    let parameters: std::vec::Vec<std::string::String> = parameters
      .split(',')
      .filter(|each| !each.is_empty())
      .enumerate()
      .map(|(at, ty)| std::format!(", p{at}: &Ex<'s, {ty}>"))
      .collect();
    std::format!(
      "pub fn {name}(&self{}) -> Result<Ex<'s, {returns}>, E> {{ self.call_method(\"{dom}\", v, r) }}\n",
      parameters.concat()
    )
  }

  fn read(name: &str, dom: &str, returns: &str) -> std::string::String {
    std::format!(
      "pub fn {name}(&self) -> Result<Ex<'s, {returns}>, E> {{ self.read_member(\"{dom}\") }}\n"
    )
  }

  fn write(name: &str, dom: &str, value: &str) -> std::string::String {
    std::format!(
      "pub fn {name}(&self, b: &mut Block<'s>, v: &Ex<'s, {value}>) -> Result<(), E> {{ b.assign_member(self, \"{dom}\", v) }}\n"
    )
  }

  fn check(rust: &str) -> std::collections::BTreeMap<std::string::String, crate::finding::Finding> {
    let declarations = match crate::parse_declarations::parse_declarations(LIB) {
      std::result::Result::Ok(declarations) => declarations,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    let lib_names = match crate::lib_names::lib_names(&declarations) {
      std::result::Result::Ok(lib_names) => lib_names,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    let surface = match crate::read_hand_surface::read_hand_surface(
      &[(
        std::string::String::from("h.rs"),
        std::string::String::from(rust),
      )],
      &lib_names,
    ) {
      std::result::Result::Ok(surface) => surface,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    super::check_members(&declarations, &surface, &lib_names)
      .into_iter()
      .map(|finding| (finding.fact.clone(), finding))
      .collect()
  }

  fn verdict(
    findings: &std::collections::BTreeMap<std::string::String, crate::finding::Finding>,
    fact: &str,
  ) -> (
    bool,
    std::vec::Vec<crate::deviation_kind::DeviationKind>,
    std::string::String,
    std::string::String,
  ) {
    match findings.get(fact) {
      std::option::Option::Some(finding) => (
        finding.agrees,
        finding.sound.clone(),
        finding.hand.clone(),
        finding.lib.clone(),
      ),
      std::option::Option::None => std::panic!(
        "no finding `{fact}` in {:?}",
        findings.keys().collect::<std::vec::Vec<_>>()
      ),
    }
  }

  #[test]
  fn exact_members_agree_on_every_fact() {
    // Test: a defaulted overload (`closest`), a plain call, a read of a property, an optional property (with
    // `undefined`) and a getter, a write of a property and a setter, the exact one of two overloads, and a call
    // omitting a trailing optional parameter each agree on every fact, with the texts the ledger would pin.
    // Justification: an exact member reported as a deviation would force a ledger entry for nothing; an exact one
    // misread could hide a real difference behind it.
    let mut rust = std::string::String::from("impl<'s, I: Extends<Element>> Ex<'s, I> {\n");
    for line in [
      call("closest", "closest", "TsString", "Nullable<Element>"),
      call(
        "get_attribute",
        "getAttribute",
        "TsString",
        "Nullable<TsString>",
      ),
      read("tag_name", "tagName", "TsString"),
      read("slot", "slot", "OrUndefined<TsString>"),
      read("size", "size", "TsNumber"),
      write("set_id", "id", "TsString"),
      write("set_size", "size", "TsNumber"),
      call("m", "m", "Element", "TsVoid"),
      call("two", "two", "TsString", "TsVoid"),
    ] {
      rust.push_str(&line);
    }
    rust.push('}');
    let findings = check(&rust);
    let disagreeing: std::vec::Vec<&std::string::String> = findings
      .values()
      .filter(|finding| !finding.agrees)
      .map(|finding| &finding.fact)
      .collect();
    std::assert!(disagreeing.is_empty(), "{disagreeing:?}");
    std::assert_eq!(findings.len(), 40);
    std::assert_eq!(
      verdict(&findings, "Element::closest return"),
      (
        true,
        std::vec::Vec::new(),
        std::string::String::from("Element | null"),
        std::string::String::from("Element | null")
      )
    );
    std::assert_eq!(
      verdict(&findings, "Element::closest parameter 1").3,
      "string"
    );
    std::assert_eq!(
      verdict(&findings, "Element::slot return").3,
      "string | undefined"
    );
    std::assert_eq!(verdict(&findings, "Element::m parameter 1").3, "Element");
    std::assert_eq!(verdict(&findings, "Element::set_id access").3, "write");
  }

  #[test]
  fn each_sound_narrowing_is_a_deviation_with_its_kind_proved() {
    // Test: `contains` on Element is owned by Node (owner-subtype) and takes `Element | null` for `Node | null`
    // (parameter-subtype); `focus` is owned by the mixin; Event's and MouseEvent's identical `target` makes
    // MouseEvent's owner `redeclared` too; UiEvent's (Event is not its hand ancestor), PointerEvent's (its hand
    // ancestor UiEvent does not name the declaring Event) and WheelEvent's (another return) are not.
    // Justification: these are the hand's narrowings; each must be a deviation the ledger has to name, and each kind
    // the ledger claims must be one the check proved, or a false claim would pass.
    let rust = std::format!(
      "impl Ty for MouseEvent {{ fn spelling() -> X {{ f() }} }}\nimpl Extends<Event> for MouseEvent {{}}\nimpl Ty for UiEvent {{ fn spelling() -> X {{ f() }} }}\nimpl Ty for PointerEvent {{ fn spelling() -> X {{ f() }} }}\nimpl Extends<UiEvent> for PointerEvent {{}}\nimpl Ty for WheelEvent {{ fn spelling() -> X {{ f() }} }}\nimpl Extends<Event> for WheelEvent {{}}\nimpl<'s, I: Extends<Element>> Ex<'s, I> {{\n{}{}}}\nimpl<'s> Ex<'s, Event> {{\n{}}}\nimpl<'s> Ex<'s, MouseEvent> {{\n{}}}\nimpl<'s> Ex<'s, UiEvent> {{\n{}}}\nimpl<'s> Ex<'s, PointerEvent> {{\n{}}}\nimpl<'s> Ex<'s, WheelEvent> {{\n{}}}\n",
      call("contains", "contains", "Nullable<Element>", "TsBoolean"),
      call("focus", "focus", "", "TsVoid"),
      read("target", "target", "Nullable<EventTarget>"),
      read("target", "target", "Nullable<EventTarget>"),
      read("target", "target", "Nullable<EventTarget>"),
      read("target", "target", "Nullable<EventTarget>"),
      read("target", "target", "Nullable<Element>"),
    );
    let findings = check(&rust);
    let owner = std::vec![crate::deviation_kind::DeviationKind::OwnerSubtype];
    let redeclared = std::vec![
      crate::deviation_kind::DeviationKind::OwnerSubtype,
      crate::deviation_kind::DeviationKind::Redeclared
    ];
    std::assert_eq!(
      verdict(&findings, "Element::contains owner"),
      (
        false,
        owner.clone(),
        std::string::String::from("Element"),
        std::string::String::from("Node")
      )
    );
    std::assert_eq!(
      verdict(&findings, "Element::contains parameter 1"),
      (
        false,
        std::vec![crate::deviation_kind::DeviationKind::ParameterSubtype],
        std::string::String::from("Element | null"),
        std::string::String::from("Node | null")
      )
    );
    std::assert_eq!(
      verdict(&findings, "Element::focus owner"),
      (
        false,
        owner.clone(),
        std::string::String::from("Element"),
        std::string::String::from("Mixin")
      )
    );
    std::assert!(verdict(&findings, "Element::focus access").0);
    std::assert!(verdict(&findings, "Event::target owner").0);
    std::assert_eq!(
      verdict(&findings, "MouseEvent::target owner"),
      (
        false,
        redeclared,
        std::string::String::from("MouseEvent"),
        std::string::String::from("Event")
      )
    );
    for unproved in [
      "UiEvent::target owner",
      "PointerEvent::target owner",
      "WheelEvent::target owner",
    ] {
      std::assert_eq!(verdict(&findings, unproved).1, owner, "{unproved}");
    }
  }

  #[test]
  fn a_constant_a_reordered_union_and_each_arity_bound_are_read_as_the_file_declares_them() {
    // Test: a read of a constant is a read; a union read in the file's other order agrees; a call that fills no rest
    // parameter fits; a call passing an array to a rest parameter, a call with more arguments than the overload has
    // and a call with fewer than it requires each fail the signature.
    // Justification: an arity bound read off by one, or a rest parameter counted as fixed or required, would match a
    // hand call to an overload the browser would reject (or reject one it accepts); a union compared by its order, or
    // a constant that cannot be read, would report a deviation for a member that agrees.
    let mut rust = std::string::String::from("impl<'s, I: Extends<Element>> Ex<'s, I> {\n");
    for line in [
      read("kind", "KIND", "TsNumber"),
      read("order", "order", "Nullable<TsString>"),
      call("rest", "rest", "", "TsVoid"),
      call("method", "method", "TsString", "TsVoid"),
      call("two", "two", "", "TsVoid"),
    ] {
      rust.push_str(&line);
    }
    rust.push('}');
    let findings = check(&rust);
    std::assert!(verdict(&findings, "Element::kind access").0);
    std::assert!(verdict(&findings, "Element::order return").0);
    std::assert!(verdict(&findings, "Element::rest return").0);
    std::assert!(!verdict(&findings, "Element::method signature").0);
    std::assert!(!verdict(&findings, "Element::two signature").0);
    let array = check(&std::format!(
      "impl<'s, I: Extends<Element>> Ex<'s, I> {{\n{}}}",
      call("rest", "rest", "TsArray<TsString>", "TsVoid")
    ));
    std::assert!(!verdict(&array, "Element::rest signature").0);
  }

  #[test]
  fn an_unsound_or_unreadable_member_disagrees_with_no_kind_to_excuse_it() {
    // Test: a misnamed method, a member no interface declares, a write of a readonly property, a call of an optional
    // method and of a property, a read of a method, a call that would fill a rest parameter, a call whose return
    // differs, a call taking a type the check cannot compare, a read of another type, a write of a wider type, and a
    // write of a constant each disagree, and none proves a kind (beyond the owner walk's `owner-subtype`).
    // Justification: these are the unsound shapes; any that agreed, or that a ledger entry could excuse, would let
    // an unsound hand member pass.
    let mut rust = std::string::String::from("impl<'s, I: Extends<Element>> Ex<'s, I> {\n");
    for line in [
      call("get_attr", "getAttribute", "TsString", "Nullable<TsString>"),
      call("nothing", "nothing", "", "TsVoid"),
      write("set_tag_name", "tagName", "TsString"),
      call("maybe", "maybe", "", "TsVoid"),
      call("id", "id", "", "TsString"),
      read("method", "method", "TsVoid"),
      call("rest", "rest", "TsString", "TsVoid"),
      call("get_attribute", "getAttribute", "TsString", "TsString"),
      call("two", "two", "Opaque<TsString>", "TsVoid"),
      read("tag_name", "tagName", "TsNumber"),
      write("set_slot", "slot", "Unknown"),
      write("set_kind", "KIND", "TsNumber"),
    ] {
      rust.push_str(&line);
    }
    rust.push('}');
    let findings = check(&rust);
    for (fact, hand, lib) in [
      ("Element::get_attr name", "get_attr", "get_attribute"),
      (
        "Element::nothing owner",
        "Element",
        "(no `nothing` on Element or its ancestors)",
      ),
      (
        "Element::set_tag_name access",
        "write",
        "(nothing on Element to write)",
      ),
      (
        "Element::maybe access",
        "call",
        "(nothing on Element to call)",
      ),
      ("Element::id access", "call", "(nothing on Element to call)"),
      (
        "Element::method access",
        "read",
        "(nothing on Element to read)",
      ),
      (
        "Element::rest signature",
        "(string) => void",
        "(...a: string[]) => void",
      ),
      (
        "Element::get_attribute signature",
        "(string) => string",
        "(name: string) => string | null",
      ),
      (
        "Element::two signature",
        "(Opaque<TsString>) => void",
        "(a: string, b?: string) => void",
      ),
      ("Element::tag_name return", "number", "string"),
      (
        "Element::set_slot parameter 1",
        "unknown",
        "string | undefined",
      ),
      (
        "Element::set_kind access",
        "write",
        "(nothing on Element to write)",
      ),
    ] {
      let (agrees, sound, found_hand, found_lib) = verdict(&findings, fact);
      std::assert!(!agrees, "{fact}");
      std::assert!(sound.is_empty(), "{fact}: {sound:?}");
      std::assert_eq!(
        (found_hand.as_str(), found_lib.as_str()),
        (hand, lib),
        "{fact}"
      );
    }
    std::assert!(verdict(&findings, "Element::id owner").0);
  }
  #[test]
  fn a_generic_owners_members_are_read_on_its_instantiation() {
    // Test: with `TsMap` the hand marker of `Map<K, V>`, read as `Map<string, T>`: `get`, `has` and `set` taking a
    // `TsString` key, `set` returning `TsMap<T>` for `this`, `entry` read and written as `T` and `size` read as
    // `TsNumber` each agree; `held`, which `Map` inherits from `Base` (whose `V` is not `Map`'s), does not read as `T` (and its owner is the
    // walk's);
    // and `set` returning a map of numbers, `has` taking a number key and `entry` read as a number each disagree.
    // Justification: the instantiation is what makes `K`, `V` and `this` comparable at all; read on another type, a
    // map's members would pass for keys and values it does not take.
    let declarations = match crate::parse_declarations::parse_declarations(
      "interface Base { held: V; }\ninterface Map<K, V> extends Base { get(key: K): V | undefined; has(key: K): boolean; set(key: K, value: V): this; entry: V; readonly size: number; }\n",
    ) {
      std::result::Result::Ok(declarations) => declarations,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    let mut lib_names = match crate::lib_names::lib_names(&declarations) {
      std::result::Result::Ok(lib_names) => lib_names,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    lib_names.insert(
      std::string::String::from("TsMap"),
      std::string::String::from("Map"),
    );
    let check = |members: &[std::string::String]| {
      let rust = std::format!(
        "impl<'s, T: Ty> crate::rust::ex::Ex<'s, TsMap<T>> {{\n{}}}\n",
        members.concat()
      );
      match crate::read_hand_surface::read_hand_surface(
        &[(std::string::String::from("m.rs"), rust)],
        &lib_names,
      ) {
        std::result::Result::Ok(surface) => {
          super::check_members(&declarations, &surface, &lib_names)
            .into_iter()
            .map(|finding| (finding.fact, finding.agrees))
            .collect::<std::collections::BTreeMap<_, _>>()
        }
        std::result::Result::Err(error) => std::panic!("{error}"),
      }
    };
    let sound = check(&[
      call("get", "get", "TsString", "OrUndefined<T>"),
      call("has", "has", "TsString", "TsBoolean"),
      call("set", "set", "TsString,T", "TsMap<T>"),
      read("entry", "entry", "T"),
      write("set_entry", "entry", "T"),
      read("size", "size", "TsNumber"),
      read("held", "held", "T"),
    ]);
    std::assert_eq!(
      sound
        .iter()
        .filter(|(_, agrees)| !**agrees)
        .map(|(fact, _)| fact.as_str())
        .collect::<std::vec::Vec<_>>(),
      ["TsMap::held owner", "TsMap::held return"]
    );
    std::assert_eq!(sound.len(), 32);
    let unsound = check(&[
      call("set", "set", "TsString,T", "TsMap<TsNumber>"),
      call("has", "has", "TsNumber", "TsBoolean"),
      read("entry", "entry", "TsNumber"),
    ]);
    std::assert_eq!(
      unsound
        .iter()
        .filter(|(_, agrees)| !**agrees)
        .map(|(fact, _)| fact.as_str())
        .collect::<std::vec::Vec<_>>(),
      [
        "TsMap::entry return",
        "TsMap::has signature",
        "TsMap::set signature"
      ]
    );
  }
}
