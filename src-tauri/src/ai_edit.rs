use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::time::Duration;

#[derive(Serialize)]
struct ChatRequest<'a> {
    model: &'a str,
    messages: Vec<Message<'a>>,
    temperature: f32,
}

#[derive(Serialize)]
struct Message<'a> {
    role: &'a str,
    content: String,
}

#[derive(Deserialize)]
struct ChatResponse {
    choices: Vec<Choice>,
}

#[derive(Deserialize)]
struct Choice {
    message: MessageContent,
}

#[derive(Deserialize)]
struct MessageContent {
    content: String,
}

pub async fn edit(raw_text: &str, api_key: &str) -> Result<String> {
    let content = format!(
        "Clean up this voice transcription. Remove filler words (um, uh, like, you know), \
         fix grammar, and add proper punctuation.\n\
         - If the content enumerates items, options, or things to do, format it as a bullet list \
           with each item on its own line starting with a dash (-).\n\
         - If the content describes sequential steps or a numbered sequence, use a numbered list \
           (1. 2. 3.).\n\
         - For regular prose, make it flow naturally as one or more clean sentences.\n\
         Keep the same meaning and tone. Return ONLY the cleaned text, nothing else.\n\n\
         Transcription: {raw_text}"
    );

    let resp = reqwest::Client::new()
        .post("https://api.groq.com/openai/v1/chat/completions")
        .bearer_auth(api_key)
        .json(&ChatRequest {
            model: "llama-3.1-8b-instant",
            messages: vec![Message { role: "user", content }],
            temperature: 0.1,
        })
        .send()
        .await?
        .json::<ChatResponse>()
        .await?;

    Ok(resp.choices.into_iter().next()
        .map(|c| c.message.content.trim().to_string())
        .unwrap_or_else(|| raw_text.to_string()))
}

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

pub async fn edit_ollama(raw_text: &str, model: &str) -> Result<String> {
    let prompt = format!(
        "You are a voice transcription formatter. Clean up this voice recording:\n\
         - Remove filler words (um, uh, like, you know, basically, actually)\n\
         - Fix grammar and add proper punctuation\n\
         - If the content is a list of items, format each item on its own line starting with a dash (-)\n\
         - If the content describes steps in sequence, use a numbered list (1. 2. 3.)\n\
         - For regular speech, output clean prose\n\
         Return ONLY the formatted result, nothing else.\n\n\
         Voice recording: {raw_text}"
    );

    let resp = reqwest::Client::new()
        .post("http://localhost:11434/api/generate")
        .timeout(Duration::from_secs(30))
        .json(&OllamaRequest { model, prompt, stream: false })
        .send()
        .await?
        .json::<OllamaResponse>()
        .await?;

    let result = resp.response.trim().to_string();
    if result.is_empty() {
        Ok(raw_text.to_string())
    } else {
        Ok(result)
    }
}
