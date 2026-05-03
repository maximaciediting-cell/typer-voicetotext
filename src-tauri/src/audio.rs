use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use std::sync::{Arc, Mutex};
use std::time::Instant;

// ── Commands sent to the audio thread ────────────────────────────────────────

enum AudioCmd {
    Start { device_name: Option<String> },
    Stop  { reply: std::sync::mpsc::SyncSender<StopResult> },
}

struct StopResult {
    samples:     Vec<f32>,
    duration_ms: u64,
    sample_rate: u32,
    channels:    u16,
}

// ── Public handle (cheaply cloneable) ────────────────────────────────────────

#[derive(Clone)]
pub struct AudioRecorder {
    tx: Arc<std::sync::mpsc::SyncSender<AudioCmd>>,
}

impl AudioRecorder {
    pub fn new() -> Self {
        let (tx, rx) = std::sync::mpsc::sync_channel::<AudioCmd>(4);
        std::thread::Builder::new()
            .name("typr-audio".into())
            .spawn(move || audio_thread(rx))
            .expect("failed to spawn audio thread");
        Self { tx: Arc::new(tx) }
    }

    /// Tell the audio thread to start recording.
    pub fn start(&self, device_name: Option<&str>) -> anyhow::Result<()> {
        self.tx
            .send(AudioCmd::Start { device_name: device_name.map(str::to_owned) })
            .map_err(|e| anyhow::anyhow!("audio thread gone: {e}"))
    }

    /// Tell the audio thread to stop and block until it returns the samples.
    /// Call this from a `spawn_blocking` closure so you don't block the async runtime.
    pub fn stop_blocking(&self) -> (Vec<f32>, u64) {
        let (reply_tx, reply_rx) = std::sync::mpsc::sync_channel(1);
        if self.tx.send(AudioCmd::Stop { reply: reply_tx }).is_err() {
            return (vec![], 0);
        }
        match reply_rx.recv() {
            Ok(r) => {
                let mono      = to_mono(&r.samples, r.channels);
                let resampled = resample(&mono, r.sample_rate, 16000);
                (resampled, r.duration_ms)
            }
            Err(_) => (vec![], 0),
        }
    }
}

// ── Dedicated audio thread ────────────────────────────────────────────────────
// The cpal::Stream is created, used, and dropped entirely on this thread,
// satisfying macOS CoreAudio's same-thread constraint.

struct ActiveRecording {
    _stream:    cpal::Stream, // dropped here, on the audio thread
    samples:    Arc<Mutex<Vec<f32>>>,
    started_at: Instant,
    sample_rate: u32,
    channels:   u16,
}

fn audio_thread(rx: std::sync::mpsc::Receiver<AudioCmd>) {
    let mut active: Option<ActiveRecording> = None;

    for cmd in rx {
        match cmd {
            AudioCmd::Start { device_name } => {
                active.take(); // drop previous stream on this thread
                match start_recording(device_name.as_deref()) {
                    Ok(rec) => { active = Some(rec); }
                    Err(e)  => { eprintln!("[Typr] audio start error: {e}"); }
                }
            }

            AudioCmd::Stop { reply } => {
                let result = match active.take() {
                    Some(rec) => {
                        let duration_ms = rec.started_at.elapsed().as_millis() as u64;
                        let samples     = rec.samples.lock().unwrap().clone();
                        // rec._stream is dropped here — same thread that created it ✓
                        StopResult { samples, duration_ms, sample_rate: rec.sample_rate, channels: rec.channels }
                    }
                    None => StopResult { samples: vec![], duration_ms: 0, sample_rate: 16000, channels: 1 },
                };
                let _ = reply.send(result);
            }
        }
    }
}

fn start_recording(device_name: Option<&str>) -> anyhow::Result<ActiveRecording> {
    let host   = cpal::default_host();
    let device = if let Some(name) = device_name {
        let found = host
            .input_devices()
            .ok()
            .and_then(|mut devs| devs.find(|d| d.name().ok().as_deref() == Some(name)));
        found.unwrap_or_else(|| host.default_input_device().expect("no microphone"))
    } else {
        host.default_input_device()
            .ok_or_else(|| anyhow::anyhow!("No microphone found"))?
    };

    let default_config = device
        .default_input_config()
        .map_err(|e| anyhow::anyhow!("Failed to get input config: {e}"))?;

    let sample_rate = default_config.sample_rate().0;
    let channels    = default_config.channels();
    let config = cpal::StreamConfig {
        channels,
        sample_rate: cpal::SampleRate(sample_rate),
        buffer_size: cpal::BufferSize::Default,
    };

    let samples: Arc<Mutex<Vec<f32>>> = Arc::new(Mutex::new(Vec::new()));
    let samples_cb = Arc::clone(&samples);

    let stream = device.build_input_stream(
        &config,
        move |data: &[f32], _: &cpal::InputCallbackInfo| {
            samples_cb.lock().unwrap().extend_from_slice(data);
        },
        |err| eprintln!("[Typr] audio stream error: {err}"),
        None,
    )?;
    stream.play()?;

    Ok(ActiveRecording {
        _stream: stream,
        samples,
        started_at: Instant::now(),
        sample_rate,
        channels,
    })
}

// ── DSP helpers ───────────────────────────────────────────────────────────────

fn to_mono(samples: &[f32], channels: u16) -> Vec<f32> {
    if channels <= 1 { return samples.to_vec(); }
    samples
        .chunks(channels as usize)
        .map(|frame| frame.iter().sum::<f32>() / frame.len() as f32)
        .collect()
}

fn resample(samples: &[f32], from_rate: u32, to_rate: u32) -> Vec<f32> {
    if from_rate == to_rate { return samples.to_vec(); }
    let ratio      = from_rate as f64 / to_rate as f64;
    let output_len = (samples.len() as f64 / ratio) as usize;
    let mut output = Vec::with_capacity(output_len);
    for i in 0..output_len {
        let src = i as f64 * ratio;
        let idx = src as usize;
        let frac = src - idx as f64;
        let s = if idx + 1 < samples.len() {
            samples[idx] as f64 * (1.0 - frac) + samples[idx + 1] as f64 * frac
        } else {
            samples[idx.min(samples.len() - 1)] as f64
        };
        output.push(s as f32);
    }
    output
}
