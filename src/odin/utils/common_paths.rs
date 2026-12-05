use crate::constants::{GAME_LOCATION, MODS_LOCATION, SAVE_LOCATION};
use crate::utils::get_working_dir;
use std::env;

pub fn game_directory() -> String {
  env::var(GAME_LOCATION).unwrap_or_else(|_| get_working_dir())
}

pub fn log_directory() -> String {
  format!("{}/logs", game_directory())
}

pub fn bepinex_directory() -> String {
  format!("{}/BepInEx", game_directory())
}

pub fn bepinex_plugin_directory() -> String {
  format!("{}/plugins", bepinex_directory())
}

pub fn bepinex_config_directory() -> String {
  format!("{}/config", bepinex_directory())
}

pub fn mods_directory() -> String {
  env::var(MODS_LOCATION).unwrap_or_else(|_| format!("{}/mods", get_working_dir()))
}

pub fn mods_staging_directory() -> String {
  format!("{}/.staging/mods", game_directory())
}

pub fn saves_directory() -> String {
  env::var(SAVE_LOCATION).unwrap_or_else(|_| match env::var("HOME") {
    Ok(dir) => format!("{dir}/.config/unity3d/IronGate/Valheim"),
    Err(_) => format!("{}/backups", get_working_dir()),
  })
}

/// The image's steam home. The entrypoint pins `HOME` to it, whatever uid:gid the container
/// runs as, so these paths are fixed rather than read from the environment.
pub const STEAM_HOME: &str = "/home/steam";

/// Where SteamCMD and the Steam client keep their state. Every runtime uid needs to write
/// all of them that exist (see docs/tutorials/rootless_design.md).
pub fn steam_client_directories() -> [String; 4] {
  [
    format!("{STEAM_HOME}/Steam"),
    format!("{STEAM_HOME}/.steam"),
    format!("{STEAM_HOME}/.local/share/Steam"),
    format!("{STEAM_HOME}/steamcmd"),
  ]
}

pub fn steam_appcache_directory() -> String {
  format!("{STEAM_HOME}/Steam/appcache")
}

pub fn steamcmd_script() -> String {
  format!("{STEAM_HOME}/steamcmd/steamcmd.sh")
}

/// Read-only copy of the Steam state that each container seeds into its home.
pub fn steam_template_directory() -> String {
  format!("{STEAM_HOME}/.steam-template")
}

pub fn backups_directory() -> String {
  format!("{STEAM_HOME}/backups")
}

pub fn staging_directory() -> String {
  format!("{STEAM_HOME}/.staging")
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn steam_paths_live_under_the_steam_home() {
    for dir in steam_client_directories() {
      assert!(dir.starts_with("/home/steam/"), "{dir}");
    }
    assert_eq!(steamcmd_script(), "/home/steam/steamcmd/steamcmd.sh");
    assert_eq!(steam_appcache_directory(), "/home/steam/Steam/appcache");
    assert_eq!(steam_template_directory(), "/home/steam/.steam-template");
    assert_eq!(backups_directory(), "/home/steam/backups");
    assert_eq!(staging_directory(), "/home/steam/.staging");
  }
}
