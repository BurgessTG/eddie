//! Shapes and stickers: pictures the editor draws, placed over the video,
//! kept out of the bin and drawn again when a project opens elsewhere.

use openreel_engine::{Graphic, Rgb, ShapeKind};

use super::*;
use crate::editor::graphics::GRAPHIC_SCALE;

fn video(path: &str) -> BinAsset {
    BinAsset {
        info: MediaInfo {
            path: path.to_owned(),
            name: path.to_owned(),
            duration: 10.0,
            width: 320,
            height: 180,
            fps: 30.0,
            has_video: true,
            has_audio: false,
            photo: false,
            alpha: false,
        },
        size_bytes: 0,
        state: AssetState::Ready,
        peaks: Vec::new(),
        beats: None,
        thumbs: Vec::new(),
        sweep: sweep::SweepData::default(),
    }
}

fn run(app: &mut Editor, code: &str) -> Result<String, String> {
    let mut engine = ScriptEngine::new()?;
    let (output, commands) = engine.eval_checked(code, &app.script_state_json())?;
    app.apply_edit(commands)?;
    Ok(output)
}

/// An editor with a 10 s video on lane 0 that keeps its drawings in
/// `dir`.
fn editor_with_video(dir: &Path) -> Editor {
    let mut app = Editor::headless();
    app.graphics_dir = Some(dir.to_path_buf());
    app.assets.push(video("a.mp4"));
    app.timeline
        .add_media_clip("a.mp4", ClipKind::Video, 0, 0.0, 10.0, 0.0, "a.mp4");
    app.commit_history();
    app
}

fn graphic_clips(app: &Editor) -> Vec<&Clip> {
    app.timeline
        .clips
        .iter()
        .filter(|clip| clip.graphic.is_some())
        .collect()
}

#[test]
fn shapes_and_stickers_are_drawn_over_the_video_and_kept_out_of_the_bin() {
    let dir = std::env::temp_dir().join(format!("eddie-graphics-{}", std::process::id()));
    let mut app = editor_with_video(&dir);
    let output = run(
        &mut app,
        "const s = addShape({kind: 'heart', fill: '#FF3B30'}, 2, 4);
         const t = addSticker('Fire', 1);
         setShape(s, {kind: 'star', outline: '#FFFFFF'});
         return [stickers().length, stickers().includes('thumbs-up')];",
    )
    .unwrap();
    assert_eq!(output, "[53,true]");

    let video_lane = app
        .timeline
        .clips
        .iter()
        .find(|clip| clip.graphic.is_none())
        .unwrap()
        .track;
    let graphics = graphic_clips(&app);
    assert_eq!(graphics.len(), 2);
    let star = graphics.iter().find(|clip| clip.name == "Star").unwrap();
    let fire = graphics.iter().find(|clip| clip.name == "Fire").unwrap();
    assert_eq!((fire.start, fire.duration), (1.0, 3.0));
    assert_eq!((star.start, star.duration), (2.0, 4.0));
    let Some(Graphic::Shape(shape)) = &star.graphic else {
        panic!("not a shape: {:?}", star.graphic)
    };
    // A new kind brings its own proportions; the colours chosen stay.
    assert_eq!(shape.kind, ShapeKind::Star);
    assert_eq!(shape.ratio, ShapeKind::Star.natural_ratio());
    assert_eq!(
        (shape.fill, shape.outline),
        (Some(Rgb(255, 59, 48)), Some(Rgb::WHITE))
    );
    for clip in &graphics {
        assert!(clip.kind == ClipKind::Video && clip.photo, "{}", clip.name);
        assert_eq!(clip.transform.scale, GRAPHIC_SCALE);
        assert!(clip.track < video_lane, "{} is under the video", clip.name);
        let source = clip.source.as_deref().unwrap();
        assert!(Path::new(source).starts_with(&dir) && Path::new(source).is_file());
        assert!(app.asset(source).is_some_and(|asset| asset.info.alpha));
    }
    // The star's file is its new drawing, not the heart's.
    assert!(star.source.as_deref().unwrap().contains("star-"));

    // Nothing joins the bin, and the canvas stays the video's.
    let state: serde_json::Value = serde_json::from_str(&app.script_state_json()).unwrap();
    assert_eq!(state["assets"].as_array().unwrap().len(), 1);
    assert_eq!(app.canvas(), (320, 180));
    let findings = run(&mut app, "return inspect().map((f) => f.kind);").unwrap();
    assert!(!findings.contains("missing-media"), "{findings}");

    // Drawing is left out of the edit's time budget (three new drawings
    // took over 250 ms above in a debug build), so the number of new ones
    // is bounded instead; the edit is undone whole.
    let before = app.timeline.clips.len();
    let many = "for (let i = 0; i < 17; i++) addShape({fill: '#0000' + (16 + i).toString(16)}, 0);";
    let refused = run(&mut app, many).unwrap_err();
    assert!(refused.contains("at most 16 new"), "{refused}");
    assert_eq!(app.timeline.clips.len(), before);
    for (code, error) in [
        ("addSticker('nope')", "stickers() lists"),
        ("addShape({fill: null})", "needs a fill or an outline"),
        ("addShape('hexagon')", "kind is one of"),
        ("setShape(1, {fill: '#000000'})", "needs a shape"),
    ] {
        let refused = run(&mut app, code).unwrap_err();
        assert!(refused.contains(error), "{code}: {refused}");
    }
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn a_saved_graphic_is_drawn_again_where_its_file_is_gone() {
    let base = std::env::temp_dir().join(format!("eddie-graphics-open-{}", std::process::id()));
    let mut app = editor_with_video(&base.join("here"));
    run(&mut app, "addSticker('rocket', 0); addShape('arrow', 4);").unwrap();
    let path = base.join("cut.eddie");
    app.save_project_to(&path).unwrap();
    let saved: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    assert_eq!(saved["media"], serde_json::json!(["a.mp4"]));

    // Opened where the drawings were never made, as on another computer.
    let elsewhere = base.join("elsewhere");
    let mut reopened = Editor::headless();
    reopened.graphics_dir = Some(elsewhere.clone());
    reopened.open_project(&path).unwrap();
    let graphics = graphic_clips(&reopened);
    assert_eq!(graphics.len(), 2);
    for clip in graphics {
        let source = clip.source.as_deref().unwrap();
        assert!(
            Path::new(source).starts_with(&elsewhere) && Path::new(source).is_file(),
            "{source}"
        );
        assert!(reopened.asset(source).is_some());
    }
    assert!(reopened
        .assets
        .iter()
        .all(|asset| asset.info.path == "a.mp4"));
    assert!(!reopened.has_unsaved_changes());
    let _ = std::fs::remove_dir_all(base);
}

#[test]
fn a_shape_slider_shows_drafts_while_held_and_draws_in_full_when_let_go() {
    let dir = std::env::temp_dir().join(format!("eddie-graphics-drag-{}", std::process::id()));
    let mut app = editor_with_video(&dir);
    run(&mut app, "addShape({kind: 'star', fill: '#FF3B30'}, 0);").unwrap();
    app.end_frame(false, false);
    let id = graphic_clips(&app)[0].id;
    let source = |app: &Editor| app.timeline.clip(id).unwrap().source.clone().unwrap();
    let size = |app: &Editor, path: &str| {
        let info = &app.asset(path).unwrap().info;
        (info.width, info.height)
    };
    let pngs = || std::fs::read_dir(&dir).unwrap().count();
    let before = source(&app);
    assert_eq!(pngs(), 1);

    // A slider is dragged: the pointer went down in an earlier frame.
    app.end_frame(true, false);
    let mut drafts = Vec::new();
    for ratio in [1.5, 0.5, 1.2] {
        app.edit_clip_shape(id, |shape| shape.ratio = ratio);
        let draft = source(&app);
        // As wide as the monitor's picture, so a tall shape keeps its
        // detail there: 960 by 1920 at half as wide as tall.
        let (width, height) = size(&app, &draft);
        assert_eq!(width, PREVIEW_W, "ratio {ratio}");
        assert_eq!(
            height,
            (f64::from(PREVIEW_W) / ratio / 2.0).round() as u32 * 2
        );
        assert!(Path::new(&draft).is_file());
        drafts.push(draft);
        app.end_frame(true, false);
    }

    // Let go: one full drawing, the drafts gone, one undo step.
    app.end_frame(false, false);
    let after = source(&app);
    assert!(!drafts.contains(&after) && after != before);
    assert_eq!(size(&app, &after), (2160, 1800));
    assert_eq!(pngs(), 2, "only the first and the last drawing are kept");
    for draft in &drafts {
        assert!(!Path::new(draft).exists() && app.asset(draft).is_none());
    }
    assert!(app.step_history(false));
    assert_eq!(source(&app), before);
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn shape_edit_invalidates_still_key_and_undo_during_drag_preserves_redo_draft() {
    let dir = std::env::temp_dir().join(format!("eddie-graphics-undo-{}", std::process::id()));
    let mut app = editor_with_video(&dir);
    run(&mut app, "addShape({kind: 'star', fill: '#FF3B30'}, 0);").unwrap();
    app.end_frame(false, false);
    let id = graphic_clips(&app)[0].id;
    let first_key = app.still_target(0.0, PREVIEW_W).unwrap().key;

    // Editing a shape while paused changes its StillKey so stale stills are never reused.
    app.edit_clip_shape(id, |shape| {
        shape.fill = Some(openreel_engine::Rgb::parse("#0078FF").unwrap());
    });
    app.end_frame(false, false);
    let edited_key = app.still_target(0.0, PREVIEW_W).unwrap().key;
    assert_ne!(
        first_key, edited_key,
        "editing a shape must produce a distinct StillKey"
    );

    // Undo mid-drag then release pointer: Redo must still have its draft file on disk.
    app.end_frame(true, false);
    app.edit_clip_shape(id, |shape| shape.ratio = 1.6);
    let draft = app.timeline.clip(id).unwrap().source.clone().unwrap();
    assert!(Path::new(&draft).is_file());
    assert!(app.step_history(false), "undo mid-drag");
    app.end_frame(false, false);
    assert!(
        Path::new(&draft).is_file(),
        "draft referenced by Redo stack must not be deleted"
    );
    assert!(app.step_history(true), "redo back to drafted shape");
    assert_eq!(
        app.timeline.clip(id).unwrap().source.as_deref(),
        Some(draft.as_str())
    );
    let _ = std::fs::remove_dir_all(dir);
}
