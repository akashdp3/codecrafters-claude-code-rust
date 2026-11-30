mod choice;
mod message;

use anyhow::Context;
use serde::Deserialize;

pub use choice::{Choice, FinishReason};
pub use message::Message;
use serde_json::Value;

use crate::tool::{ReadTool, Tool};

#[derive(Debug, Deserialize)]
pub struct Response {
    id: String,
    object: String,
    created: usize,
    model: String,
    pub choices: Vec<Choice>,
}

impl Response {
    pub fn handle(&self) -> anyhow::Result<()> {
        for choice in self.choices.clone() {
            match choice.finish_reason {
                FinishReason::ToolCalls => {
                    let tool_calls = choice
                        .message
                        .tool_calls
                        .context("tool_calls is empty with finish_reason 'tool_calls'")?;

                    for tool_call in tool_calls {
                        let tool_name = tool_call["function"]["name"]
                            .as_str()
                            .with_context(|| "Invalid tool name")?;
                        let args = tool_call["function"]["arguments"]
                            .as_str()
                            .with_context(|| "Invalid Arguments")?;
                        let args = serde_json::from_str::<Value>(args)?;

                        match tool_name {
                            "Read" => {
                                ReadTool.execute(args)?;
                            }
                            _ => anyhow::bail!("Unsupported tool encountered"),
                        };
                    }
                }
                FinishReason::Stop => {
                    let message = choice
                        .message
                        .content
                        .context("Failed to get message content on STOP finish_reason")?;
                    println!("{}", message);
                }
            }
        }

        Ok(())
    }
}
