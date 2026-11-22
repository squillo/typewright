//! `GeneratedMember`: one member a generated member trait offers, as a read, a write or a call.
//!
//! Each renders its own doc line, signature and body. The body is the same primitive a hand member's ends in
//! (`read_member`, `assign_member`, `call_method`), so a generated member prints exactly what a hand one would.
//! A write's value and each argument of a call is generic over `Assignable` to its type, so a subtype, or a
//! non-null value where `T | null` is wanted, passes as it does in TypeScript.
//!
//! Revision History
//! - 2026-11-21T14:33:06Z @AI(PRD-875-EXT TW-7 (c)-2, on Scott's rulings "Traits + prelude", "Exclude them too" and "Generated pub use file"): NEW.
//! - 2026-11-22T00:32:26Z @AI(PRD-875-EXT TW-7 (c)-3, the plan's "`Assignable` and `T <: T|null`" mechanism, on Scott's ruling "Re-pin the two"): a write's value and a call's arguments are `Assignable` to their types; the write's and the two-argument call's pinned signatures are re-pinned by that ruling, and no other expected value changed.

/// A read, a write or a call of one member, with the 1-based line that declares it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GeneratedMember {
  /// `self.name`, typed `ty`.
  Read {
    /// The method's name.
    rust: std::string::String,
    /// The member's name in the file.
    dom: std::string::String,
    /// Its type.
    ty: crate::mapped_type::MappedType,
    /// Where it is declared.
    line: u32,
  },
  /// `self.name = value;`, with `value` typed `ty`.
  Write {
    /// The method's name (`set_` and the member's).
    rust: std::string::String,
    /// The member's name in the file.
    dom: std::string::String,
    /// The type it accepts.
    ty: crate::mapped_type::MappedType,
    /// Where it is declared.
    line: u32,
  },
  /// `self.name(args)`.
  Call {
    /// The method's name.
    rust: std::string::String,
    /// The member's name in the file.
    dom: std::string::String,
    /// Each parameter's Rust name and type.
    parameters: std::vec::Vec<(std::string::String, crate::mapped_type::MappedType)>,
    /// The type it returns (`TsVoid` for `void`).
    returns: crate::mapped_type::MappedType,
    /// Where it is declared.
    line: u32,
  },
}

impl GeneratedMember {
  /// The Rust method's name.
  pub fn rust(&self) -> &str {
    match self {
      GeneratedMember::Read { rust, .. }
      | GeneratedMember::Write { rust, .. }
      | GeneratedMember::Call { rust, .. } => rust,
    }
  }

  /// The member's name in the file.
  pub fn dom(&self) -> &str {
    match self {
      GeneratedMember::Read { dom, .. }
      | GeneratedMember::Write { dom, .. }
      | GeneratedMember::Call { dom, .. } => dom,
    }
  }

  /// How it reaches the member, as a hand member's access is named.
  pub fn access(&self) -> crate::hand_access::HandAccess {
    match self {
      GeneratedMember::Read { .. } => crate::hand_access::HandAccess::Read,
      GeneratedMember::Write { .. } => crate::hand_access::HandAccess::Write,
      GeneratedMember::Call { .. } => crate::hand_access::HandAccess::Call,
    }
  }

  /// The areas every type it names needs.
  pub fn areas(&self) -> std::collections::BTreeSet<std::string::String> {
    match self {
      GeneratedMember::Read { ty, .. } | GeneratedMember::Write { ty, .. } => ty.areas.clone(),
      GeneratedMember::Call {
        parameters,
        returns,
        ..
      } => parameters
        .iter()
        .flat_map(|(_, ty)| ty.areas.iter())
        .chain(returns.areas.iter())
        .cloned()
        .collect(),
    }
  }

  /// Its doc line, naming what it prints and where the file declares it.
  pub fn doc(&self) -> std::string::String {
    match self {
      GeneratedMember::Read { dom, line, .. } => {
        std::format!("/// `self.{dom}` (lib.dom.d.ts line {line}).\n")
      }
      GeneratedMember::Write { dom, line, .. } => {
        std::format!("/// `self.{dom} = value;` (lib.dom.d.ts line {line}).\n")
      }
      GeneratedMember::Call {
        dom,
        parameters,
        line,
        ..
      } => {
        let names: std::vec::Vec<&str> = parameters.iter().map(|(name, _)| name.as_str()).collect();
        std::format!(
          "/// `self.{dom}({})` (lib.dom.d.ts line {line}).\n",
          names.join(", ")
        )
      }
    }
  }

  /// Its signature, without a visibility and without a body.
  pub fn signature(&self) -> std::string::String {
    let ex =
      |ty: &crate::mapped_type::MappedType| std::format!("crate::rust::ex::Ex<'s, {}>", ty.rust);
    match self {
      GeneratedMember::Read { rust, ty, .. } => std::format!(
        "fn {rust}(&self) -> std::result::Result<{}, crate::error::build_error::BuildError>",
        ex(ty)
      ),
      GeneratedMember::Write { rust, ty, .. } => std::format!(
        "fn {rust}<R: crate::rust::ty::Ty, At: crate::rust::place::Place, V: crate::rust::assignable::Assignable<{}>>(&self, block: &mut crate::rust::block::Block<'s, '_, R, At>, value: &crate::rust::ex::Ex<'s, V>) -> std::result::Result<(), crate::error::build_error::BuildError>",
        ty.rust
      ),
      GeneratedMember::Call {
        rust,
        parameters,
        returns,
        ..
      } => {
        let bounds: std::vec::Vec<std::string::String> = parameters
          .iter()
          .enumerate()
          .map(|(index, (_, ty))| {
            std::format!("A{index}: crate::rust::assignable::Assignable<{}>", ty.rust)
          })
          .collect();
        let generics = match bounds.as_slice() {
          [] => std::string::String::new(),
          _ => std::format!("<{}>", bounds.join(", ")),
        };
        let parameters: std::vec::Vec<std::string::String> = parameters
          .iter()
          .enumerate()
          .map(|(index, (name, _))| std::format!(", {name}: &crate::rust::ex::Ex<'s, A{index}>"))
          .collect();
        std::format!(
          "fn {rust}{generics}(&self{}) -> std::result::Result<{}, crate::error::build_error::BuildError>",
          parameters.concat(),
          ex(returns)
        )
      }
    }
  }

  /// Its body: the one primitive call it is.
  pub fn body(&self) -> std::string::String {
    match self {
      GeneratedMember::Read { dom, .. } => std::format!("self.read_member(\"{dom}\")"),
      GeneratedMember::Write { dom, .. } => {
        std::format!("block.assign_member(self, \"{dom}\", value)")
      }
      GeneratedMember::Call {
        dom, parameters, ..
      } => {
        let arguments: std::vec::Vec<std::string::String> = parameters
          .iter()
          .map(|(name, _)| std::format!("{name}.expr().clone()"))
          .collect();
        let refs: std::vec::Vec<std::string::String> = parameters
          .iter()
          .map(|(name, _)| std::format!("{name}.refs()"))
          .collect();
        let (arguments, refs) = match refs.as_slice() {
          [] => (
            std::string::String::from("std::vec::Vec::new()"),
            std::string::String::from("&[]"),
          ),
          [one] => (
            std::format!("std::vec![{}]", arguments.join(", ")),
            one.clone(),
          ),
          _ => (
            std::format!("std::vec![{}]", arguments.join(", ")),
            std::format!("&[{}].concat()", refs.join(", ")),
          ),
        };
        std::format!("self.call_method(\"{dom}\", {arguments}, {refs})")
      }
    }
  }
}

#[cfg(test)]
mod tests {
  fn ty(rust: &str, areas: &[&str]) -> crate::mapped_type::MappedType {
    crate::mapped_type::MappedType {
      rust: std::string::String::from(rust),
      areas: areas
        .iter()
        .map(|area| std::string::String::from(*area))
        .collect(),
      nullable: false,
    }
  }

  #[test]
  fn each_kind_renders_the_primitive_a_hand_member_ends_in() {
    // Test: a read, a write, a call of no, one and two parameters each give their doc line, signature and body,
    // and their names, access and areas.
    // Justification: these strings are the generated Rust; a call's refs spelt as a hand member's are what keeps a
    // generated member's printed program identical to a hand one's, and each argument's own `Assignable` bound is
    // what lets two arguments be two different subtypes.
    let string = ty("S", &[]);
    let read = super::GeneratedMember::Read {
      rust: std::string::String::from("node_name"),
      dom: std::string::String::from("nodeName"),
      ty: ty("N", &["core"]),
      line: 7,
    };
    std::assert_eq!(read.doc(), "/// `self.nodeName` (lib.dom.d.ts line 7).\n");
    std::assert_eq!(
      read.signature(),
      "fn node_name(&self) -> std::result::Result<crate::rust::ex::Ex<'s, N>, crate::error::build_error::BuildError>"
    );
    std::assert_eq!(read.body(), "self.read_member(\"nodeName\")");
    std::assert_eq!(
      (read.rust(), read.dom(), read.access()),
      (
        "node_name",
        "nodeName",
        crate::hand_access::HandAccess::Read
      )
    );
    std::assert_eq!(
      read.areas(),
      ["core"]
        .map(std::string::String::from)
        .into_iter()
        .collect()
    );
    let write = super::GeneratedMember::Write {
      rust: std::string::String::from("set_title"),
      dom: std::string::String::from("title"),
      ty: string.clone(),
      line: 8,
    };
    std::assert_eq!(
      write.doc(),
      "/// `self.title = value;` (lib.dom.d.ts line 8).\n"
    );
    std::assert_eq!(
      write.signature(),
      "fn set_title<R: crate::rust::ty::Ty, At: crate::rust::place::Place, V: crate::rust::assignable::Assignable<S>>(&self, block: &mut crate::rust::block::Block<'s, '_, R, At>, value: &crate::rust::ex::Ex<'s, V>) -> std::result::Result<(), crate::error::build_error::BuildError>"
    );
    std::assert_eq!(write.body(), "block.assign_member(self, \"title\", value)");
    std::assert_eq!(write.access(), crate::hand_access::HandAccess::Write);
    let call = |parameters: &[&str]| super::GeneratedMember::Call {
      rust: std::string::String::from("has"),
      dom: std::string::String::from("has"),
      parameters: parameters
        .iter()
        .map(|name| (std::string::String::from(*name), string.clone()))
        .collect(),
      returns: ty("B", &["html"]),
      line: 9,
    };
    std::assert_eq!(call(&[]).doc(), "/// `self.has()` (lib.dom.d.ts line 9).\n");
    std::assert_eq!(
      call(&[]).signature(),
      "fn has(&self) -> std::result::Result<crate::rust::ex::Ex<'s, B>, crate::error::build_error::BuildError>"
    );
    std::assert_eq!(
      call(&[]).body(),
      "self.call_method(\"has\", std::vec::Vec::new(), &[])"
    );
    std::assert_eq!(
      call(&["a"]).body(),
      "self.call_method(\"has\", std::vec![a.expr().clone()], a.refs())"
    );
    std::assert_eq!(
      call(&["a", "b"]).doc(),
      "/// `self.has(a, b)` (lib.dom.d.ts line 9).\n"
    );
    std::assert_eq!(
      call(&["a", "b"]).signature(),
      "fn has<A0: crate::rust::assignable::Assignable<S>, A1: crate::rust::assignable::Assignable<S>>(&self, a: &crate::rust::ex::Ex<'s, A0>, b: &crate::rust::ex::Ex<'s, A1>) -> std::result::Result<crate::rust::ex::Ex<'s, B>, crate::error::build_error::BuildError>"
    );
    std::assert_eq!(
      call(&["a", "b"]).body(),
      "self.call_method(\"has\", std::vec![a.expr().clone(), b.expr().clone()], &[a.refs(), b.refs()].concat())"
    );
    std::assert_eq!(call(&["a"]).access(), crate::hand_access::HandAccess::Call);
    std::assert_eq!(
      call(&["a"]).areas(),
      ["html"]
        .map(std::string::String::from)
        .into_iter()
        .collect()
    );
  }
}
