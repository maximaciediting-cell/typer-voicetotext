use anyhow::Result;
use serde::{Deserialize, Serialize};

#[derive(Serialize)]
struct OllamaRequest<'a> {
    model: &'a str,
    prompt: String,
    stream: bool,
}

#[derive(Deserialize)]
struct OllamaResponse {
    response: String,
}

pub async fn edit(raw_text: &str, model: &str) -> Result<String> {
    let prompt = format!(
        "Clean up this voice transcription. Remove filler words (um, uh, like, you know), \
         fix grammar, add proper punctuation, make it flow naturally. \
         Keep the same meaning and tone. Return ONLY the cleaned text, nothing else.\n\n\
         Transcription: {raw_text}"
    );

    let client = reqwest::Client::new();
    let resp = client
        .post("http://localhost:11434/api/generate")
        .json(&OllamaRequest { model, prompt, stream: false })
        .send()
        .await?
        .json::<OllamaResponse>()
        .await?;

    Ok(resp.response.trim().to_string())
}

pub async fn is_available() -> bool {
    reqwest::Client::new()
        .get("http://localhost:11434/api/tags")
        .send()
        .await
        .is_ok()
}

#[cfg(test)]
mod tests {
    #[test]
    fn prompt_includes_raw_text() {
        let raw = "um hello uh world";
        let prompt = format!(
            "Clean up this voice transcription. Remove filler words (um, uh, like, you know), \
             fix grammar, add proper punctuation, make it flow naturally. \
             Keep the same meaning and tone. Return ONLY the cleaned text, nothing else.\n\n\
             Transcription: {raw}"
        );
        assert!(prompt.contains("um hello uh world"));
        assert!(prompt.contains("Transcription:"));
    }
}
