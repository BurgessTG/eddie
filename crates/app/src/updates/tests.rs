use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;

use eddie_core::update::Channel;

use super::State;
use crate::app::Ui;
use crate::testing::{frames, shown, tooltip, window};

/// Serves `update.json` for tagged releases over loopback HTTP, and 404
/// for everything else. Returns the base URL.
fn releases(version: &str) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    let body = serde_json::json!({
        "version": version, "build": 1, "commit": "abc1234",
        "notes": format!("{base}/tag/v{version}"),
    })
    .to_string();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { continue };
            let mut reader = BufReader::new(stream.try_clone().unwrap());
            let mut request = String::new();
            if reader.read_line(&mut request).is_err() {
                continue;
            }
            let mut line = String::new();
            while reader.read_line(&mut line).is_ok_and(|n| n > 2) {
                line.clear();
            }
            let found = request.contains(" /latest/download/update.json ");
            let (status, body) = if found {
                ("200 OK", body.as_str())
            } else {
                ("404 Not Found", "")
            };
            let _ = write!(
                stream,
                "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
        }
    });
    base
}

/// Frames until `key` shows, or 5 seconds.
fn wait_for(rt: &mut rune::Runtime<Ui>, key: &str) -> bool {
    let started = std::time::Instant::now();
    while started.elapsed().as_secs() < 5 {
        frames(rt, 1);
        if shown(rt, key) {
            return true;
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    false
}

#[test]
fn a_newer_release_shows_in_the_window_with_what_to_do() {
    let mut ui = Ui::headless();
    ui.updates = State::new(Some(releases("99.0.0")));
    let mut rt = window(ui);
    assert!(wait_for(&mut rt, "update"), "the release is offered");
    let words = tooltip(&mut rt, "update").expect("the control explains itself");
    if eddie_core::update::SELF_INSTALLS {
        assert!(words.contains("signed by its publisher"), "{words}");
    } else {
        assert!(words.contains("package manager"), "{words}");
    }
    assert!(
        words.contains("/tag/v99.0.0"),
        "it names the notes: {words}"
    );

    // Turning updates off takes the offer away.
    rt.state.editor.settings.updates = Channel::Off;
    frames(&mut rt, 3);
    assert!(!shown(&rt, "update"));
}

#[test]
fn an_older_release_or_none_offers_nothing() {
    for base in [releases("0.0.1"), "http://127.0.0.1:9".to_owned()] {
        let mut ui = Ui::headless();
        ui.updates = State::new(Some(base.clone()));
        let mut rt = window(ui);
        let started = std::time::Instant::now();
        // The check has answered once nothing is in flight.
        while rt.state.updates.answers.is_some() && started.elapsed().as_secs() < 5 {
            frames(&mut rt, 1);
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        frames(&mut rt, 2);
        assert!(
            rt.state.updates.answers.is_none(),
            "{base}: the check answered"
        );
        assert!(!shown(&rt, "update"), "{base}");
        assert!(
            !rt.state.editor.status.contains("update"),
            "{base}: no word"
        );
    }
}

#[test]
fn a_window_that_does_not_look_never_restarts() {
    let mut state = State::new(None);
    state.relaunch = Some("/Applications/Eddie.app".into());
    assert_eq!(state.take_relaunch(), None);
}

#[test]
fn a_finished_install_restarts_unless_the_project_needs_a_decision() {
    use super::{Answer, Phase, sync};
    use crate::dialogs::Discard;
    use std::sync::mpsc;

    for dirty in [false, true] {
        let mut ui = Ui::headless();
        let app = std::path::PathBuf::from("/Applications/Eddie.app");
        ui.updates = State::new(Some("http://127.0.0.1:9".into()));
        ui.updates.phase = Phase::Installing(eddie_core::update::Release {
            version: "99.0.0".into(),
            build: 1,
            commit: String::new(),
            notes: String::new(),
            macos_arm64: None,
        });
        if dirty {
            ui.editor
                .run_console("addTitle('Keep this edit', 0, 2)".into());
            ui.pending_discard = Some(Discard::New);
        }
        let (tx, rx) = mpsc::channel();
        ui.updates.answers = Some(rx);
        tx.send(Answer::Installed(Ok(app.clone()))).unwrap();
        sync(&mut ui, || {});
        if dirty {
            assert_eq!(
                ui.pending_discard,
                Some(Discard::New),
                "finish the existing dialog first"
            );
            ui.pending_discard = None;
            sync(&mut ui, || {});
            assert_eq!(ui.pending_discard, Some(Discard::Restart(app)));
            assert_eq!(ui.updates.take_relaunch(), None);
            ui.pending_discard = None; // Cancel
            sync(&mut ui, || {});
            assert_eq!(ui.pending_discard, None, "don't ask again after Cancel");
            assert_eq!(ui.updates.take_relaunch(), None);
            assert_eq!(ui.editor.timeline.clips.len(), 1);
        } else {
            assert_eq!(ui.updates.take_relaunch(), Some(app), "no second click");
        }
    }
}

#[test]
fn disconnected_install_recovers_and_open_dialogs_defer_restart() {
    use super::{Answer, Phase, sync};
    use std::sync::mpsc;

    let release = eddie_core::update::Release {
        version: "99.0.0".into(),
        build: 1,
        commit: String::new(),
        notes: "https://github.com/BurgessTG/eddie/releases".into(),
        macos_arm64: None,
    };

    // Disconnected channel must not wedge Phase::Installing forever.
    let mut ui = Ui::headless();
    ui.updates = State::new(Some("http://127.0.0.1:9".into()));
    ui.updates.checked = Some(Channel::Releases);
    ui.updates.next = Some(std::time::Instant::now() + std::time::Duration::from_secs(3600));
    ui.updates.phase = Phase::Installing(release.clone());
    ui.act(eddie_core::Action::Quit);
    assert!(
        ui.editor.status.contains("Wait for the update"),
        "do not close while update is installing: {}",
        ui.editor.status
    );
    let (tx, rx) = mpsc::channel::<Answer>();
    ui.updates.answers = Some(rx);
    drop(tx);
    sync(&mut ui, || {});
    assert_eq!(ui.updates.phase, Phase::Available(release.clone()));
    assert!(ui.updates.answers.is_none());

    // Open settings dialog defers automatic restart until closed.
    let app = std::path::PathBuf::from("/Applications/Eddie.app");
    ui.updates.phase = Phase::Installing(release);
    ui.show_settings = true;
    let (tx, rx) = mpsc::channel();
    ui.updates.answers = Some(rx);
    tx.send(Answer::Installed(Ok(app.clone()))).unwrap();
    sync(&mut ui, || {});
    assert_eq!(ui.updates.take_relaunch(), None, "settings still open");
    ui.show_settings = false;
    sync(&mut ui, || {});
    assert_eq!(ui.updates.take_relaunch(), Some(app));
}
