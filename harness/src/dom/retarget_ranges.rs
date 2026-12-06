//! Move range starts inside a removed subtree to its former parent.
//!
//! Revision History
//! - 2026-12-03T23:20:03Z @AI(typewright-v1 02, on the owner's ruling "Check before insert (Recommended)"): Retarget only starts in the removed inclusive subtree.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

pub(crate) fn retarget_ranges(
  removed: &boa_engine::JsObject,
  parent: &boa_engine::JsObject,
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<()> {
  let starts: Vec<_> = context
    .get_data::<crate::dom::live_ranges::LiveRanges>()
    .into_iter()
    .flatten()
    .filter_map(boa_engine::gc::WeakGc::upgrade)
    .collect();
  for state in starts {
    let start = crate::bind::hidden::get(&state, "__start", context)?;
    if crate::dom::contains::contains(&removed.clone().into(), &[start], context)?.to_boolean() {
      crate::bind::hidden::set(&state, "__start", parent.clone().into(), context)?;
      crate::bind::hidden::set(&state, "__retargeted", true.into(), context)?;
    }
  }
  Ok(())
}

#[cfg(test)]
mod tests {
  #[test]
  fn removal_moves_enclosed_starts_and_reselection_restores_offset_zero() -> boa_engine::JsResult<()>
  {
    let mut world = crate::test_world::world();
    let context = &mut world.context;
    let parent = world.element;
    let child = crate::dom::make_text::make_text("child", context)?;
    crate::dom::link_node::link_node(&parent, &child, 0, context)?;
    let former = crate::bind::hidden::get(&parent, "__parent", context)?;
    let outside = crate::dom::make_range::make_range(&former.as_object().unwrap(), context)?;
    let inside = crate::dom::make_range::make_range(&child, context)?;
    let here = crate::dom::make_range::make_range(&parent, context)?;
    let garbage = crate::dom::make_range::make_range(&parent, context)?;
    drop(garbage);
    boa_engine::gc::force_collect();
    let extra = crate::dom::make_range::make_range(&parent, context)?;
    assert_eq!(
      context
        .get_data::<crate::dom::live_ranges::LiveRanges>()
        .unwrap()
        .len(),
      4
    );
    let key = boa_engine::JsString::from("startContainer");
    assert_eq!(inside.get(key.clone(), context)?, child.clone().into());
    crate::dom::unlink_node::unlink_node(&parent, context)?;
    for range in [&inside, &here, &outside, &extra] {
      assert_eq!(range.get(key.clone(), context)?, former);
    }
    let arg = [crate::dom::make_text::make_text("new", context)?.into()];
    let this = boa_engine::JsValue::from(inside);
    let (_, message) = crate::test_world::refusal(
      crate::dom::range_insert_node::range_insert_node(&this, &arg, context),
      context,
    );
    assert!(message.contains("offset after removal"), "{message}");
    crate::dom::select_node_contents::select_node_contents(
      &this,
      &[parent.clone().into()],
      context,
    )?;
    crate::dom::range_insert_node::range_insert_node(&this, &arg, context)?;
    assert_eq!(
      crate::dom::children_of::children_of(&parent, context)?.len(),
      2
    );
    crate::dom::range_insert_node::range_insert_node(&outside.into(), &arg, context)?;
    Ok(())
  }
}
