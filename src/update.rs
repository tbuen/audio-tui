use backend::AudioState;

use crate::model::{Model, Pane};

pub enum Message {
    ConnectionState(bool),
    FileSyncStarted,
    FileSyncCompleted,
    FileSyncAborted,
    TagSyncStarted,
    TagSyncCompleted,
    TagSyncAborted,
    TagSyncStep(usize, usize),
    PlayFile,
    PlayTag,
    Stop,
    Pause,
    VolumeUp,
    VolumeDown,
    VolumeSet,
    Volume(i32),
    AudioState(AudioState),
    ShowFilesPane,
    ShowTagsPane,
    SyncFiles,
    SyncTags,
    FileNext,
    FilePrev,
    FileEnter,
    FileLeave,
    TagNext,
    TagPrev,
    TagEnter,
    TagLeave,
    Error(String),
    Quit,
    Resize,
    Tick,
}

pub fn update(model: &mut Model, msg: Message) {
    match msg {
        Message::ConnectionState(value) => model.set_connected(value),
        Message::FileSyncStarted => model.set_throbbing(true),
        Message::FileSyncCompleted => {
            model.set_throbbing(false);
            model.fileview_refresh(None);
        }
        Message::FileSyncAborted => model.set_throbbing(false),
        Message::TagSyncStarted => model.set_gauge(Some(0)),
        Message::TagSyncCompleted => {
            model.set_gauge(None);
            model.tagview_refresh(None);
        }
        Message::TagSyncAborted => model.set_gauge(None),
        #[allow(clippy::cast_possible_truncation)]
        Message::TagSyncStep(n, t) => model.set_gauge(Some((n * 100 / t) as u16)),
        Message::PlayFile => model.play_file(),
        Message::PlayTag => model.play_tag(),
        Message::Stop => model.stop(),
        Message::Pause => model.pause(),
        Message::VolumeUp => model.volume_up(),
        Message::VolumeDown => model.volume_down(),
        Message::VolumeSet => model.volume_set_read_write(),
        Message::Volume(v) => model.set_volume(v),
        Message::AudioState(a) => model.set_audio_state(a),
        Message::ShowFilesPane => model.set_active_pane(Pane::Files),
        Message::ShowTagsPane => model.set_active_pane(Pane::Tags),
        Message::SyncFiles => model.sync_files(),
        Message::SyncTags => model.sync_tags(),
        Message::FileNext => model.fileview().select_next(),
        Message::FilePrev => model.fileview().select_prev(),
        Message::FileEnter => model.fileview_enter(),
        Message::FileLeave => model.fileview_leave(),
        Message::TagNext => model.tagview().select_next(),
        Message::TagPrev => model.tagview().select_prev(),
        Message::TagEnter => model.tagview_enter(),
        Message::TagLeave => model.tagview_leave(),
        Message::Error(s) => model.set_toast(s),
        Message::Quit => model.set_exit(),
        Message::Resize => {}
        Message::Tick => model.tick(),
    }
}
