mod message;

use serde::Serialize;

use crate::tool::ToolDefination;
use message::Message;

#[derive(Debug, Serialize)]
pub struct Request {
    messages: Vec<Message>,
    model: String,
    tools: Vec<ToolDefination>,
}

impl Request {
    pub fn new(model: String) -> Self {
        Self {
            messages: Vec::new(),
            model,
            tools: Vec::new(),
        }
    }

    pub fn with_user_message(mut self, content: String) -> Self {
        self.messages.push(Message::user(content));

        self
    }

    pub fn _with_system_message(mut self, content: String) -> Self {
        self.messages.push(Message::system(content));

        self
    }

    pub fn with_tools(mut self, tools: Vec<ToolDefination>) -> Self {
        self.tools = tools;

        self
    }
}
