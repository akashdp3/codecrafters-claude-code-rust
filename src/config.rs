use std::{env, process};

const DEFAULT_BASE_URL: &str = "https://openrouter.ai/api/v1";
const DEFAULT_MODEL: &str = "anthropic/claude-haiku-4.5";

#[derive(Debug)]
enum Provider {
    OpenAI,
}

#[derive(Debug)]
pub(crate) struct Config {
    pub(crate) base_url: String,
    pub(crate) api_key: String,
    pub(crate) model: String,
    pub(crate) provider: Provider,
}

fn default_base_url() -> String {
    std::env::var("OPENROUTER_BASE_URL").unwrap_or_else(|_| DEFAULT_BASE_URL.to_string())
}

fn default_api_url() -> String {
    env::var("OPENROUTER_API_KEY").unwrap_or_else(|_| {
        eprintln!("OPENROUTER_API_KEY is not set");
        process::exit(1);
    })
}

fn deafult_model() -> String {
    env::var("LOCAL_MODEL").unwrap_or(DEFAULT_MODEL.to_string())
}

impl Default for Config {
    fn default() -> Self {
        Self {
            base_url: default_base_url(),
            api_key: default_api_url(),
            model: deafult_model(),
            provider: Provider::OpenAI,
        }
    }
}

impl Config {
    pub(crate) fn new() -> Self {
        Self::default()
    }
}
