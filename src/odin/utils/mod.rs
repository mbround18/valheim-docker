pub mod common_paths;
pub mod download_config;
pub mod environment;
pub mod fetch_public_ip_address;
pub mod fs;
pub mod http_pool;
pub mod parse_truthy;
pub mod rootless;
pub mod scheduler_state;
pub mod steamcmd_args;

pub use fetch_public_ip_address::fetch_public_address;

pub mod is_valid_url;
pub mod mod_repository;
pub mod normalize_paths;
pub mod parse_mod_string;
pub mod thunderstore_auth;
pub(crate) mod thunderstore_http;

pub use download_config::{
  concurrent_downloads_enabled, download_stagger, max_concurrent_downloads,
};
pub use http_pool::{send_with_backoff, HttpPool};
pub use is_valid_url::is_valid_url;
pub use mod_repository::{split_repository_prefix, ModRepository};
pub use parse_mod_string::parse_mod_string;
pub use thunderstore_auth::{is_thunderstore_host, thunderstore_base_url, with_thunderstore_auth};

use log::debug;
use std::env;
use std::path::Path;

use crate::constants;
use crate::files::config::{config_file, read_config};
use crate::files::FileManager;
use reqwest::Url;

pub fn get_working_dir() -> String {
  environment::fetch_var(
    constants::ODIN_WORKING_DIR,
    env::current_dir().unwrap().to_str().unwrap(),
  )
}

pub fn get_server_name() -> String {
  // Some contexts currently don't get passed in $NAME so fall back to reading from the config
  // if it's missing or invalid UTF-8
  match env::var("NAME") {
    Ok(name) if !name.is_empty() => name,
    _ => {
      let config_file = config_file();
      debug!(
        "Empty or missing $NAME. Falling back to reading from {}",
        config_file.path()
      );
      let config = read_config(config_file);
      config.name
    }
  }
}

pub fn path_exists(path: &str) -> bool {
  let state = Path::new(path).exists();
  debug!(
    "Path {} {}",
    path,
    if state { "exists" } else { "does not exist" }
  );
  state
}

pub fn parse_file_name(url: &Url, default: &str) -> String {
  String::from(
    url
      .path_segments()
      .and_then(|mut segments| segments.next_back())
      .filter(|&name| !name.is_empty())
      .unwrap_or(default),
  )
}

pub fn get_md5_hash(context: &str) -> String {
  format!("{:x}", md5::compute(context.as_bytes()))
}

pub fn url_parse_file_type(url: &str) -> String {
  url.split('.').next_back().unwrap().to_string()
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn hash_str() {
    assert_eq!(
      get_md5_hash("abcdefghijklmnopqrstuvwxyz"),
      "c3fcd3d76192e4007dfb496cca67e13b"
    );
  }
}
