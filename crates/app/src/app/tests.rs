use eddie_core::shortcuts::{BINDINGS, Chord, KeyName};
use rune::{Key, KeyEvent, Mods};

/// The letter a chord's key types alone, as the window reports it.
fn base(chord: Chord) -> Option<char> {
    match chord.key {
        KeyName::Char(key) => Some(key),
        KeyName::Space => Some(' '),
        _ => None,
    }
}

/// The event the window gets for a chord: Ctrl with a character
/// arrives as a command, a plain character as the text it types.
fn event(chord: Chord) -> KeyEvent {
    let key = match chord.key {
        KeyName::Char(key) if chord.command => Key::Command(key),
        // What Option types on a Mac, never the letter itself.
        KeyName::Char(_) if chord.alt => Key::Text("§".to_owned()),
        KeyName::Char(key) if chord.shift => Key::Text(key.to_uppercase().collect()),
        KeyName::Char(key) => Key::Text(key.to_string()),
        KeyName::Space => Key::Text(" ".to_owned()),
        KeyName::Left => Key::Left,
        KeyName::Right => Key::Right,
        KeyName::Up => Key::Up,
        KeyName::Down => Key::Down,
        KeyName::Home => Key::Home,
        KeyName::End => Key::End,
        KeyName::Delete => Key::Delete,
        KeyName::Backspace => Key::Backspace,
        KeyName::Escape => Key::Escape,
        KeyName::Function(number) => Key::Function(number),
    };
    KeyEvent {
        key,
        mods: Mods {
            cmd: chord.command,
            ctrl: chord.command,
            shift: chord.shift,
            alt: chord.alt,
            ..Mods::default()
        },
    }
}

/// The window has asked for its next frame, not for a later timer such
/// as a tooltip's.
fn poll_is_due(rt: &rune::Runtime<super::Ui>) -> bool {
    rt.wake_deadline()
        .is_some_and(|due| due <= rt.clock + crate::testing::FRAME)
}

/// Rune polls before it runs a frame's handlers. Space sets the editor
/// playing after that frame's poll, so without another poll playback
/// never starts and nothing asks for a later frame.
#[test]
fn a_key_is_followed_by_a_poll() {
    use crate::testing;
    let mut rt = testing::window(super::Ui::headless());
    assert_eq!(
        rt.wake_deadline(),
        None,
        "a resting window asks for no frame"
    );
    testing::input_arrives();
    rt.key(KeyEvent {
        key: Key::Text(" ".to_owned()),
        mods: Mods::default(),
    });
    rt.frame(testing::FRAME);
    assert!(rt.state.editor.playing, "Space plays");
    assert!(
        poll_is_due(&rt),
        "nothing would poll the editor after the key"
    );
}

/// The same for the pointer: a press handled after the poll.
#[test]
fn a_press_is_followed_by_a_poll() {
    use crate::testing;
    let mut rt = testing::window(super::Ui::headless());
    let (x, y) = rt.find("transport-PlayPause").expect("the play button");
    testing::input_arrives();
    rt.pointer_move(x, y);
    rt.frame(testing::FRAME);
    testing::input_arrives();
    rt.pointer_down(x, y);
    rt.frame(testing::FRAME);
    rt.frame(testing::FRAME);
    testing::input_arrives();
    rt.pointer_up(x, y);
    rt.frame(testing::FRAME);
    assert!(rt.state.editor.playing, "the button plays");
    assert!(
        poll_is_due(&rt),
        "nothing would poll the editor after the press"
    );
}

/// A binding whose key the window cannot name would never fire.
#[test]
fn every_bound_chord_is_one_the_window_can_read() {
    for binding in BINDINGS {
        for chord in binding.keys {
            assert_eq!(
                super::chord(&event(*chord), base(*chord)),
                Some(*chord),
                "{:?} never reaches {:?}",
                chord,
                binding.action
            );
        }
    }
}

#[test]
fn hidden_bin_search_loses_focus_and_esc_closes_pickers_before_modals() {
    use crate::testing;
    use eddie_core::Action;

    let mut rt = testing::window(super::Ui::headless());
    rt.state.search.focused = true;
    rt.state.bin_graphics = true;
    rt.frame(testing::FRAME);
    assert!(
        !rt.state.search.focused && !rt.state.typing(),
        "switching to Graphics must blur hidden bin search"
    );

    // Esc closes Settings Format dropdown before closing Settings itself.
    rt.state.show_settings = true;
    rt.state.settings.formats_open = true;
    rt.state.act(Action::Deselect);
    assert!(!rt.state.settings.formats_open);
    assert!(rt.state.show_settings, "Settings must stay open");
    rt.state.act(Action::Deselect);
    assert!(!rt.state.show_settings);

    // Esc cancels Chroma key eyedropper before deselecting the clip.
    rt.state.editor.run_console("addTitle('A', 0, 2)".into());
    let id = rt.state.editor.timeline.clips[0].id;
    rt.state.editor.selected = Some(id);
    rt.state.key_pick = Some(id);
    rt.state.act(Action::Deselect);
    assert_eq!(rt.state.key_pick, None);
    assert_eq!(rt.state.editor.selected, Some(id));
}

#[test]
fn title_drag_coalesces_into_one_undo_step() {
    use crate::testing;

    let mut ui = super::Ui::headless();
    ui.editor.run_console("addTitle('Drag me', 0, 2)".into());
    let id = ui.editor.timeline.clips[0].id;
    let mut rt = testing::window(ui);
    rt.frame(testing::FRAME);

    // Simulate a multi-frame title drag on the monitor: pointer_held must stay true.
    let before = rt.state.editor.timeline.clip(id).unwrap().clone();
    let look = before.text;
    rt.state.title_drag = Some((before, look));
    for step in 1..=5 {
        rt.state.editor.timeline.clip_mut(id).unwrap().text.x = f64::from(step) * 0.05;
        rt.frame(testing::FRAME);
    }
    rt.state.title_drag = None;
    rt.frame(testing::FRAME);

    assert!(rt.state.editor.step_history(false), "one undo step");
    assert_eq!(
        rt.state.editor.timeline.clip(id).unwrap().text.x,
        0.0,
        "a single Undo must revert the entire drag, not one frame"
    );
}
