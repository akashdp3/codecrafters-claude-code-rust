mod config;
mod request;
mod response;
mod tool;

use std::{fs, path::PathBuf};

use async_openai::{Client, config::OpenAIConfig};
use clap::Parser;
use serde_json::Value;

use config::Config;
use request::Request;
use response::Response;
use tool::{ReadTool, Tool};

#[derive(Parser)]
#[command(author, version, about)]
struct Args {
    #[arg(short = 'p', long)]
    prompt: String,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();
    let args = Args::parse();

    let config = Config::new();

    let model_config = OpenAIConfig::new()
        .with_api_base(config.base_url)
        .with_api_key(config.api_key);

    let client = Client::with_config(model_config);
    let tools: Vec<Box<dyn Tool>> = vec![Box::new(ReadTool)];

    let request = Request::new(config.model)
        .with_tools(tools.iter().map(|t| t.defination()).collect())
        .with_user_message(args.prompt);
    let response: Response = client.chat().create_byot(request).await?;

    // You can use print statements as follows for debugging, they'll be visible when running tests.
    eprintln!("Logs from your program will appear here!");

    if let Some(choice) = response.choices.first() {
        if let Some(tool_calls) = &choice.message.tool_calls {
            for tool_call in tool_calls {
                // `arguments` is a JSON-encoded string, not an object.
                if tool_call["function"]["name"] == "Read"
                    && let Some(raw_args) = tool_call["function"]["arguments"].as_str()
                    && let Ok(args) = serde_json::from_str::<Value>(raw_args)
                    && let Some(path) = args["file_path"].as_str()
                {
                    let file_path = PathBuf::from(path);
                    eprintln!("file_path: {:?}", file_path);

                    let file_content = fs::read_to_string(file_path)?;
                    print!("{}", file_content);
                }
            }
        } else if let Some(content) = &choice.message.content {
            println!("{}", content);
        }
    }

    Ok(())
}
