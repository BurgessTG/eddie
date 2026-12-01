use super::*;
use crate::editor::media::{AssetState, BinAsset};
use crate::editor::sweep;

/// An editor whose bin holds a 10 s video with sound, placed from 1 s
/// of the source for 4 s.
fn editor_with_video() -> (Editor, ClipId) {
    let mut editor = Editor::headless();
    editor.assets.push(BinAsset {
        info: openreel_media::MediaInfo {
            path: "/media/a.mp4".to_owned(),
            name: "a.mp4".to_owned(),
            duration: 10.0,
            width: 320,
            height: 180,
            fps: 30.0,
            has_video: true,
            has_audio: true,
            photo: false,
            alpha: false,
        },
        size_bytes: 0,
        state: AssetState::Ready,
        peaks: Vec::new(),
        beats: None,
        thumbs: Vec::new(),
        sweep: sweep::SweepData::default(),
    });
    let video = editor.timeline.add_media_clip(
        "Picture",
        ClipKind::Video,
        0,
        2.0,
        4.0,
        1.0,
        "/media/a.mp4",
    );
    (editor, video)
}

fn timing(editor: &Editor, id: ClipId) -> (f64, f64) {
    let clip = editor.timeline.clip(id).unwrap();
    (clip.duration, clip.source_in)
}

#[test]
fn transform_edits_stay_drawable_and_fill_covers_the_canvas() {
    let (mut editor, video) = editor_with_video();
    let transform = |editor: &Editor| editor.timeline.clip(video).unwrap().transform;
    editor.edit_clip_transform(video, |t| {
        t.scale = 0.0;
        t.rotation = -90.0;
        t.crop_right = 0.1;
        t.crop_left = 0.9;
    });
    let t = transform(&editor);
    assert_eq!((t.scale, t.rotation), (MIN_SCALE, 270.0));
    assert!((t.crop_right - 0.1).abs() < 1e-6, "{t:?}");
    assert!((t.crop_left - 0.85).abs() < 1e-6 && t.is_valid(), "{t:?}");

    // A square canvas from 320x180: 180x180. Fill covers it; Fit
    // brings back the whole (cropped) picture, centred.
    editor.edit_clip_transform(video, |t| {
        *t = Transform {
            x: 0.3,
            ..Transform::default()
        }
    });
    editor.set_format(openreel_engine::Format::Square);
    assert_eq!(editor.canvas(), (180, 180));
    editor.fit_clip(video, true);
    let t = transform(&editor);
    assert!(
        (t.scale - 320.0 / 180.0).abs() < 1e-9 && t.x == 0.0,
        "{t:?}"
    );
    let placed = openreel_engine::place((180.0, 180.0), (320.0, 180.0), &t);
    assert!(placed.covers((180.0, 180.0)));
    editor.fit_clip(video, false);
    assert!(transform(&editor).is_identity());

    // Only pictures move.
    let audio = editor.timeline.detach_audio(video).unwrap();
    editor.edit_clip_transform(audio, |t| t.scale = 2.0);
    editor.set_clip_background(audio, Background::Blur);
    let audio = editor.timeline.clip(audio).unwrap();
    assert!(audio.transform.is_identity() && audio.background == Background::Black);
}

#[test]
fn timing_stays_inside_the_source_and_a_linked_partner_follows() {
    let (mut editor, video) = editor_with_video();
    let audio = editor.timeline.detach_audio(video).unwrap();

    // Longer than the source has left from 1 s in.
    editor.set_clip_duration(video, 20.0);
    assert_eq!(timing(&editor, video), (9.0, 1.0));
    assert_eq!(timing(&editor, audio), (9.0, 1.0));

    // Starting later leaves less of the source to play.
    editor.set_clip_source_in(audio, 8.0);
    assert_eq!(timing(&editor, audio), (2.0, 8.0));
    assert_eq!(timing(&editor, video), (2.0, 8.0));

    // Past the end of the source, the shortest clip is kept.
    editor.set_clip_source_in(video, 30.0);
    assert_eq!(timing(&editor, video), (MIN_DURATION, 10.0));
    let (linked_duration, linked_source_in) = timing(&editor, audio);
    assert!((linked_duration - MIN_DURATION).abs() < 1e-9);
    assert_eq!(linked_source_in, 10.0);

    editor.set_clip_duration(video, f64::NAN);
    editor.set_clip_source_in(video, f64::INFINITY);
    assert_eq!(timing(&editor, video), (MIN_DURATION, 10.0));
}

#[test]
fn a_one_frame_scene_keeps_its_length_until_its_duration_is_edited() {
    let (mut editor, _) = editor_with_video();
    let scene = editor.timeline.add_media_clip(
        "Insert",
        ClipKind::Video,
        1,
        0.0,
        0.03,
        1.0,
        "/media/a.mp4",
    );
    editor.set_clip_source_in(scene, 2.0);
    assert_eq!(timing(&editor, scene), (0.03, 2.0));
    editor.set_clip_duration(scene, 0.05);
    assert_eq!(timing(&editor, scene), (MIN_DURATION, 2.0));
}

#[test]
fn a_title_is_bounded_only_by_the_shortest_duration() {
    let mut editor = Editor::headless();
    let title = editor
        .timeline
        .add_clip("Hello", ClipKind::Title, 0, 0.0, 3.0, 0.0);
    editor.set_clip_duration(title, 0.01);
    assert_eq!(timing(&editor, title), (MIN_DURATION, 0.0));
    editor.set_clip_duration(title, 500.0);
    assert_eq!(timing(&editor, title), (500.0, 0.0));
}

#[test]
fn start_moves_a_linked_pair_together() {
    let (mut editor, video) = editor_with_video();
    let audio = editor.timeline.detach_audio(video).unwrap();
    editor.set_clip_start(audio, 5.0);
    assert_eq!(editor.timeline.clip(video).unwrap().start, 5.0);
    assert_eq!(editor.timeline.clip(audio).unwrap().start, 5.0);
    editor.set_clip_start(video, -3.0);
    assert_eq!(editor.timeline.clip(audio).unwrap().start, 0.0);
}

#[test]
fn details_keeps_the_loudest_gain_a_script_can_set() {
    use crate::scripting::ScriptCommand;

    let (mut editor, video) = editor_with_video();
    let louder = ScriptCommand::SetVolume {
        clip: video,
        value: 9.0,
    };
    editor.apply_edit(vec![louder]).unwrap();
    let scripted = editor.timeline.clip(video).unwrap().volume;
    assert_eq!(scripted, 2.0);
    // Showing the clip and applying what the field reads back is no edit.
    editor.set_clip_volume(video, scripted);
    assert_eq!(editor.timeline.clip(video).unwrap().volume, scripted);
}

#[test]
fn gain_opacity_and_fades_are_clamped() {
    let (mut editor, video) = editor_with_video();
    editor.set_clip_volume(video, 4.0);
    editor.set_clip_opacity(video, -0.5);
    editor.set_clip_fades(video, Some(-1.0), None);
    let clip = editor.timeline.clip(video).unwrap();
    assert_eq!((clip.volume, clip.opacity), (MAX_VOLUME, 0.0));
    assert_eq!((clip.fade_in, clip.fade_out), (0.0, 0.0));
    editor.set_clip_fades(video, None, Some(1.25));
    let clip = editor.timeline.clip(video).unwrap();
    assert_eq!((clip.fade_in, clip.fade_out), (0.0, 1.25));
}

#[test]
fn detach_and_unlink_say_what_happened() {
    let (mut editor, video) = editor_with_video();
    let before = editor.clip_details(video).unwrap();
    assert!(before.embedded_audio_choice && before.can_detach && before.can_remove_silence);
    assert!(!before.can_caption && before.linked_name.is_none());

    editor.detach_clip_audio(video);
    assert_eq!(editor.status, "Audio detached.");
    let audio = editor.selected.expect("the new audio clip is selected");
    assert_eq!(editor.timeline.clip(audio).unwrap().kind, ClipKind::Audio);
    let linked = editor.clip_details(video).unwrap();
    assert!(!linked.embedded_audio_choice && !linked.can_detach);
    // Each side names the other: the engine calls the new clip
    // "<picture> (audio)".
    assert_eq!(linked.linked_name.as_deref(), Some("Picture (audio)"));
    assert_eq!(
        editor.clip_details(audio).unwrap().linked_name.as_deref(),
        Some("Picture")
    );

    editor.detach_clip_audio(video);
    assert_eq!(editor.status, "This clip's audio is already detached.");

    editor.unlink_clip(audio);
    assert_eq!(editor.status, "Picture and audio unlinked.");
    editor.unlink_clip(audio);
    assert_eq!(editor.status, "This clip is not linked.");

    let title = editor
        .timeline
        .add_clip("Hello", ClipKind::Title, 1, 0.0, 3.0, 0.0);
    editor.detach_clip_audio(title);
    assert_eq!(editor.status, "This clip has no detachable audio.");
    let details = editor.clip_details(title).unwrap();
    assert!(!details.has_source && !details.can_remove_silence && !details.can_caption);
}

#[test]
fn split_needs_the_playhead_inside_the_clip() {
    let (mut editor, video) = editor_with_video();
    editor.selected = Some(video);
    editor.playhead = 1.0;
    editor.split_clip_at_playhead(video);
    assert_eq!(editor.status, "Playhead is not inside the selected clip.");
    assert_eq!(editor.selected, Some(video));

    editor.playhead = 3.0;
    editor.split_clip_at_playhead(video);
    assert_eq!(editor.status, "Clip split at playhead.");
    let right = editor.selected.unwrap();
    assert_ne!(right, video);
    assert_eq!(editor.timeline.clip(right).unwrap().start, 3.0);
    assert_eq!(editor.timeline.clip(video).unwrap().duration, 1.0);
}
