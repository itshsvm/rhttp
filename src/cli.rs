use clap::{Args, Parser, Subcommand, ValueEnum};
use std::path::PathBuf;

#[derive(Debug, Parser)]
#[command(
    name = "rhttp",
    version,
    about = "HTTP client, API test runner and reporting toolkit"
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    /// Send one HTTP request
    Request(RequestArgs),
    /// Execute a TOML request collection
    Run {
        file: PathBuf,
        #[arg(long)]
        profile: Option<String>,
    },
    /// Import or export a Postman collection
    Postman {
        #[command(subcommand)]
        action: PostmanCommand,
    },
    /// Display recent request history
    History {
        #[arg(long, default_value_t = 20)]
        limit: usize,
    },
    /// Compare two JSON response snapshots
    Compare { left: PathBuf, right: PathBuf },
    /// Generate shell completion script
    Completion {
        #[arg(value_enum)]
        shell: Shell,
    },
    /// Display a configuration profile
    Profile { name: String },
}

#[derive(Debug, Args)]
pub struct RequestArgs {
    #[arg(value_enum)]
    pub method: HttpMethod,
    pub url: String,
    #[arg(short = 'H', long = "header")]
    pub headers: Vec<String>,
    #[arg(short = 'q', long = "query")]
    pub query: Vec<String>,
    #[arg(long, conflicts_with_all = ["json_file", "body_file"])]
    pub json: Option<String>,
    #[arg(long, conflicts_with = "body_file")]
    pub json_file: Option<PathBuf>,
    #[arg(long)]
    pub body_file: Option<PathBuf>,
    #[arg(long, env = "RHTTP_BEARER_TOKEN")]
    pub bearer: Option<String>,
    #[arg(long)]
    pub basic_username: Option<String>,
    #[arg(long, env = "RHTTP_BASIC_PASSWORD")]
    pub basic_password: Option<String>,
    #[arg(long, default_value_t = 30)]
    pub timeout: u64,
    #[arg(long, default_value_t = 10)]
    pub max_redirects: usize,
    #[arg(long)]
    pub insecure: bool,
    #[arg(long)]
    pub fail_on_http_error: bool,
    #[arg(long, default_value = "reports")]
    pub report_dir: PathBuf,
    #[arg(long)]
    pub no_report: bool,
    #[arg(long)]
    pub profile: Option<String>,
    #[arg(long)]
    pub compare_with: Option<PathBuf>,
}

#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum HttpMethod {
    Get,
    Post,
    Put,
    Patch,
    Delete,
    Head,
    Options,
}

impl From<HttpMethod> for reqwest::Method {
    fn from(value: HttpMethod) -> Self {
        match value {
            HttpMethod::Get => Self::GET,
            HttpMethod::Post => Self::POST,
            HttpMethod::Put => Self::PUT,
            HttpMethod::Patch => Self::PATCH,
            HttpMethod::Delete => Self::DELETE,
            HttpMethod::Head => Self::HEAD,
            HttpMethod::Options => Self::OPTIONS,
        }
    }
}

#[derive(Debug, Subcommand)]
pub enum PostmanCommand {
    Import { input: PathBuf, output: PathBuf },
    Export { input: PathBuf, output: PathBuf },
}

#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum Shell {
    Bash,
    Zsh,
    Fish,
    Powershell,
    Elvish,
}

pub fn print_completion(shell: Shell) {
    use clap::CommandFactory;
    let mut command = Cli::command();
    let shell = match shell {
        Shell::Bash => clap_complete::Shell::Bash,
        Shell::Zsh => clap_complete::Shell::Zsh,
        Shell::Fish => clap_complete::Shell::Fish,
        Shell::Powershell => clap_complete::Shell::PowerShell,
        Shell::Elvish => clap_complete::Shell::Elvish,
    };
    clap_complete::generate(shell, &mut command, "rhttp", &mut std::io::stdout());
}
