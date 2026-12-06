//! `print_component`: the one Svelte printer.
//!
//! Layout, fixed so the same component always prints the same bytes: the instance script first (when it has
//! statements) as `<script lang="ts">` in the TypeScript projection or `<script>` in the JavaScript one,
//! each statement on its own line indented once, by the SAME statement printer the TypeScript printer
//! uses; then the markup, with NO whitespace added between nodes (whitespace in markup is text); then one
//! newline. Text and text attributes go through `encode_markup`; `{expr}`, a computed attribute and a
//! handler are printed by the one expression printer in the JavaScript projection, so no type annotation
//! reaches markup. The print style is `SingleQuote` (single-quoted strings), which cannot collide with the
//! double quotes of an attribute.
//!
//! TRUSTED TYPES (the owner's rulings "Always", "Module script, declare var" and "One wrapper per component",
//! 2026-11-18). A component that writes an HTML sink, in its script or in a markup expression, has ONE wrapper:
//! the instance script begins with the prelude (`trusted_types_prelude`), and every sink write, the markup's
//! included, calls it by name (Svelte compiles the markup in the instance script's scope). A component with no
//! statements of its own whose markup writes a sink gets an instance script holding the prelude alone. In the
//! TypeScript projection the declaration of `trustedTypes` goes FIRST, in `<script module lang="ts">`: Svelte's
//! own TypeScript strip drops a `declare var` there, and svelte-check reads a module script at module scope,
//! where a `declare` is allowed (in the instance script it is not, and Svelte refuses `declare global`). The
//! JavaScript projection prints no module script. A component that writes no sink prints as it did before.
//!
//! IMPORTS (the owner's ruling "Typed imports field", 2026-11-19) print first in the instance script, one per line, by
//! the one module printer, before the Trusted Types wrapper and the statements. A type import prints in the
//! TypeScript projection only. Whether a component has an instance script does not depend on the projection, so a
//! component whose only imports are type imports prints an empty `<script>` in JavaScript: the two projections have
//! a script or neither does, as the oracle reads them, and the script is the TypeScript with its types erased.
//!
//! BLOCKS (2026-11-19). An `{#if}` block prints as `{#if A}…{:else if B}…{:else}…{/if}`, each condition by the one
//! expression printer in the JavaScript projection, as a markup expression is, and each branch's nodes in place, with
//! no whitespace added. A sink written in a condition or a branch counts toward the component's wrapper.
//!
//! A child component prints self-closed, `<Name />`, and a render tag as `{@render call}`, the call printed as a
//! markup expression is (2026-11-20).
//!
//! Revision History
//! - 2026-11-17T16:00:00Z @AI(typewright-v1 TW-11 L12): NEW.
//! - 2026-11-18T19:46:00Z @AI(typewright-v1 TW-11, Trusted Types, on the owner's rulings "Always" and "Per-script, closure-held"): the instance script prints through `trusted_types_printer`.
//! - 2026-11-18T19:51:14Z @AI(typewright-v1 TW-11, Trusted Types, on the owner's rulings "Module script, declare var" and "One wrapper per component"): the markup is printed first with the wrapper in scope, counting its sink writes; the instance script carries the prelude when it or the markup writes a sink (alone, when the component has no statements); the TypeScript declaration moves to a module script before it.
//! - 2026-11-18T23:10:03Z @AI(typewright-v1 TW-11, Trusted Types): one test, that a component writing no sink prints no module script (mutant X353 survived the M1 run without it).
//! - 2026-11-19T23:16:55Z @AI(typewright-v1, Svelte imports for a consumer's Layout-by-route, on the owner's ruling "Typed imports field"): the component's imports print first in the instance script through `module_item_printer::print_items`; a component with an import has a script in both projections.
//! - 2026-11-19T23:40:58Z @AI(typewright-v1, Svelte blocks for a consumer's Layout-by-route): `print_node` prints an `{#if}` block, its `{:else if}` branches and its `{:else}`.
//! - 2026-11-20T02:45:46Z @AI(typewright-v1, Svelte component and render tags for a consumer's Layout-by-route): `print_node` prints a component tag as `<Name />` and a render tag as `{@render call}`.
//! - 2026-11-20T19:26:22Z @AI(typewright-v1 TW-9, on the owner's ruling "SingleQuote / DoubleQuote"): `PrintStyle::HouseClassic` is `PrintStyle::SingleQuote` and `PrintStyle::HouseDouble` is `PrintStyle::DoubleQuote` (names only; no printed byte and no expected value changes).
//! - 2026-11-28T21:06:10Z @AI(typewright-v1 CRIT-1, on the owner's ruling "we NEVER hardcord a vendor into typewright"): Support consumer-declared globals and constant script URLs.
//! - 2026-11-29T19:24:24Z @AI(typewright-v1 TW-4 audit projection, per the PRD's §3.6 "The audit projection" and §3.2 "derived, never supplied"): write TypeScript script tags in audit mode.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// `component` as the text of a `.svelte` file, with its script in `projection`.
pub fn print_component(
  component: &crate::domain::svelte::component::SvelteComponent,
  projection: crate::domain::ts_module::projection::Projection,
) -> std::string::String {
  let mut served = 0;
  let mut markup = std::string::String::new();
  for node in &component.markup {
    print_node(&mut markup, node, &mut served);
  }
  let with_prelude = std::cell::Cell::new(false);
  // The imports this projection prints: a type import is TypeScript only. Passing only these to the module printer
  // means none is erased there, so it never adds `export {};`.
  let imports: std::vec::Vec<crate::domain::ts_module::module_item::ModuleItem> = component
    .imports
    .iter()
    .filter(|import| match import {
      crate::domain::svelte::script_import::ScriptImport::Value { .. } => true,
      crate::domain::svelte::script_import::ScriptImport::Type { .. } => projection.prints_types(),
    })
    .map(crate::domain::svelte::script_import::ScriptImport::module_item)
    .collect();
  let script = match component.imports.is_empty() && component.script.is_empty() && served == 0 {
    true => std::option::Option::None,
    false => std::option::Option::Some(
      crate::domain::ts_module::trusted_types_printer::print_with_trusted_types(
        crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
        served,
        |writer, prelude| {
          with_prelude.set(prelude);
          writer.indent();
          if !imports.is_empty() {
            crate::domain::ts_module::module_item_printer::print_items(
              writer,
              &imports,
              projection,
              false,
              &[],
            );
          }
          if prelude {
            crate::domain::ts_module::stmt_printer::print_stmt(
              writer,
              &crate::domain::ts_module::trusted_types_prelude::trusted_types_prelude(),
              projection,
            );
            writer.newline();
          }
          for stmt in &component.script {
            crate::domain::ts_module::stmt_printer::print_stmt(writer, stmt, projection);
            writer.newline();
          }
        },
      ),
    ),
  };
  let mut out = std::string::String::new();
  if with_prelude.get() && projection.prints_types() {
    out.push_str("<script module lang=\"ts\">\n");
    let mut writer = crate::domain::ts_module::script_writer::ScriptWriter::new(
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
    );
    writer.indent();
    crate::domain::ts_module::trusted_types_declaration_printer::print_declarations(
      &mut writer,
      projection,
      false,
      &[],
      true,
    );
    out.push_str(&writer.finish());
    out.push_str("</script>\n");
  }
  if let std::option::Option::Some(script) = script {
    out.push_str(if projection.prints_types() {
      "<script lang=\"ts\">\n"
    } else {
      "<script>\n"
    });
    out.push_str(&script);
    out.push_str("</script>\n");
  }
  out.push_str(&markup);
  out.push('\n');
  out
}

/// `expr` as the one expression printer writes it, in the JavaScript projection, with the component's wrapper
/// in scope; the sink writes it printed are added to `served`.
fn expression_text(
  expr: &crate::domain::ts_module::expr::Expr,
  served: &mut usize,
) -> std::string::String {
  let mut writer = crate::domain::ts_module::script_writer::ScriptWriter::new(
    crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
  );
  writer.declare_wrapper();
  crate::domain::ts_module::expr_printer::print_expr(
    &mut writer,
    expr,
    crate::domain::ts_module::projection::Projection::JavaScript,
  );
  *served += writer.sinks_printed();
  writer.finish()
}

/// Appends one node; the sink writes its expressions print are added to `served`.
fn print_node(
  out: &mut std::string::String,
  node: &crate::domain::svelte::node::Node,
  served: &mut usize,
) {
  match node {
    crate::domain::svelte::node::Node::Text(text) => {
      crate::domain::svelte::encode_markup::encode_markup_into(out, text);
    }
    crate::domain::svelte::node::Node::Expression(expr) => {
      out.push('{');
      out.push_str(&expression_text(expr, served));
      out.push('}');
    }
    crate::domain::svelte::node::Node::Element(element) => {
      out.push('<');
      out.push_str(element.tag().as_str());
      for attribute in element.attributes() {
        out.push(' ');
        print_attribute(out, attribute, served);
      }
      out.push('>');
      if element.tag().is_void() {
        return;
      }
      for child in element.children() {
        print_node(out, child, served);
      }
      out.push_str("</");
      out.push_str(element.tag().as_str());
      out.push('>');
    }
    crate::domain::svelte::node::Node::If(block) => {
      let mut opener = "{#if ";
      for branch in std::iter::once(&block.first).chain(&block.else_ifs) {
        out.push_str(opener);
        out.push_str(&expression_text(&branch.condition, served));
        out.push('}');
        for child in &branch.nodes {
          print_node(out, child, served);
        }
        opener = "{:else if ";
      }
      if let std::option::Option::Some(nodes) = &block.otherwise {
        out.push_str("{:else}");
        for child in nodes {
          print_node(out, child, served);
        }
      }
      out.push_str("{/if}");
    }
    crate::domain::svelte::node::Node::Component(component) => {
      out.push('<');
      out.push_str(component.name().as_str());
      out.push_str(" />");
    }
    crate::domain::svelte::node::Node::Render(render) => {
      out.push_str("{@render ");
      out.push_str(&expression_text(render.call(), served));
      out.push('}');
    }
  }
}

/// Appends one attribute; the sink writes its expression prints are added to `served`.
fn print_attribute(
  out: &mut std::string::String,
  attribute: &crate::domain::svelte::attribute::Attribute,
  served: &mut usize,
) {
  out.push_str(&attribute.printed_name());
  out.push('=');
  match attribute {
    crate::domain::svelte::attribute::Attribute::Text { value, .. } => {
      out.push('"');
      crate::domain::svelte::encode_markup::encode_markup_into(out, value);
      out.push('"');
    }
    crate::domain::svelte::attribute::Attribute::Url { value, .. } => {
      out.push('"');
      crate::domain::svelte::encode_markup::encode_markup_into(out, value.as_str());
      out.push('"');
    }
    crate::domain::svelte::attribute::Attribute::Dynamic { value, .. } => {
      out.push('{');
      out.push_str(&expression_text(value, served));
      out.push('}');
    }
    crate::domain::svelte::attribute::Attribute::On { handler, .. } => {
      out.push('{');
      out.push_str(&expression_text(
        &crate::domain::ts_module::expr::Expr::Reference(handler.clone()),
        served,
      ));
      out.push('}');
    }
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn a_component_that_writes_no_sink_prints_no_module_script_in_either_projection() {
    // Test: a component whose one statement is `const count = 1;` and whose markup is the text `Count` prints the
    // instance script and the markup, with no `<script module` block, in the TypeScript projection and in the
    // JavaScript one.
    // Justification: the module script exists only to declare `trustedTypes` for a component that has the wrapper
    // (the owner's ruling "Module script, declare var"). A component that writes no sink prints as it did before
    // Trusted Types; a declaration there would be a stray ambient in every typed Svelte file.
    let name = match crate::domain::js_literal::js_ident::JsIdent::new("count") {
      std::result::Result::Ok(name) => name,
      std::result::Result::Err(refusal) => std::panic!("fixture name: {refusal}"),
    };
    let component = crate::domain::svelte::component::SvelteComponent {
      imports: std::vec::Vec::new(),
      script: std::vec![crate::domain::ts_module::stmt::Stmt::Const {
        binding: crate::domain::ts_module::binding::Binding::untyped(name),
        init: crate::domain::ts_module::expr::Expr::number(1.0),
      }],
      markup: std::vec![crate::domain::svelte::node::Node::Text(
        std::string::String::from("Count")
      )],
    };
    std::assert_eq!(
      super::print_component(
        &component,
        crate::domain::ts_module::projection::Projection::TypeScript
      ),
      "<script lang=\"ts\">\n  const count = 1;\n</script>\nCount\n"
    );
    std::assert_eq!(
      super::print_component(
        &component,
        crate::domain::ts_module::projection::Projection::JavaScript
      ),
      "<script>\n  const count = 1;\n</script>\nCount\n"
    );
  }
}
