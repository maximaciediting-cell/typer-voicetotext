use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use std::sync::{Arc, Mutex};
use std::time::Instant;

pub struct AudioRecorder {
    samples: Arc<Mutex<Vec<f32>>>,
    stream: Option<cpal::Stream>,
    started_at: Option<Instant>,
}

impl AudioRecorder {
    pub fn new() -> Self {
        Self {
            samples: Arc::new(Mutex::new(Vec::new())),
            stream: None,
            started_at: None,
        }
    }

    pub fn start(&mut self) -> anyhow::Result<()> {
        let host = cpal::default_host();
        let device = host
            .default_input_device()
            .ok_or_else(|| anyhow::anyhow!("No microphone found"))?;

        // Request 16kHz mono — required by whisper
        let config = cpal::StreamConfig {
            channels: 1,
            sample_rate: cpal::SampleRate(16000),
            buffer_size: cpal::BufferSize::Default,
        };

        let samples = Arc::clone(&self.samples);
        samples.lock().unwrap().clear();

        let stream = device.build_input_stream(
            &config,
            move |data: &[f32], _: &cpal::InputCallbackInfo| {
                samples.lock().unwrap().extend_from_slice(data);
            },
            |err: cpal::StreamError| eprintln!("Audio stream error: {err}"),
            None,
        )?;
        stream.play()?;

        self.stream = Some(stream);
        self.started_at = Some(Instant::now());
        Ok(())
    }

    /// Returns (samples, duration_ms). Returns empty vec if nothing recorded.
    pub fn stop(&mut self) -> (Vec<f32>, u64) {
        self.stream.take(); // drops stream → stops recording
        let duration_ms = self
            .started_at
            .take()
            .map(|t| t.elapsed().as_millis() as u64)
            .unwrap_or(0);
        let samples = self.samples.lock().unwrap().clone();
        (samples, duration_ms)
    }

    pub fn is_recording(&self) -> bool {
        self.stream.is_some()
    }
}
