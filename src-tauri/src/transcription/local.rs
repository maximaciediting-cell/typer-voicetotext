use anyhow::Result;
use whisper_rs::{FullParams, SamplingStrategy, WhisperContext, WhisperContextParameters};

pub struct LocalTranscriber {
    model_path: String,
}

impl LocalTranscriber {
    pub fn new(model_path: String) -> Self {
        Self { model_path }
    }

    pub fn transcribe(&self, samples: &[f32]) -> Result<String> {
        let ctx = WhisperContext::new_with_params(
            &self.model_path,
            WhisperContextParameters::default(),
        )?;
        let mut state = ctx.create_state()?;

        let mut params = FullParams::new(SamplingStrategy::Greedy { best_of: 1 });
        params.set_language(Some("auto"));
        params.set_print_special(false);
        params.set_print_progress(false);
        params.set_print_realtime(false);
        params.set_print_timestamps(false);

        state.full(params, samples)?;

        let mut text = String::new();
        let n = state.full_n_segments()?;
        for i in 0..n {
            text.push_str(state.full_get_segment_text(i)?.trim());
            if i < n - 1 { text.push(' '); }
        }

        Ok(text.trim().to_string())
    }
}
