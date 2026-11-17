//! `print_component`: the one Svelte printer.
//!
//! Layout, fixed so the same component always prints the same bytes: the instance script first (when it has
//! statements) as `<script lang="ts">` in the TypeScript projection or `<script>` in the JavaScript one,
//! each statement on its own line indented once, by the SAME statement printer the TypeScript printer
//! uses; then the markup, with NO whitespace added between nodes (whitespace in markup is text); then one
//! newline. Text and text attributes go through `encode_markup`; `{expr}`, a computed attribute and a
//! handler are printed by the one expression printer in the JavaScript projection, so no type annotation
//! reaches markup. The house style is `HouseClassic` (single-quoted strings), which cannot collide with the
//! double quotes of an attribute.
//!
//! Revision History
//! - 2026-11-17T16:00:00Z @AI(PRD-875-EXT TW-11 L12): NEW.

/// `component` as the text of a `.svelte` file, with its script in `projection`.
pub fn print_component(
  component: &crate::domain::svelte::component::SvelteComponent,
  projection: crate::domain::ts_module::projection::Projection,
) -> std::string::String {
  let mut out = std::string::String::new();
  if !component.script.is_empty() {
    out.push_str(match projection {
      crate::domain::ts_module::projection::Projection::TypeScript => "<script lang=\"ts\">\n",
      crate::domain::ts_module::projection::Projection::JavaScript => "<script>\n",
    });
    let mut writer = crate::domain::ts_module::script_writer::ScriptWriter::new(
      crate::domain::ts_module::print_style::PrintStyle::HouseClassic,
    );
    writer.indent();
    for stmt in &component.script {
      crate::domain::ts_module::stmt_printer::print_stmt(&mut writer, stmt, projection);
      writer.newline();
    }
    out.push_str(&writer.finish());
    out.push_str("</script>\n");
  }
  for node in &component.markup {
    print_node(&mut out, node);
  }
  out.push('\n');
  out
}

/// `expr` as the one expression printer writes it, in the JavaScript projection.
fn expression_text(expr: &crate::domain::ts_module::expr::Expr) -> std::string::String {
  let mut writer = crate::domain::ts_module::script_writer::ScriptWriter::new(
    crate::domain::ts_module::print_style::PrintStyle::HouseClassic,
  );
  crate::domain::ts_module::expr_printer::print_expr(
    &mut writer,
    expr,
    crate::domain::ts_module::projection::Projection::JavaScript,
  );
  writer.finish()
}

/// Appends one node.
fn print_node(out: &mut std::string::String, node: &crate::domain::svelte::node::Node) {
  match node {
    crate::domain::svelte::node::Node::Text(text) => {
      crate::domain::svelte::encode_markup::encode_markup_into(out, text);
    }
    crate::domain::svelte::node::Node::Expression(expr) => {
      out.push('{');
      out.push_str(&expression_text(expr));
      out.push('}');
    }
    crate::domain::svelte::node::Node::Element(element) => {
      out.push('<');
      out.push_str(element.tag().as_str());
      for attribute in element.attributes() {
        out.push(' ');
        print_attribute(out, attribute);
      }
      out.push('>');
      if element.tag().is_void() {
        return;
      }
      for child in element.children() {
        print_node(out, child);
      }
      out.push_str("</");
      out.push_str(element.tag().as_str());
      out.push('>');
    }
  }
}

/// Appends one attribute.
fn print_attribute(
  out: &mut std::string::String,
  attribute: &crate::domain::svelte::attribute::Attribute,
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
      out.push_str(&expression_text(value));
      out.push('}');
    }
    crate::domain::svelte::attribute::Attribute::On { handler, .. } => {
      out.push('{');
      out.push_str(&expression_text(
        &crate::domain::ts_module::expr::Expr::Reference(handler.clone()),
      ));
      out.push('}');
    }
  }
}
