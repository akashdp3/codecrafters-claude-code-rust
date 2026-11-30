use serde::Deserialize;
use serde_json::Value;

use super::Message;

#[derive(Debug, Deserialize)]
pub struct Choice {
    index: usize,
    pub message: Message,
    pub finish_reason: String,
}
