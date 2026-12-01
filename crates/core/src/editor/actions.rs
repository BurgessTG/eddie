//! High-level user actions dispatched from keys, menus, and toolbar buttons.

use openreel_engine::ClipKind;

use super::Editor;

/// Everything a key, menu item or toolbar button can ask for. The editor
/// performs the ones that need no window (`Editor::perform`); a front end
/// handles the rest (file dialogs, panels) itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Action {
    NewProject,
    Import,
    Export,
    OpenProject,
    SaveProject,
    SaveProjectAs,
    LocateMedia,
    Undo,
    Redo,
    ClearTimeline,
    SplitSelected,
    DeleteSelected,
    RippleDelete,
    Copy,
    Cut,
    Paste,
    Duplicate,
    FreezeFrame,
    Reverse,
    AddTitle,
    ZoomIn,
    ZoomOut,
    ZoomFit,
    GoStart,
    GoEnd,
    PlayPause,
    StepBack,
    StepForward,
    StepBackSecond,
    StepForwardSecond,
    PrevEdit,
    NextEdit,
    ToggleMagnet,
    Deselect,
    OpenSettings,
    ShowShortcuts,
    ShuttleReverse,
    ShuttleStop,
    ShuttleForward,
    RecordVoiceover,
    AddMarker,
    AddMarkerNewColor,
    NextMarker,
    PrevMarker,
    Quit,
}

impl Editor {
    /// Do what `action` asks when it needs no window. False leaves it to
    /// the front end: file dialogs, the unsaved-changes prompt and panels.
    pub fn perform(&mut self, action: Action) -> bool {
        match action {
            Action::Import
            | Action::Export
            | Action::NewProject
            | Action::OpenProject
            | Action::SaveProject
            | Action::SaveProjectAs
            | Action::LocateMedia
            | Action::OpenSettings
            | Action::ShowShortcuts
            | Action::Quit => return false,
            Action::Undo => {
                self.step_history(false);
            }
            Action::Redo => {
                self.step_history(true);
            }
            Action::ClearTimeline => {
                self.clear_timeline();
                self.status = "Timeline cleared. Media bin kept.".to_owned();
            }
            Action::SplitSelected => self.split_at_playhead(),
            Action::DeleteSelected => {
                if let Some(id) = self.selected.take() {
                    self.delete_clip(id);
                    self.status = "Clip deleted.".to_owned();
                }
            }
            Action::RippleDelete => self.ripple_delete_selected(),
            Action::Copy => self.copy_selected(),
            Action::Cut => self.cut_selected(),
            Action::Paste => self.paste(),
            Action::Duplicate => self.duplicate_selected(),
            Action::FreezeFrame => self.freeze_at_playhead(),
            Action::Reverse => self.reverse_selected(),
            Action::AddTitle => {
                let track =
                    self.timeline
                        .free_lane(ClipKind::Title, self.playhead, self.playhead + 4.0);
                let id = self.timeline.add_clip(
                    "New title",
                    ClipKind::Title,
                    track,
                    self.playhead,
                    4.0,
                    0.0,
                );
                self.selected = Some(id);
                self.status = "Title added.".to_owned();
            }
            Action::ZoomIn => self.viewport.zoom(1.5, self.playhead, self.timeline.end()),
            Action::ZoomOut => self
                .viewport
                .zoom(1.0 / 1.5, self.playhead, self.timeline.end()),
            Action::ZoomFit => self.viewport.zoom_to_fit(self.timeline.end()),
            Action::GoStart => self.seek_and_reveal(0.0),
            Action::GoEnd => self.seek_and_reveal(self.timeline.end()),
            // While a take counts down or records, Space and Esc stop it.
            Action::RecordVoiceover => self.toggle_voiceover(),
            Action::PlayPause | Action::Deselect if self.voiceover_busy() => self.stop_voiceover(),
            Action::PlayPause => {
                // Playback shows on Program, not behind the gallery.
                self.curator.open = false;
                // Space stops a shuttle rather than starting playback.
                let next = !self.playing && self.shuttle == 0.0;
                self.set_playing(next);
                if !next {
                    self.playhead = self.timeline.snap(self.playhead);
                }
            }
            Action::ShuttleReverse => self.shuttle(false),
            Action::ShuttleForward => self.shuttle(true),
            Action::ShuttleStop => {
                self.set_playing(false);
                self.playhead = self.timeline.snap(self.playhead);
                self.status = "Paused.".to_owned();
            }
            Action::StepBack => self.seek_and_reveal(self.playhead - 1.0 / self.timeline.fps),
            Action::StepForward => self.seek_and_reveal(self.playhead + 1.0 / self.timeline.fps),
            Action::StepBackSecond => self.seek_and_reveal(self.playhead - 1.0),
            Action::StepForwardSecond => self.seek_and_reveal(self.playhead + 1.0),
            Action::PrevEdit | Action::NextEdit => {
                if let Some(time) = self.edit_point(action == Action::NextEdit) {
                    self.seek_and_reveal(time);
                }
            }
            Action::ToggleMagnet => {
                self.viewport.magnet = !self.viewport.magnet;
                self.status = if self.viewport.magnet {
                    "Magnet on.".to_owned()
                } else {
                    "Magnet off.".to_owned()
                };
            }
            Action::AddMarker
            | Action::AddMarkerNewColor
            | Action::NextMarker
            | Action::PrevMarker => self.marker_action(action),
            Action::Deselect => self.selected = None,
        }
        true
    }
}
