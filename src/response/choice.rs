use serde::Deserialize;

use super::Message;

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all(deserialize = "snake_case"))]
pub enum FinishReason {
    ToolCalls,
    Stop,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Choice {
    pub message: Message,
    pub finish_reason: FinishReason,
}
