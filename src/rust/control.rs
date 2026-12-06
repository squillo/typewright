//! Emit a finished control into the document body.
//!
//! Revision History
//! - 2026-12-04T00:59:32Z @AI(typewright-v1 G10, on the owner's ruling "Private, emit whole (Recommended)"): Emit a finished control into the document body.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// A button or a two-state checkbox. Its subtree and activation handlers are private.
pub struct Control<'s> {
  name: crate::rust::control_text::ControlText<'s>,
  checked: Option<bool>,
  referenced_name: bool,
  description: Option<crate::rust::control_text::ControlText<'s>>,
}

impl<'s> Control<'s> {
  /// A native button with visible text and explicit button type.
  pub fn button(name: crate::rust::control_text::ControlText<'s>) -> Self {
    Self {
      name,
      checked: None,
      referenced_name: false,
      description: None,
    }
  }

  /// A focusable checkbox with a visible name, initial state, click and Space activation.
  pub fn checkbox(name: crate::rust::control_text::ControlText<'s>, checked: bool) -> Self {
    Self {
      checked: Some(checked),
      ..Self::button(name)
    }
  }

  /// Give the visible label its own span and reference its fresh ID.
  pub fn labelled_by(mut self) -> Self {
    self.referenced_name = true;
    self
  }

  /// Reference the fresh ID of a visible description beside the control.
  pub fn described_by(mut self, description: crate::rust::control_text::ControlText<'s>) -> Self {
    self.description = Some(description);
    self
  }

  /// Append the complete subtree to the body. A blank name or description, or a document
  /// without a body element, skips this insertion.
  pub fn append_to_body<
    R: crate::rust::ty::Ty,
    At: crate::rust::has::Has<crate::rust::dom::Dom>,
  >(
    self,
    b: &mut crate::rust::block::Block<'s, '_, R, At>,
  ) -> Result<(), crate::error::build_error::BuildError> {
    type Expr = crate::domain::ts_module::expr::Expr;
    type Stmt = crate::domain::ts_module::stmt::Stmt;
    type Binding = crate::domain::ts_module::binding::Binding;
    type Type = crate::domain::ts_module::types::TsType;
    type Op = crate::domain::ts_module::binary_op::BinaryOp;
    let id = crate::domain::js_literal::js_ident::JsIdent::fixed;
    let member = crate::domain::ts_module::member_name::MemberName::fixed;
    let read = Self::local;
    let doc = b.document();
    let name = self.name.expression();
    let mut refs = [doc.refs(), name.refs()].concat();
    let mut args = vec![name.expr().clone()];
    let mut params = vec![Binding::typed(id("labelText"), Type::String)];
    let blank = |name| {
      Expr::logical_not(Self::call(
        Self::call(
          read(name),
          "replaceAll",
          vec![Expr::string("\u{85}"), Expr::string(" ")],
        ),
        "trim",
        vec![],
      ))
    };
    let has_description = self.description.is_some();
    let mut refused = blank("labelText");
    if let Some(description) = self.description {
      let value = description.expression();
      refs.extend_from_slice(value.refs());
      args.push(value.expr().clone());
      params.push(Binding::typed(id("detailText"), Type::String));
      refused = Expr::binary(Op::Or, refused, blank("detailText"));
    }
    let mut body = vec![
      Self::constant("parent", Expr::member(doc.expr().clone(), member("body"))),
      Stmt::If {
        test: Expr::binary(
          Op::Or,
          refused,
          Expr::binary(
            Op::StrictNotEquals,
            Expr::optional_member(read("parent"), member("tagName")),
            Expr::string("BODY"),
          ),
        ),
        consequent: vec![Stmt::Return(None)],
        alternate: None,
      },
      Self::constant(
        "control",
        Self::create(if self.checked.is_some() {
          "span"
        } else {
          "button"
        }),
      ),
    ];
    if let Some(checked) = self.checked {
      body.extend(Self::checkbox_behavior(checked));
    } else {
      body.push(Self::attribute("type", Expr::string("button")));
    }
    if self.referenced_name {
      body.extend(Self::reference(
        "label",
        "tw-label",
        "aria-labelledby",
        "labelText",
      ));
      body.push(Self::append("control", read("label")));
    } else {
      body.push(Self::append("control", Self::text("labelText")));
    }
    if has_description {
      body.push(Self::constant("group", Self::create("span")));
      body.extend(Self::reference(
        "detail",
        "tw-description",
        "aria-describedby",
        "detailText",
      ));
      body.push(Self::append("group", read("control")));
      body.push(Self::append("group", read("detail")));
      body.push(Self::append("parent", read("group")));
    } else {
      body.push(Self::append("parent", read("control")));
    }
    b.push(
      Stmt::Expression(Expr::call(
        Expr::arrow(params, Some(Type::Void), body),
        args,
      )),
      &refs,
    )
  }

  fn local(name: &'static str) -> crate::domain::ts_module::expr::Expr {
    crate::domain::ts_module::expr::Expr::ident(
      crate::domain::js_literal::js_ident::JsIdent::fixed(name),
    )
  }

  fn constant(
    name: &'static str,
    init: crate::domain::ts_module::expr::Expr,
  ) -> crate::domain::ts_module::stmt::Stmt {
    crate::domain::ts_module::stmt::Stmt::Const {
      binding: crate::domain::ts_module::binding::Binding::untyped(
        crate::domain::js_literal::js_ident::JsIdent::fixed(name),
      ),
      init,
    }
  }

  fn call(
    object: crate::domain::ts_module::expr::Expr,
    method: &'static str,
    args: Vec<crate::domain::ts_module::expr::Expr>,
  ) -> crate::domain::ts_module::expr::Expr {
    crate::domain::ts_module::expr::Expr::method_call(
      object,
      crate::domain::ts_module::member_name::MemberName::fixed(method),
      args,
    )
  }

  fn create(tag: &'static str) -> crate::domain::ts_module::expr::Expr {
    Self::call(
      Self::local("document"),
      "createElement",
      vec![crate::domain::ts_module::expr::Expr::string(tag)],
    )
  }

  fn text(name: &'static str) -> crate::domain::ts_module::expr::Expr {
    Self::call(
      Self::local("document"),
      "createTextNode",
      vec![Self::local(name)],
    )
  }

  fn append(
    parent: &'static str,
    child: crate::domain::ts_module::expr::Expr,
  ) -> crate::domain::ts_module::stmt::Stmt {
    crate::domain::ts_module::stmt::Stmt::Expression(Self::call(
      Self::local(parent),
      "appendChild",
      vec![child],
    ))
  }

  fn attribute(
    name: &'static str,
    value: crate::domain::ts_module::expr::Expr,
  ) -> crate::domain::ts_module::stmt::Stmt {
    crate::domain::ts_module::stmt::Stmt::Expression(Self::call(
      Self::local("control"),
      "setAttribute",
      vec![crate::domain::ts_module::expr::Expr::string(name), value],
    ))
  }

  /// Use the attribute as the only checked-state cell read and written by both handlers.
  fn checkbox_behavior(checked: bool) -> Vec<crate::domain::ts_module::stmt::Stmt> {
    type Expr = crate::domain::ts_module::expr::Expr;
    type Stmt = crate::domain::ts_module::stmt::Stmt;
    type Type = crate::domain::ts_module::types::TsType;
    type Op = crate::domain::ts_module::binary_op::BinaryOp;
    let member = crate::domain::ts_module::member_name::MemberName::fixed;
    let previous = Self::call(
      Self::local("control"),
      "getAttribute",
      vec![Expr::string("aria-checked")],
    );
    let next = Expr::conditional(
      Expr::binary(Op::StrictEquals, previous, Expr::string("true")),
      Expr::string("false"),
      Expr::string("true"),
    );
    let listen = |event, listener| {
      Stmt::Expression(Self::call(
        Self::local("control"),
        "addEventListener",
        vec![Expr::string(event), listener],
      ))
    };
    let space = Stmt::If {
      test: Expr::binary(
        Op::StrictEquals,
        Expr::member(Self::local("event"), member("key")),
        Expr::string(" "),
      ),
      consequent: vec![
        Stmt::Expression(Self::call(Self::local("event"), "preventDefault", vec![])),
        Stmt::If {
          test: Expr::logical_not(Expr::member(Self::local("event"), member("repeat"))),
          consequent: vec![Stmt::Expression(Expr::call(Self::local("toggle"), vec![]))],
          alternate: None,
        },
      ],
      alternate: None,
    };
    let event = crate::domain::ts_module::binding::Binding::untyped(
      crate::domain::js_literal::js_ident::JsIdent::fixed("event"),
    );
    vec![
      Self::attribute("role", Expr::string("checkbox")),
      Self::attribute("tabindex", Expr::string("0")),
      Self::attribute(
        "aria-checked",
        Expr::string(if checked { "true" } else { "false" }),
      ),
      Self::constant(
        "toggle",
        Expr::arrow(
          vec![],
          Some(Type::Void),
          vec![Self::attribute("aria-checked", next)],
        ),
      ),
      listen("click", Self::local("toggle")),
      listen(
        "keydown",
        Expr::arrow(vec![event], Some(Type::Void), vec![space]),
      ),
    ]
  }

  /// The label and description have disjoint stems. Probe for existing IDs before attaching either.
  fn reference(
    node: &'static str,
    stem: &'static str,
    relation: &'static str,
    value: &'static str,
  ) -> [crate::domain::ts_module::stmt::Stmt; 5] {
    type Expr = crate::domain::ts_module::expr::Expr;
    type Stmt = crate::domain::ts_module::stmt::Stmt;
    let member = crate::domain::ts_module::member_name::MemberName::fixed("id");
    let target_id = || Expr::member(Self::local(node), member.clone());
    let set_id = |value| {
      Stmt::Expression(Expr::assign(
        crate::domain::ts_module::reference::Reference::member(Self::local(node), member.clone()),
        value,
      ))
    };
    [
      Self::constant(node, Self::create("span")),
      set_id(Expr::string(stem)),
      Stmt::While {
        test: Self::call(Self::local("document"), "getElementById", vec![target_id()]),
        body: vec![set_id(Expr::binary(
          crate::domain::ts_module::binary_op::BinaryOp::Add,
          target_id(),
          Expr::string("-"),
        ))],
      },
      Self::append(node, Self::text(value)),
      Self::attribute(relation, target_id()),
    ]
  }
}
