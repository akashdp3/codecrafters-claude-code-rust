mod config;
mod request;
mod response;
mod tool;

use async_openai::{Client, config::OpenAIConfig};
use clap::Parser;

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
async fn main() -> anyhow::Result<()> {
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
    response.handle()?;

    Ok(())
}
