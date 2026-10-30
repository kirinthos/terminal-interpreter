use anyhow::Result;
use clap::Parser;

use interpreter::cli::Cli;
use interpreter::config::{self, Config};
use interpreter::{feedback, init_tui, install, llm_client, model_list, shell};

fn resolve_config_path(cli: &Cli) -> Result<std::path::PathBuf> {
    cli.config
        .clone()
        .or_else(config::default_config_path)
        .ok_or_else(|| anyhow::anyhow!("could not determine a config path; pass --config"))
}

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("warn")),
        )
        .with_writer(std::io::stderr)
        .init();

    let cli = Cli::parse();

    if cli.feedback {
        let input = cli
            .feedback_input
            .ok_or_else(|| anyhow::anyhow!("--feedback requires --feedback-input"))?;
        let failed_output = cli
            .failed_output
            .ok_or_else(|| anyhow::anyhow!("--feedback requires --failed-output"))?;
        return feedback::run(input, failed_output);
    }

    let config = Config::load(cli.config.as_deref())?.with_overrides(&cli);

    if cli.model_list {
        return model_list::run();
    }

    if cli.install {
        return install::run(resolve_config_path(&cli)?, config);
    }

    if cli.init {
        return init_tui::run(resolve_config_path(&cli)?, config);
    }

    let shell_ctx = shell::ShellContext::detect()?;
    let command = llm_client::generate_command(&config, &shell_ctx, &cli.input()).await?;

    #[allow(clippy::print_stdout)]
    {
        println!("{command}");
    }
    Ok(())
}
