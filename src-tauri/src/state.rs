use crate::{audio::AudioRecorder, db, settings::Settings};
use rusqlite::Connection;
use std::sync::Mutex;
use std::time::Instant;

pub struct AppState {
    pub recorder:           Mutex<AudioRecorder>,
    pub settings:           Mutex<Settings>,
    pub focused_app:        Mutex<Option<String>>,
    pub db:                 Mutex<Connection>,
    pub groq_key:           Mutex<Option<String>>,
    pub toggle_recording:   Mutex<bool>,
    pub hold_recording:     Mutex<bool>,
    pub last_hotkey_press:  Mutex<Option<Instant>>,
}

// cpal::Stream is not Send/Sync but it is guarded by a Mutex and only
// accessed from one thread at a time, so this is safe.
unsafe impl Send for AppState {}
unsafe impl Sync for AppState {}

impl AppState {
    pub fn new() -> anyhow::Result<Self> {
        let db_path = crate::settings::data_dir().join("typr.db");
        let conn = db::open(&db_path)?;
        Ok(Self {
            recorder:          Mutex::new(AudioRecorder::new()),
            settings:          Mutex::new(Settings::default()),
            focused_app:       Mutex::new(None),
            db:                Mutex::new(conn),
            groq_key:          Mutex::new(None),
            toggle_recording:  Mutex::new(false),
            hold_recording:    Mutex::new(false),
            last_hotkey_press: Mutex::new(None),
        })
    }
}
