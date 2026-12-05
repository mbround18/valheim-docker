use clap::Parser;
use dotenvy::dotenv;

use crate::cli::{Cli, Commands, LevelArg};
use commands::configure::Configuration;

use crate::commands::configure::Modifiers;
use crate::executable::handle_exit_status;
use crate::messages::about;

mod cli;
pub mod commands;
mod constants;
mod errors;
mod executable;
mod files;
pub mod log_filters;
mod messages;
mod mods;
mod notifications;
pub mod server;
mod steamcmd;
pub mod traits;
pub mod utils;

use shared::init_logging_and_tracing;

#[tokio::main]
async fn main() {
  dotenv().ok();
  let cli = initialize_cli();
  // initialize_logger(&cli);

  init_logging_and_tracing().expect("Failed to initialize logging and tracing");

  handle_commands(cli).await;
}

fn initialize_cli() -> Cli {
  Cli::parse()
}

fn normalize_optional_arg(value: Option<String>) -> Option<String> {
  value.and_then(|v| {
    let trimmed = v.trim();
    if trimmed.is_empty() {
      None
    } else {
      Some(trimmed.to_string())
    }
  })
}

fn parse_modifiers(value: Option<String>) -> Option<Vec<Modifiers>> {
  let mut parsed = Vec::new();

  if let Some(raw) = value {
    for modifier in raw.split(',').map(str::trim).filter(|m| !m.is_empty()) {
      match modifier.split_once('=') {
        Some((name, val)) if !name.trim().is_empty() && !val.trim().is_empty() => {
          parsed.push(Modifiers::from(format!("{}={}", name.trim(), val.trim())));
        }
        _ => {
          log::warn!("Ignoring invalid modifier entry '{modifier}'; expected non-empty key=value")
        }
      }
    }
  }

  if parsed.is_empty() {
    None
  } else {
    Some(parsed)
  }
}

async fn handle_commands(cli: Cli) {
  match cli.commands {
    Commands::Log { message, level } => match level {
      // Print directly to avoid re-entry into the tracing/log bridge which can duplicate output.
      LevelArg::Error => eprintln!("{message}"),
      LevelArg::Warn => println!("WARN odin: {message}"),
      LevelArg::Info => println!("INFO odin: {message}"),
      LevelArg::Debug => println!("DEBUG odin: {message}"),
      LevelArg::Trace => println!("TRACE odin: {message}"),
    },
    Commands::RootlessEnv => {
      use crate::utils::rootless;
      // Only `export` lines may reach stdout: the entrypoint evaluates it.
      let (uid, gid) = match rootless::runtime_ids() {
        Ok(ids) => ids,
        Err(e) => {
          eprintln!("rootless-env: cannot read the runtime uid:gid: {e}");
          return;
        }
      };
      let env = rootless::prepare(
        &rootless::RootlessPaths::default(),
        uid,
        gid,
        &std::env::var("LD_PRELOAD").unwrap_or_default(),
      );
      for warning in &env.warnings {
        eprintln!("WARN odin: {warning}");
      }
      print!("{}", rootless::export_lines(&env.exports));
    }
    Commands::Configure {
      name,
      public,
      password,
      server_executable,
      world,
      port,
      modifiers,
      preset,
      set_key,
      save_interval,
    } => Configuration::new(
      name,
      server_executable,
      port,
      world,
      password,
      public.eq("1"),
      normalize_optional_arg(preset),
      parse_modifiers(modifiers),
      normalize_optional_arg(set_key),
      save_interval,
    )
    .invoke()
    .await
    .expect("Failed to configure server"),
    Commands::Install => handle_exit_status(
      commands::install::invoke(constants::GAME_ID),
      "Successfully installed Valheim!".to_string(),
    ),
    Commands::Start => commands::start::invoke(cli.dry_run),
    Commands::Stop => commands::stop::invoke(cli.dry_run),
    Commands::Backup {
      input_directory,
      output_file,
    } => commands::backup::invoke(input_directory, output_file),
    Commands::Update { check, force } => commands::update::invoke(cli.dry_run, check, force),
    Commands::Jobs { once } => commands::jobs::invoke(once),
    Commands::Notify {
      title,
      message,
      webhook_url,
    } => commands::notify::invoke(title, message, webhook_url),
    Commands::ModInstall { from_var, url } => commands::install_mod::invoke(url, from_var).await,
    Commands::Status {
      json,
      local,
      address,
    } => commands::status::invoke(json, local, address),
    Commands::About => about(env!("GIT_HASH")),
    Commands::Logs { lines, watch } => commands::logs::invoke(lines, watch).await,
  }
}

#[cfg(test)]
mod tests {
  // use super::*;

  use clap::CommandFactory;

  use crate::cli::Cli;

  #[test]
  fn asserts() {
    Cli::command().debug_assert();
  }
}
