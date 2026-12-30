//! `render_type`: a modelled type as TypeScript text.
//!
//! The text the agreement check reports and its ledger pins: `Element | null`, `Promise<void>`, `(ev: Event) => any`.
//! Every variant is written out; a union, intersection, function or conditional type that sits where it would bind
//! wrongly (an array element, a union member) is parenthesised.
//!
//! Revision History
//! - 2026-11-20T19:13:55Z @AI(typewright-v1 TW-7 step (a), on the owner's rulings "New dom-gen/ root", "Whole file, by area" and "Agreement check"): NEW.
//! - 2026-11-21T00:43:54Z @AI(typewright-v1 TW-7 step (a), mutation review): round-trip sources for `never`, `bigint`, an escaped string literal and each grouping the renderer adds (kills DG189-192, DG214, DG219, DG223, DG224, DG398, DG405).
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-30T06:00:13Z @AI(typewright-v1 0.2.0 Phase D step (b), Map and Set under the ES check, on the owner's rulings "Check in place (Recommended)" and "Re-pin, pin names (Recommended)"): `This` renders `this`, with a test.

fn grouped(ty: &crate::lib_type::LibType) -> std::string::String {
  match ty {
    crate::lib_type::LibType::Union(_)
    | crate::lib_type::LibType::Intersection(_)
    | crate::lib_type::LibType::Function(_)
    | crate::lib_type::LibType::Conditional { .. } => std::format!("({})", render_type(ty)),
    other => render_type(other),
  }
}

fn joined(
  types: &[crate::lib_type::LibType],
  separator: &str,
  each: fn(&crate::lib_type::LibType) -> std::string::String,
) -> std::string::String {
  types
    .iter()
    .map(each)
    .collect::<std::vec::Vec<_>>()
    .join(separator)
}

fn quoted(text: &str) -> std::string::String {
  std::format!("\"{}\"", text.replace('\\', "\\\\").replace('"', "\\\""))
}

fn literal(literal: &crate::literal::Literal) -> std::string::String {
  match literal {
    crate::literal::Literal::String(text) => quoted(text),
    crate::literal::Literal::Number(source) => source.clone(),
    crate::literal::Literal::Boolean(value) => value.to_string(),
  }
}

fn parameter(parameter: &crate::parameter::Parameter) -> std::string::String {
  std::format!(
    "{}{}{}: {}",
    if parameter.rest { "..." } else { "" },
    parameter.name,
    if parameter.optional { "?" } else { "" },
    render_type(&parameter.ty)
  )
}

fn signature(signature: &crate::signature::Signature, arrow: &str) -> std::string::String {
  let type_parameters = if signature.type_parameters.is_empty() {
    std::string::String::new()
  } else {
    let names: std::vec::Vec<&str> = signature
      .type_parameters
      .iter()
      .map(|each| each.name.as_str())
      .collect();
    std::format!("<{}>", names.join(", "))
  };
  let mut parameters: std::vec::Vec<std::string::String> = std::vec::Vec::new();
  if let std::option::Option::Some(this) = &signature.this {
    parameters.push(std::format!("this: {}", render_type(this)));
  }
  parameters.extend(signature.parameters.iter().map(parameter));
  std::format!(
    "{type_parameters}({}){arrow}{}",
    parameters.join(", "),
    render_type(&signature.returns)
  )
}

fn key(key: &crate::member_key::MemberKey) -> std::string::String {
  match key {
    crate::member_key::MemberKey::Name(name) => name.clone(),
    crate::member_key::MemberKey::Text(text) => quoted(text),
    crate::member_key::MemberKey::Symbol(name) => std::format!("[Symbol.{name}]"),
    crate::member_key::MemberKey::Unnamed => std::string::String::new(),
  }
}

fn member(member: &crate::member::Member) -> std::string::String {
  let name = key(&member.key);
  let mark = |optional: bool| if optional { "?" } else { "" };
  match &member.kind {
    crate::member_kind::MemberKind::ReadonlyProperty { ty, optional } => {
      std::format!("readonly {name}{}: {}", mark(*optional), render_type(ty))
    }
    crate::member_kind::MemberKind::WritableProperty { ty, optional } => {
      std::format!("{name}{}: {}", mark(*optional), render_type(ty))
    }
    crate::member_kind::MemberKind::Constant { value } => {
      std::format!("readonly {name}: {}", literal(value))
    }
    crate::member_kind::MemberKind::Getter { ty } => {
      std::format!("get {name}(): {}", render_type(ty))
    }
    crate::member_kind::MemberKind::Setter { parameter: value } => {
      std::format!("set {name}({})", parameter(value))
    }
    crate::member_kind::MemberKind::Method {
      signature: method,
      optional,
    } => {
      std::format!("{name}{}{}", mark(*optional), signature(method, ": "))
    }
    crate::member_kind::MemberKind::Constructor {
      signature: construct,
    } => {
      std::format!("new {}", signature(construct, ": "))
    }
    crate::member_kind::MemberKind::Call { signature: call } => signature(call, ": "),
    crate::member_kind::MemberKind::Index {
      key: index,
      value,
      readonly,
    } => std::format!(
      "{}[{}]: {}",
      if *readonly { "readonly " } else { "" },
      parameter(index),
      render_type(value)
    ),
  }
}

/// `ty` as TypeScript source text.
pub fn render_type(ty: &crate::lib_type::LibType) -> std::string::String {
  match ty {
    crate::lib_type::LibType::Keyword(keyword) => std::string::String::from(keyword.text()),
    crate::lib_type::LibType::Literal(value) => literal(value),
    crate::lib_type::LibType::Reference { name, arguments } if arguments.is_empty() => name.clone(),
    crate::lib_type::LibType::Reference { name, arguments } => {
      std::format!("{name}<{}>", joined(arguments, ", ", render_type))
    }
    crate::lib_type::LibType::Array(element) => std::format!("{}[]", grouped(element)),
    crate::lib_type::LibType::Tuple(elements) => {
      std::format!("[{}]", joined(elements, ", ", render_type))
    }
    crate::lib_type::LibType::Union(members) => joined(members, " | ", grouped),
    crate::lib_type::LibType::Intersection(members) => joined(members, " & ", grouped),
    crate::lib_type::LibType::Function(function) => signature(function, " => "),
    crate::lib_type::LibType::Object(members) if members.is_empty() => {
      std::string::String::from("{}")
    }
    crate::lib_type::LibType::Object(members) => {
      std::format!(
        "{{ {}; }}",
        members
          .iter()
          .map(member)
          .collect::<std::vec::Vec<_>>()
          .join("; ")
      )
    }
    crate::lib_type::LibType::Keyof(operand) => std::format!("keyof {}", grouped(operand)),
    crate::lib_type::LibType::Indexed { object, index } => {
      std::format!("{}[{}]", grouped(object), render_type(index))
    }
    crate::lib_type::LibType::TypeOf(name) => std::format!("typeof {name}"),
    crate::lib_type::LibType::Template { texts, types } => {
      let mut text = std::string::String::from("`");
      for (at, part) in texts.iter().enumerate() {
        text.push_str(part);
        if let std::option::Option::Some(between) = types.get(at) {
          text.push_str(&std::format!("${{{}}}", render_type(between)));
        }
      }
      text + "`"
    }
    crate::lib_type::LibType::ThisIs(narrowed) => std::format!("this is {}", render_type(narrowed)),
    crate::lib_type::LibType::Conditional {
      check,
      extends,
      then,
      otherwise,
    } => std::format!(
      "{} extends {} ? {} : {}",
      grouped(check),
      grouped(extends),
      render_type(then),
      render_type(otherwise)
    ),
    crate::lib_type::LibType::This => std::string::String::from("this"),
  }
}

#[cfg(test)]
mod tests {
  fn rendered(source: &str) -> std::string::String {
    match crate::parse_declarations::parse_declarations(&std::format!("type T = {source};")) {
      std::result::Result::Ok(declarations) => {
        super::render_type(&declarations.type_aliases["T"].ty)
      }
      std::result::Result::Err(error) => std::panic!("{source}: {error}"),
    }
  }

  #[test]
  fn each_type_renders_as_the_typescript_it_was_parsed_from() {
    // Test: one type of each variant, parsed from TypeScript, renders back to the same text (in the canonical
    // spacing), including the parentheses an array element, a union member, an indexed object, a conditional's
    // checked type and a `keyof` operand need, every keyword's text, an escaped backslash, and `this is`.
    // Justification: the ledger pins these texts; a rendering that dropped a parenthesis or a modifier would pin a
    // type that is not the one the file declares, and two different types could share an entry.
    for source in [
      "any",
      "\"a\\\"b\"",
      "-1",
      "true",
      "Element",
      "Promise<void>",
      "Map<string, number>",
      "string[]",
      "(string | null)[]",
      "[number, string]",
      "Element | null",
      "A & (B | C)",
      "<E>(this: Window, ev: E, n?: number, ...rest: any[]) => any",
      "{}",
      "{ readonly a: number; b?: string; readonly C: 1; get d(): number; set d(v: number); e?(): void; new (x: number): T; (y: string): void; readonly [k: string]: number; [Symbol.iterator](): void; \"f\": T; }",
      "keyof (A | B)",
      "A[\"k\"]",
      "typeof URL",
      "`a${string}b${number}`",
      "T extends string ? A : B",
      "never",
      "bigint",
      "\"a\\\\b\"",
      "(A & B)[]",
      "(() => void) | null",
      "(T extends U ? A : B)[]",
      "(A | B)[\"k\"]",
      "(A | B) extends C ? D : E",
      "{ m(): this is Element; }",
    ] {
      std::assert_eq!(rendered(source), source);
    }
  }
  #[test]
  fn this_renders_as_this() {
    // Test: the `this` type renders as `this`.
    // Justification: `Map.set` returns `this`; the ledger and the member check name it by this text.
    std::assert_eq!(super::render_type(&crate::lib_type::LibType::This), "this");
  }
}
