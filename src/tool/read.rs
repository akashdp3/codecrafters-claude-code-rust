use std::{fs, path::PathBuf};

use anyhow::Context;
use serde_json::{Value, json};

use super::Tool;

pub struct ReadTool;

impl Tool for ReadTool {
    fn name(&self) -> &str {
        "Read"
    }

    fn description(&self) -> &str {
        "Read and return the contents of a file"
    }

    fn parameters(&self) -> serde_json::Value {
        json!({
            "type": "object",
            "properties": {
                "file_path": {
                "type": "string",
                "description": "The path to the file to read"
                }
            },
            "required": ["file_path"]
        })
    }

    fn execute(&self, args: Value) -> anyhow::Result<()> {
        let file_path = args["file_path"]
            .as_str()
            .with_context(|| "File path does not exist for READ tool")?;

        let buf_path = PathBuf::from(file_path);
        let file_content = fs::read_to_string(buf_path)?;
        print!("{}", file_content);

        Ok(())
    }
}
