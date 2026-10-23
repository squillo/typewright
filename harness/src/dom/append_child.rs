//! `node.appendChild(child)`: moves `child` to the end of this node's children, and returns it.
//!
//! A child already in a tree is first removed from its old parent. Appending a node into itself or into
//! its own descendant would make a cycle, so it throws a `TypeError` instead (a browser throws
//! `HierarchyRequestError`).
//!
//! Revision History
//! - 2026-10-23T15:37:04Z @AI(PRD-875-EXT P1): NEW.

/// The native `appendChild`.
pub fn append_child(
  this: &boa_engine::JsValue,
  arguments: &[boa_engine::JsValue],
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<boa_engine::JsValue> {
  let parent = crate::dom::this_object::this_object(this, "appendChild")?;
  let child = arguments
    .first()
    .and_then(|value| value.as_object())
    .ok_or_else(|| {
      boa_engine::JsError::from(
        boa_engine::JsNativeError::typ().with_message("appendChild: the argument is not a node"),
      )
    })?;
  if crate::dom::hidden::get_string(&child, "__tag", context).is_none() {
    return std::result::Result::Err(boa_engine::JsError::from(
      boa_engine::JsNativeError::typ().with_message("appendChild: the argument is not an element"),
    ));
  }
  // The new parent must not be the child or below it.
  let mut cursor = std::option::Option::Some(parent.clone());
  while let std::option::Option::Some(ancestor) = cursor {
    if ancestor == child {
      return std::result::Result::Err(boa_engine::JsError::from(
        boa_engine::JsNativeError::typ().with_message("appendChild: a node cannot contain itself"),
      ));
    }
    cursor = crate::dom::hidden::get_object(&ancestor, "__parent", context);
  }
  if let std::option::Option::Some(old_parent) =
    crate::dom::hidden::get_object(&child, "__parent", context)
  {
    let kept: std::vec::Vec<boa_engine::JsValue> =
      crate::dom::children_of::children_of(&old_parent, context)?
        .into_iter()
        .filter(|sibling| *sibling != child)
        .map(boa_engine::JsValue::from)
        .collect();
    let rebuilt = boa_engine::object::builtins::JsArray::from_iter(kept, context);
    crate::dom::hidden::set(
      &old_parent,
      "__children",
      boa_engine::JsValue::from(rebuilt),
      context,
    )?;
  }
  let siblings =
    crate::dom::hidden::get_object(&parent, "__children", context).ok_or_else(|| {
      boa_engine::JsError::from(
        boa_engine::JsNativeError::typ()
          .with_message("appendChild: the receiver cannot hold children"),
      )
    })?;
  boa_engine::object::builtins::JsArray::from_object(siblings)?
    .push(boa_engine::JsValue::from(child.clone()), context)?;
  crate::dom::hidden::set(
    &child,
    "__parent",
    boa_engine::JsValue::from(parent.clone()),
    context,
  )?;
  child.set(
    boa_engine::JsString::from("parentNode"),
    boa_engine::JsValue::from(parent),
    true,
    context,
  )?;
  std::result::Result::Ok(boa_engine::JsValue::from(child))
}
