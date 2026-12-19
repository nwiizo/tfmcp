use clap::{CommandFactory, Parser, Subcommand, error::ErrorKind};
use tfmcp::TfMcp;
use tfmcp::mcp::server::{TfMcpServer, ToolFilter};
use tfmcp::mcp::transport::{HttpTransportConfig, TransportMode};
use tfmcp::shared::logging;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Parser)]
#[command(
    name = "tfmcp",
    about = "✨ A CLI tool to manage Terraform configurations and operate Terraform through the Model Context Protocol (MCP).",
    version = APP_VERSION,
    after_long_help = "Inspect a local project\n  tfmcp --dir ./infra analyze\n\nCheck a tool set offline, then start a session\n  tfmcp mcp --toolsets default --list-tools\n  tfmcp mcp --toolsets default",
    disable_version_flag(true)
)]
pub struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,

    #[arg(
        long,
        short = 'c',
        value_name = "PATH",
        help = "Path to the configuration file"
    )]
    pub config: Option<String>,

    #[arg(
        long,
        short = 'd',
        value_name = "PATH",
        help = "Terraform project directory"
    )]
    pub dir: Option<String>,

    #[arg(long, short = 'V', help = "Print version")]
    pub version: bool,
}

#[derive(Subcommand)]
enum Commands {
    #[command(name = "mcp", about = "Launch tfmcp as an MCP server")]
    Mcp {
        /// Tool categories to enable (comma-separated)
        #[arg(long, default_value = "all", value_delimiter = ',',
            value_parser = ["all", "default", "terraform", "registry", "registry-private", "analysis", "operations"])]
        toolsets: Vec<String>,
        /// Individual tools to enable (comma-separated, overrides --toolsets)
        #[arg(long, value_delimiter = ',')]
        tools: Option<Vec<String>>,
        /// Print the selected tool names and exit without starting the server
        #[arg(long)]
        list_tools: bool,
    },

    #[command(name = "analyze", about = "Analyze Terraform configurations")]
    Analyze,
}

#[tokio::main]
async fn main() {
    let cli = Cli::parse();

    if cli.version {
        println!("{APP_VERSION}");
        std::process::exit(0);
    }

    init_logging();
    match &cli.command {
        Some(cmd) => match cmd {
            Commands::Mcp {
                toolsets,
                tools,
                list_tools,
            } => {
                let tool_filter = ToolFilter::from_cli(toolsets, tools.as_deref());
                if *list_tools || tools.is_some() {
                    let names = TfMcpServer::selected_tool_names(&tool_filter);
                    if let Some(unknown) = tools.iter().flatten().find(|name| !names.contains(name))
                    {
                        Cli::command().error(
                            ErrorKind::InvalidValue,
                            format!("unknown tool {unknown:?}. Run 'tfmcp mcp --list-tools' for valid names."),
                        ).exit();
                    }
                    if *list_tools {
                        for name in names {
                            println!("{name}");
                        }
                        return;
                    }
                }
                logging::info("Starting tfmcp in MCP server mode");
                match init_tfmcp(&cli).await {
                    Ok(tfmcp) => {
                        let result = match TransportMode::from_env() {
                            Ok(TransportMode::Stdio) => {
                                TfMcpServer::serve_stdio(tfmcp, tool_filter).await
                            }
                            Ok(TransportMode::StreamableHttp) => {
                                match HttpTransportConfig::from_env() {
                                    Ok(config) => {
                                        TfMcpServer::serve_streamable_http(
                                            tfmcp,
                                            tool_filter,
                                            config,
                                        )
                                        .await
                                    }
                                    Err(err) => Err(err),
                                }
                            }
                            Err(err) => Err(err),
                        };

                        if let Err(err) = result {
                            logging::error(&format!("Error launching MCP server: {err:?}"));
                            std::process::exit(1);
                        }
                    }
                    Err(e) => {
                        logging::error(&format!("Failed to initialize tfmcp: {e}"));
                        std::process::exit(1);
                    }
                }
            }
            Commands::Analyze => {
                logging::info("Starting Terraform configuration analysis");
                match init_tfmcp(&cli).await {
                    Ok(mut tfmcp) => {
                        if let Err(err) = tfmcp.analyze_terraform().await {
                            logging::error(&format!("Error analyzing Terraform: {err:?}"));
                            std::process::exit(1);
                        }
                    }
                    Err(e) => {
                        logging::error(&format!("Failed to initialize tfmcp: {e}"));
                        std::process::exit(1);
                    }
                }
            }
        },
        None => {
            // Default behavior if no command is specified
            println!("No command specified. Use --help for usage information.");
        }
    };
}

async fn init_tfmcp(cli: &Cli) -> anyhow::Result<TfMcp> {
    let config_path = cli.config.clone();
    let dir_path = cli.dir.clone();

    logging::info(&format!(
        "Initializing tfmcp with config: {config_path:?}, dir: {dir_path:?}"
    ));
    TfMcp::new(config_path, dir_path)
}

fn init_logging() {
    let log_level = std::env::var("TFMCP_LOG_LEVEL")
        .unwrap_or_else(|_| "info".to_string())
        .to_lowercase();

    let filter = match log_level.as_str() {
        "trace" => "trace",
        "debug" => "debug",
        "info" => "info",
        "warn" | "warning" => "warn",
        "error" => "error",
        _ => "info",
    };

    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| format!("tfmcp={filter},reqwest=warn,hyper=warn").into()),
        )
        .with(
            tracing_subscriber::fmt::layer()
                .with_writer(std::io::stderr)
                .with_ansi(false),
        )
        .init();
}
