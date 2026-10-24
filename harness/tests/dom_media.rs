//! The DOM host's media, focus, fullscreen and picture-in-picture state.
//!
//! What the shipped click / ended / play listeners drive: `muted`, `paused`, `currentTime`, `play()`,
//! `pause()`, `focus()`, `document.activeElement`, and the two exits that REJECT when nothing is active.
//!
//! Revision History
//! - 2026-10-23T00:00:00Z @AI(PRD-875-EXT P1): NEW.

// The harness's dependencies are used by the library; the house marker keeps
// `unused_crate_dependencies` quiet for this test target.
extern crate boa_engine as _;
extern crate thiserror as _;
extern crate url as _;

mod common;

use common::Failure;

fn yes() -> serde_json::Value {
  serde_json::json!(true)
}

fn no() -> serde_json::Value {
  serde_json::json!(false)
}

/// `const video = document.createElement("video");`
fn make_video() -> std::result::Result<common::Stmt, Failure> {
  common::bind(
    "video",
    common::call(
      common::name("document")?,
      "createElement",
      std::vec![common::text("video")],
    )?,
  )
}

#[test]
fn a_new_video_starts_unmuted_paused_and_at_zero() -> std::result::Result<(), Failure> {
  // Test: `muted` is false, `paused` is true, `currentTime` is 0.
  // Justification: the shipped click listener writes `muted` and `currentTime` and reads nothing back; the
  // vectors need the starting state to be a browser's, or a "set" would be indistinguishable from a no-op.
  let body = std::vec![
    make_video()?,
    common::set_global("muted", common::dot(common::name("video")?, "muted")?)?,
    common::set_global("paused", common::dot(common::name("video")?, "paused")?)?,
    common::set_global("time", common::dot(common::name("video")?, "currentTime")?)?,
  ];
  std::assert_eq!(
    common::values(body, &["muted", "paused", "time"])?,
    std::vec![no(), yes(), serde_json::json!(0)]
  );
  std::result::Result::Ok(())
}

#[test]
fn play_and_pause_toggle_paused_and_play_returns_a_promise_that_resolves()
-> std::result::Result<(), Failure> {
  // Test: after `play()` paused is false, after `pause()` it is true again; the promise `play()` returns
  // has a `.catch`, and the session ends clean (a resolved promise, so nothing is left unhandled).
  // Justification: the shipped listener calls `film.play().catch(() => {})`; both calls must exist.
  let body = std::vec![
    make_video()?,
    common::run(common::call(
      common::call(common::name("video")?, "play", std::vec![])?,
      "catch",
      std::vec![common::thunk(std::vec![])]
    )?),
    common::set_global("after_play", common::dot(common::name("video")?, "paused")?)?,
    common::run(common::call(common::name("video")?, "pause", std::vec![])?),
    common::set_global(
      "after_pause",
      common::dot(common::name("video")?, "paused")?
    )?,
  ];
  std::assert_eq!(
    common::values(body, &["after_play", "after_pause"])?,
    std::vec![no(), yes()]
  );
  std::result::Result::Ok(())
}

#[test]
fn focus_moves_the_active_element_only_for_an_element_in_the_document()
-> std::result::Result<(), Failure> {
  // Test: the active element starts as the body; focusing an attached element makes it active; focusing a
  // detached one changes nothing.
  // Justification: the ended listener does `watch.focus()` and a later `target.contains(document.activeElement)`.
  let body = std::vec![
    common::bind(
      "attached",
      common::call(
        common::name("document")?,
        "createElement",
        std::vec![common::text("button")]
      )?
    )?,
    common::bind(
      "detached",
      common::call(
        common::name("document")?,
        "createElement",
        std::vec![common::text("button")]
      )?
    )?,
    common::run(common::call(
      common::dot(common::name("document")?, "body")?,
      "appendChild",
      std::vec![common::name("attached")?]
    )?),
    common::set_global(
      "starts_on_body",
      common::same(
        common::dot(common::name("document")?, "activeElement")?,
        common::dot(common::name("document")?, "body")?
      )
    )?,
    common::run(common::call(
      common::name("detached")?,
      "focus",
      std::vec![]
    )?),
    common::set_global(
      "detached_ignored",
      common::same(
        common::dot(common::name("document")?, "activeElement")?,
        common::dot(common::name("document")?, "body")?
      )
    )?,
    common::run(common::call(
      common::name("attached")?,
      "focus",
      std::vec![]
    )?),
    common::set_global(
      "attached_active",
      common::same(
        common::dot(common::name("document")?, "activeElement")?,
        common::name("attached")?
      )
    )?,
  ];
  std::assert_eq!(
    common::values(
      body,
      &["starts_on_body", "detached_ignored", "attached_active"]
    )?,
    std::vec![yes(), yes(), yes()]
  );
  std::result::Result::Ok(())
}

#[test]
fn exiting_fullscreen_with_nothing_fullscreen_rejects_and_an_unhandled_rejection_fails_the_session()
-> std::result::Result<(), Failure> {
  // Test: `document.exitFullscreen()` with no fullscreen element is a rejected promise; with no `.catch`
  // the session FAILS, naming the reason; with `.catch(() => {})` it passes.
  // Justification: this is exactly why the shipped listener writes `.catch((): void => {})`; a host that
  // resolved here would make the missing `.catch` invisible.
  let bare = std::vec![common::run(common::call(
    common::name("document")?,
    "exitFullscreen",
    std::vec![]
  )?)];
  match common::failure_of(bare)? {
    typewright_boa::harness_error::HarnessError::ScriptFailed { message, .. } => {
      std::assert!(
        message.contains("fullscreenElement is not set"),
        "{message}"
      );
    }
    other => std::panic!("expected ScriptFailed, got {other:?}"),
  }
  let handled = std::vec![common::run(common::call(
    common::call(common::name("document")?, "exitFullscreen", std::vec![])?,
    "catch",
    std::vec![common::thunk(std::vec![])],
  )?)];
  std::assert!(common::values(handled, &[]).is_ok());
  std::result::Result::Ok(())
}

#[test]
fn fullscreen_and_picture_in_picture_are_entered_and_exited_by_their_requests()
-> std::result::Result<(), Failure> {
  // Test: both slots start null; `requestFullscreen` / `requestPictureInPicture` set them to the video;
  // each exit clears its own slot and leaves the other alone.
  // Justification: the click listener checks `pictureInPictureElement === film` and the ended listener
  // checks `fullscreenElement === target`; a vector must be able to put the page in either state.
  let doc = || common::name("document");
  let body = std::vec![
    make_video()?,
    common::set_global("fs_before", common::dot(doc()?, "fullscreenElement")?)?,
    common::set_global(
      "pip_before",
      common::dot(doc()?, "pictureInPictureElement")?
    )?,
    common::run(common::call(
      common::name("video")?,
      "requestFullscreen",
      std::vec![]
    )?),
    common::run(common::call(
      common::name("video")?,
      "requestPictureInPicture",
      std::vec![]
    )?),
    common::set_global(
      "fs_set",
      common::same(
        common::dot(doc()?, "fullscreenElement")?,
        common::name("video")?
      )
    )?,
    common::set_global(
      "pip_set",
      common::same(
        common::dot(doc()?, "pictureInPictureElement")?,
        common::name("video")?
      )
    )?,
    common::run(common::call(doc()?, "exitFullscreen", std::vec![])?),
    common::set_global("fs_after", common::dot(doc()?, "fullscreenElement")?)?,
    common::set_global(
      "pip_untouched",
      common::same(
        common::dot(doc()?, "pictureInPictureElement")?,
        common::name("video")?
      )
    )?,
    common::run(common::call(doc()?, "exitPictureInPicture", std::vec![])?),
    common::set_global("pip_after", common::dot(doc()?, "pictureInPictureElement")?)?,
  ];
  std::assert_eq!(
    common::values(
      body,
      &[
        "fs_before",
        "pip_before",
        "fs_set",
        "pip_set",
        "fs_after",
        "pip_untouched",
        "pip_after"
      ]
    )?,
    std::vec![
      serde_json::Value::Null,
      serde_json::Value::Null,
      yes(),
      yes(),
      serde_json::Value::Null,
      yes(),
      serde_json::Value::Null
    ]
  );
  std::result::Result::Ok(())
}

#[test]
fn a_video_property_the_script_wrote_reads_back_through_the_element()
-> std::result::Result<(), Failure> {
  // Test: `video.muted = true` and `video.currentTime = 12.5` are visible on the element afterwards.
  // Justification: the shipped listeners assign both; a vector proves they did by reading them back.
  let assign =
    |property: &str, value: common::Expr| -> std::result::Result<common::Stmt, Failure> {
      std::result::Result::Ok(common::run(
        typewright::domain::ts_module::expr::Expr::assign(
          typewright::domain::ts_module::reference::Reference::member(
            common::name("video")?,
            typewright::domain::ts_module::member_name::MemberName::new(property)?,
          ),
          value,
        ),
      ))
    };
  let body = std::vec![
    make_video()?,
    assign(
      "muted",
      typewright::domain::ts_module::expr::Expr::boolean(true)
    )?,
    assign(
      "currentTime",
      typewright::domain::ts_module::expr::Expr::number(12.5)
    )?,
    common::set_global("muted", common::dot(common::name("video")?, "muted")?)?,
    common::set_global("time", common::dot(common::name("video")?, "currentTime")?)?,
  ];
  std::assert_eq!(
    common::values(body, &["muted", "time"])?,
    std::vec![yes(), serde_json::json!(12.5)]
  );
  std::result::Result::Ok(())
}
