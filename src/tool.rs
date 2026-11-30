mod read;

pub use read::ReadTool;
use serde::Serialize;
use serde_json::Value;

#[derive(Debug, Serialize)]
pub struct ToolDefination {
    #[serde(rename = "type")]
    kind: String,
    function: ToolFunction,
}

#[derive(Debug, Serialize)]
pub struct ToolFunction {
    name: String,
    description: String,
    parameters: Value,
}

pub trait Tool {
    fn name(&self) -> &str;

    fn description(&self) -> &str;

    fn parameters(&self) -> serde_json::Value;

    fn defination(&self) -> ToolDefination {
        ToolDefination {
            kind: "function".into(),
            function: ToolFunction {
                name: self.name().into(),
                description: self.description().into(),
                parameters: self.parameters(),
            },
        }
    }

    fn execute(&self, args: Value) -> anyhow::Result<()>;
}
