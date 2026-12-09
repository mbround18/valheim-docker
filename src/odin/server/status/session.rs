//! Crossplay readiness marker (#1571).
//!
//! A crossplay server reaches players through PlayFab: it never binds its game port and
//! never answers A2S, so nothing on the network says when it is ready. The one signal is
//! the log line `Session "<name>" registered with join code <code>`. Odin's log watcher
//! records it here and Huginn, a separate process, reads it back.

use crate::utils::common_paths::log_directory;
use log::warn;
use std::fs;
use std::io::ErrorKind;
use std::path::PathBuf;

fn marker_path() -> PathBuf {
  PathBuf::from(log_directory()).join("session_ready")
}

pub fn mark_session_ready() {
  let path = marker_path();
  if let Err(e) = fs::write(&path, "") {
    warn!("Failed to write session marker {}: {e}", path.display());
  }
}

/// Called on shutdown and on every launch, so a marker left behind by a crash never
/// vouches for the next run.
pub fn clear_session_ready() {
  let path = marker_path();
  match fs::remove_file(&path) {
    Ok(()) => {}
    Err(e) if e.kind() == ErrorKind::NotFound => {}
    Err(e) => warn!("Failed to remove session marker {}: {e}", path.display()),
  }
}

pub fn session_ready() -> bool {
  marker_path().exists()
}

#[cfg(test)]
mod tests {
  use super::*;
  use crate::constants::GAME_LOCATION;
  use serial_test::serial;
  use tempfile::TempDir;

  #[test]
  #[serial]
  fn the_marker_round_trips() {
    let tmp = TempDir::new().unwrap();
    fs::create_dir_all(tmp.path().join("logs")).unwrap();
    std::env::set_var(GAME_LOCATION, tmp.path());

    assert!(!session_ready());
    mark_session_ready();
    assert!(session_ready());
    clear_session_ready();
    assert!(!session_ready());
    clear_session_ready();

    std::env::remove_var(GAME_LOCATION);
  }
}
