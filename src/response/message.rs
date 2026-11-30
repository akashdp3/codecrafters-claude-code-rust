use serde::Deserialize;
use serde_json::Value;

#[derive(Debug, Clone, Deserialize)]
pub struct Message {
    role: String,
    pub content: Option<String>,
    pub tool_calls: Option<Vec<Value>>,
}
