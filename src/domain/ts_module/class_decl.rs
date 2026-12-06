//! `ClassDecl`: a class declaration, `class Name[ extends Base] { fields constructor methods static-blocks }`.
//!
//! The members print in one order: every field, then the constructor, then every method and static block, each kind in the order
//! given. A class therefore has one spelling, and at most one constructor by construction. `ClassDecl::new` is
//! the only way to build one, and it refuses the classes the language rejects:
//!
//! - a field or method named `constructor`, or a static field or method named `prototype`
//!   (`PrintError::ReservedClassMember`);
//! - two instance members, fields and methods together, or two static members, with one name
//!   (`PrintError::DuplicateClassMember`): TypeScript refuses the class, and JavaScript drops the earlier one;
//! - a constructor without `super(…)` in a class that extends another, or with it in one that does not
//!   (`PrintError::SuperCallMismatch`). A derived class with no constructor is fine: the language supplies one.
//!
//! Not in the model: class expressions, getters and setters, private `#names`, `implements`,
//! modifiers (`private`, `readonly`, `abstract`) and type parameters.
//!
//! Revision History
//! - 2026-11-18T02:30:00Z @AI(typewright-v1 TW-11 L8): NEW.
//! - 2026-11-20T03:37:20Z @AI(typewright-v1 TW-10 E8, the vocabulary parameter, on the owner's ruling "Generic now, Page in core"): `ClassDecl` gains the vocabulary parameter `V` (default `Page`); the model types it carries are at `V`.
//! - 2026-11-20T16:21:14Z @AI(typewright-v1 TW-10 E8 stage 2, on the owner's ruling "Generic now, Page in core"): the five accessors are at every vocabulary, for the generic printer and audit; `new` stays Page's.
//! - 2026-11-28T21:04:24Z @AI(typewright-v1 TW-11 L8, on the owner's ruling "Object spread, Nested rest, Class static blocks, Run-time computed key"): append static blocks to the checked class in definition order.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// A checked class declaration.
#[derive(Debug, Clone, PartialEq)]
pub struct ClassDecl<
  V: crate::domain::ts_module::vocabulary::Vocabulary = crate::domain::ts_module::page::Page,
> {
  /// The class's name.
  name: crate::domain::js_literal::js_ident::JsIdent,
  /// The class it extends, if any.
  extends: std::option::Option<crate::domain::ts_module::expr::Expr<V>>,
  /// The fields, printed first.
  fields: std::vec::Vec<crate::domain::ts_module::class_field::ClassField<V>>,
  /// The constructor, printed after the fields.
  constructor:
    std::option::Option<crate::domain::ts_module::class_constructor::ClassConstructor<V>>,
  /// The methods, printed after the constructor.
  methods: std::vec::Vec<crate::domain::ts_module::class_method::ClassMethod<V>>,
  /// The static initialization blocks, printed last.
  static_blocks: std::vec::Vec<std::vec::Vec<crate::domain::ts_module::stmt::Stmt<V>>>,
}

impl ClassDecl {
  /// A class from its parts, or the first rule in the module documentation it breaks.
  ///
  /// ```
  /// let name = typewright::domain::js_literal::js_ident::JsIdent::new("Counter")?;
  /// let reserved = typewright::domain::ts_module::class_field::ClassField {
  ///   name: typewright::domain::ts_module::member_name::MemberName::new("constructor")?,
  ///   is_static: false,
  ///   ty: std::option::Option::None,
  ///   init: std::option::Option::None,
  /// };
  /// let refused = typewright::domain::ts_module::class_decl::ClassDecl::new(
  ///   name,
  ///   std::option::Option::None,
  ///   std::vec![reserved],
  ///   std::option::Option::None,
  ///   std::vec![],
  /// );
  /// std::assert!(refused.is_err());
  /// # std::result::Result::<(), std::boxed::Box<dyn std::error::Error>>::Ok(())
  /// ```
  pub fn new(
    name: crate::domain::js_literal::js_ident::JsIdent,
    extends: std::option::Option<crate::domain::ts_module::expr::Expr>,
    fields: std::vec::Vec<crate::domain::ts_module::class_field::ClassField>,
    constructor: std::option::Option<crate::domain::ts_module::class_constructor::ClassConstructor>,
    methods: std::vec::Vec<crate::domain::ts_module::class_method::ClassMethod>,
  ) -> std::result::Result<ClassDecl, crate::error::print_error::PrintError> {
    let members = fields
      .iter()
      .map(|field| (&field.name, field.is_static))
      .chain(
        methods
          .iter()
          .map(|method| (&method.name, method.is_static)),
      );
    let mut seen = std::collections::BTreeSet::new();
    for (member, is_static) in members {
      let reserved =
        member.as_str() == "constructor" || (is_static && member.as_str() == "prototype");
      if reserved {
        return std::result::Result::Err(
          crate::error::print_error::PrintError::ReservedClassMember {
            name: std::string::String::from(member.as_str()),
          },
        );
      }
      if !seen.insert((is_static, member.as_str())) {
        return std::result::Result::Err(
          crate::error::print_error::PrintError::DuplicateClassMember {
            name: std::string::String::from(member.as_str()),
            is_static,
          },
        );
      }
    }
    if let std::option::Option::Some(made) = &constructor {
      let derived = extends.is_some();
      if made.super_args.is_some() != derived {
        return std::result::Result::Err(
          crate::error::print_error::PrintError::SuperCallMismatch { derived },
        );
      }
    }
    std::result::Result::Ok(ClassDecl {
      name,
      extends,
      fields,
      constructor,
      methods,
      static_blocks: std::vec::Vec::new(),
    })
  }
}

impl<V: crate::domain::ts_module::vocabulary::Vocabulary> ClassDecl<V> {
  /// The class's name.
  pub fn name(&self) -> &crate::domain::js_literal::js_ident::JsIdent {
    &self.name
  }

  /// The class it extends, if any.
  pub fn extends(&self) -> std::option::Option<&crate::domain::ts_module::expr::Expr<V>> {
    self.extends.as_ref()
  }

  /// The fields, in print order.
  pub fn fields(&self) -> &[crate::domain::ts_module::class_field::ClassField<V>] {
    &self.fields
  }

  /// The constructor, if any.
  pub fn constructor(
    &self,
  ) -> std::option::Option<&crate::domain::ts_module::class_constructor::ClassConstructor<V>> {
    self.constructor.as_ref()
  }

  /// The methods, in print order.
  pub fn methods(&self) -> &[crate::domain::ts_module::class_method::ClassMethod<V>] {
    &self.methods
  }

  /// Adds a block evaluated once at class definition, after the fields and preceding blocks.
  pub fn with_static_block(
    mut self,
    body: std::vec::Vec<crate::domain::ts_module::stmt::Stmt<V>>,
  ) -> Self {
    self.static_blocks.push(body);
    self
  }

  /// Each static block has its own lexical scope.
  pub fn static_blocks(&self) -> &[std::vec::Vec<crate::domain::ts_module::stmt::Stmt<V>>] {
    &self.static_blocks
  }
}

#[cfg(test)]
mod tests {
  fn ident(text: &str) -> crate::domain::js_literal::js_ident::JsIdent {
    match crate::domain::js_literal::js_ident::JsIdent::new(text) {
      std::result::Result::Ok(ident) => ident,
      std::result::Result::Err(refusal) => std::panic!("fixture name {text:?}: {refusal}"),
    }
  }

  fn member(text: &str) -> crate::domain::ts_module::member_name::MemberName {
    match crate::domain::ts_module::member_name::MemberName::new(text) {
      std::result::Result::Ok(name) => name,
      std::result::Result::Err(refusal) => std::panic!("fixture member {text:?}: {refusal}"),
    }
  }

  fn field(text: &str, is_static: bool) -> crate::domain::ts_module::class_field::ClassField {
    crate::domain::ts_module::class_field::ClassField {
      name: member(text),
      is_static,
      ty: std::option::Option::None,
      init: std::option::Option::None,
    }
  }

  fn method(text: &str, is_static: bool) -> crate::domain::ts_module::class_method::ClassMethod {
    crate::domain::ts_module::class_method::ClassMethod {
      name: member(text),
      is_static,
      is_async: false,
      params: std::vec![],
      returns: std::option::Option::None,
      body: std::vec![],
    }
  }

  fn made(
    super_args: std::option::Option<std::vec::Vec<crate::domain::ts_module::expr::Expr>>,
  ) -> crate::domain::ts_module::class_constructor::ClassConstructor {
    crate::domain::ts_module::class_constructor::ClassConstructor {
      params: std::vec![],
      super_args,
      body: std::vec![],
    }
  }

  fn built(
    extends: std::option::Option<crate::domain::ts_module::expr::Expr>,
    fields: std::vec::Vec<crate::domain::ts_module::class_field::ClassField>,
    constructor: std::option::Option<crate::domain::ts_module::class_constructor::ClassConstructor>,
    methods: std::vec::Vec<crate::domain::ts_module::class_method::ClassMethod>,
  ) -> std::result::Result<super::ClassDecl, crate::error::print_error::PrintError> {
    super::ClassDecl::new(ident("A"), extends, fields, constructor, methods)
  }

  fn reserved(name: &str) -> crate::error::print_error::PrintError {
    crate::error::print_error::PrintError::ReservedClassMember {
      name: std::string::String::from(name),
    }
  }

  #[test]
  fn a_member_the_language_reads_as_something_else_is_refused() {
    // Test: a field named `constructor` (static or not), a method named `constructor` (static or not), and a
    // static field or method named `prototype` are each refused with `ReservedClassMember`; an instance field or
    // method named `prototype` is built.
    // Justification: a field named `constructor` and a static member named `prototype` are SyntaxErrors, and an
    // instance method named `constructor` would be read as the constructor; refusing a static method of that
    // name too keeps the rule one sentence long. An instance `prototype` is an ordinary property.
    for is_static in [false, true] {
      std::assert_eq!(
        built(
          std::option::Option::None,
          std::vec![field("constructor", is_static)],
          std::option::Option::None,
          std::vec![]
        ),
        std::result::Result::Err(reserved("constructor"))
      );
      std::assert_eq!(
        built(
          std::option::Option::None,
          std::vec![],
          std::option::Option::None,
          std::vec![method("constructor", is_static)]
        ),
        std::result::Result::Err(reserved("constructor"))
      );
    }
    std::assert_eq!(
      built(
        std::option::Option::None,
        std::vec![field("prototype", true)],
        std::option::Option::None,
        std::vec![]
      ),
      std::result::Result::Err(reserved("prototype"))
    );
    std::assert_eq!(
      built(
        std::option::Option::None,
        std::vec![],
        std::option::Option::None,
        std::vec![method("prototype", true)]
      ),
      std::result::Result::Err(reserved("prototype"))
    );
    let field_named = built(
      std::option::Option::None,
      std::vec![field("prototype", false)],
      std::option::Option::None,
      std::vec![],
    );
    std::assert!(field_named.is_ok(), "{field_named:?}");
    let method_named = built(
      std::option::Option::None,
      std::vec![],
      std::option::Option::None,
      std::vec![method("prototype", false)],
    );
    std::assert!(method_named.is_ok(), "{method_named:?}");
  }

  #[test]
  fn a_constructor_calls_super_exactly_when_its_class_extends_another() {
    // Test: a base class whose constructor has a super call, and a derived one whose constructor has none, are
    // refused with `SuperCallMismatch`; the two right pairings, and a derived class with no constructor, are built
    // and keep every part as given.
    // Justification: `super(…)` in a base class is a SyntaxError, and a derived constructor that never calls it
    // throws a ReferenceError at the first `new`; the language supplies a derived class's missing constructor.
    let base = || crate::domain::ts_module::expr::Expr::ident(ident("B"));
    std::assert_eq!(
      built(
        std::option::Option::None,
        std::vec![],
        std::option::Option::Some(made(std::option::Option::Some(std::vec![]))),
        std::vec![]
      ),
      std::result::Result::Err(crate::error::print_error::PrintError::SuperCallMismatch {
        derived: false
      })
    );
    std::assert_eq!(
      built(
        std::option::Option::Some(base()),
        std::vec![],
        std::option::Option::Some(made(std::option::Option::None)),
        std::vec![]
      ),
      std::result::Result::Err(crate::error::print_error::PrintError::SuperCallMismatch {
        derived: true
      })
    );
    std::assert!(
      built(
        std::option::Option::None,
        std::vec![],
        std::option::Option::Some(made(std::option::Option::None)),
        std::vec![]
      )
      .is_ok()
    );
    let derived = match built(
      std::option::Option::Some(base()),
      std::vec![field("a", false)],
      std::option::Option::Some(made(std::option::Option::Some(std::vec![]))),
      std::vec![method("b", true)],
    ) {
      std::result::Result::Ok(declared) => declared,
      std::result::Result::Err(refusal) => {
        std::panic!("a derived class with a super call: {refusal}")
      }
    };
    std::assert_eq!(derived.name().as_str(), "A");
    std::assert_eq!(derived.extends(), std::option::Option::Some(&base()));
    std::assert_eq!(derived.fields(), &[field("a", false)]);
    std::assert_eq!(
      derived.constructor(),
      std::option::Option::Some(&made(std::option::Option::Some(std::vec![])))
    );
    std::assert_eq!(derived.methods(), &[method("b", true)]);
    std::assert!(
      built(
        std::option::Option::Some(base()),
        std::vec![],
        std::option::Option::None,
        std::vec![]
      )
      .is_ok()
    );
  }

  #[test]
  fn two_members_with_one_name_and_one_placement_are_refused() {
    // Test: two instance fields, an instance field and an instance method, and two static methods with one name
    // are each refused with `DuplicateClassMember`; an instance and a static member with one name are built.
    // Justification: TypeScript refuses a duplicate identifier in a class, and JavaScript keeps only the later
    // member; the instance members and the static ones are two separate sets of names.
    let duplicate = |name: &str, is_static| {
      std::result::Result::Err(
        crate::error::print_error::PrintError::DuplicateClassMember {
          name: std::string::String::from(name),
          is_static,
        },
      )
    };
    std::assert_eq!(
      built(
        std::option::Option::None,
        std::vec![field("a", false), field("a", false)],
        std::option::Option::None,
        std::vec![]
      ),
      duplicate("a", false)
    );
    std::assert_eq!(
      built(
        std::option::Option::None,
        std::vec![field("a", false)],
        std::option::Option::None,
        std::vec![method("a", false)]
      ),
      duplicate("a", false)
    );
    std::assert_eq!(
      built(
        std::option::Option::None,
        std::vec![],
        std::option::Option::None,
        std::vec![method("b", true), method("b", true)]
      ),
      duplicate("b", true)
    );
    let distinct = built(
      std::option::Option::None,
      std::vec![field("a", false), field("a", true)],
      std::option::Option::None,
      std::vec![method("b", false), method("b", true)],
    );
    std::assert!(distinct.is_ok(), "{distinct:?}");
  }

  #[test]
  fn the_refusal_messages_name_the_member_and_the_mismatch() {
    // Test: each refusal's message carries the refused name, or says which way the super call is wrong.
    // Justification: the caller must find the member to rename, or the constructor to fix.
    std::assert!(reserved("prototype").to_string().contains("`prototype`"));
    let derived =
      crate::error::print_error::PrintError::SuperCallMismatch { derived: true }.to_string();
    let base =
      crate::error::print_error::PrintError::SuperCallMismatch { derived: false }.to_string();
    std::assert!(derived.contains("has no super call"), "{derived}");
    std::assert!(base.contains("has a super call"), "{base}");
    let twice = crate::error::print_error::PrintError::DuplicateClassMember {
      name: std::string::String::from("a"),
      is_static: true,
    }
    .to_string();
    std::assert!(twice.contains("two static members named `a`"), "{twice}");
  }
}
