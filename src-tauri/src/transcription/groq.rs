use anyhow::Result;
use reqwest::multipart;
use serde::Deserialize;

#[derive(Deserialize)]
struct GroqResponse {
    text: String,
}

pub struct GroqTranscriber {
    api_key: String,
}

impl GroqTranscriber {
    pub fn new(api_key: String) -> Self {
        Self { api_key }
    }

    pub async fn transcribe(&self, samples: &[f32]) -> Result<String> {
        let wav_bytes = super::samples_to_wav(samples)?;

        let part = multipart::Part::bytes(wav_bytes)
            .file_name("audio.wav")
            .mime_str("audio/wav")?;

        let form = multipart::Form::new()
            .part("file", part)
            .text("model", "whisper-large-v3")
            .text("response_format", "json");

        let client = reqwest::Client::new();
        let response = client
            .post("https://api.groq.com/openai/v1/audio/transcriptions")
            .header("Authorization", format!("Bearer {}", self.api_key))
            .multipart(form)
            .send()
            .await?
            .error_for_status()?
            .json::<GroqResponse>()
            .await?;

        Ok(response.text.trim().to_string())
    }
}
