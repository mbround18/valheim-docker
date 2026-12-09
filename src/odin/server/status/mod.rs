mod bepinex_info;
mod jobs_info;
mod knock;
mod session;

pub use session::{clear_session_ready, mark_session_ready, session_ready};

use crate::log_filters::PlayerList;
use crate::server::is_running;
use crate::utils::environment::fetch_var;
use crate::utils::scheduler_state::{load_scheduler_state, JobRuntimeInfo, SchedulerState};
use a2s::info::Info;
use a2s::A2SClient;
use bepinex_info::BepInExInfo;
use jobs_info::JobInfo;
use knock::udp_port_open;
use log::{debug, error};
use serde::{Deserialize, Serialize};
use std::fmt::{Display, Formatter};
use std::net::SocketAddrV4;
use std::time::Duration;

/// Long enough for a loopback or LAN answer, short enough that a server which will never
/// answer (crossplay, `PUBLIC=0`) does not stall a 3s healthcheck. The crate default is 5s.
const A2S_TIMEOUT: Duration = Duration::from_secs(1);

/// An A2S client with [`A2S_TIMEOUT`] applied.
pub fn a2s_client() -> a2s::errors::Result<A2SClient> {
  let mut client = A2SClient::new()?;
  client.set_timeout(A2S_TIMEOUT)?;
  Ok(client)
}

/// How far along the server is. Only `Online` accepts players.
///
/// A2S answers only for a public, non-crossplay server. Every other server is placed by
/// knocking its ports and, for crossplay, the session marker (#1571):
///
/// | mode            | query port (`PORT+1`) | game port (`PORT`) | ready signal          |
/// |-----------------|-----------------------|--------------------|-----------------------|
/// | public          | Steam initialised     | ready              | A2S, game port        |
/// | `PUBLIC=0`      | Steam initialised     | ready              | game port             |
/// | crossplay       | Steam initialised     | never              | session marker        |
#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum ServerState {
  /// No Valheim process.
  #[default]
  Offline,
  /// The process is up but has not opened any port yet.
  Starting,
  /// The query port is open; the world is still loading.
  Listening,
  /// Accepting connections.
  Online,
}

fn local_state(
  running: bool,
  game_port_open: bool,
  query_port_open: bool,
  session_ready: bool,
) -> ServerState {
  if !running {
    ServerState::Offline
  } else if game_port_open || session_ready {
    ServerState::Online
  } else if query_port_open {
    ServerState::Listening
  } else {
    ServerState::Starting
  }
}

fn probe_local_state() -> ServerState {
  if !is_running() {
    return ServerState::Offline;
  }
  let port = fetch_var("PORT", "2456").parse::<u16>().unwrap_or(2456);
  local_state(
    true,
    udp_port_open(port),
    udp_port_open(port.saturating_add(1)),
    session_ready(),
  )
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct ServerInfo {
  pub name: String,
  pub version: String,
  pub players: u8,
  pub max_players: u8,
  pub map: String,
  pub online: bool,
  #[serde(default)]
  pub state: ServerState,
  pub bepinex: BepInExInfo,
  pub jobs: Vec<JobInfo>,
  pub scheduler_state: SchedulerState,
}

impl ServerInfo {
  fn scheduler_state_with_configured_jobs(jobs: &[JobInfo]) -> SchedulerState {
    let mut scheduler_state = load_scheduler_state();
    for job in jobs {
      if scheduler_state
        .jobs
        .iter()
        .any(|existing| existing.name == job.name)
      {
        continue;
      }
      scheduler_state.jobs.push(JobRuntimeInfo {
        name: job.name.clone(),
        ..JobRuntimeInfo::default()
      });
    }
    scheduler_state
  }

  pub fn new(address: SocketAddrV4) -> ServerInfo {
    match a2s_client().and_then(|client| client.info(address)) {
      Ok(a2s_info) => ServerInfo::from(a2s_info),
      Err(err) => {
        let state = probe_local_state();
        if state == ServerState::Offline {
          error!("Failed to request server information from {address}: {err}");
        } else {
          debug!("A2S query to {address} failed ({err}); local probes say {state:?}");
        }
        ServerInfo::from(state)
      }
    }
  }

  pub fn offline() -> ServerInfo {
    let unknown = String::from("Unknown");
    let jobs = JobInfo::configured();
    ServerInfo {
      name: fetch_var("NAME", &unknown),
      version: unknown.clone(),
      players: 0,
      max_players: 0,
      map: fetch_var("NAME", &unknown),
      online: false,
      state: ServerState::Offline,
      bepinex: BepInExInfo::disabled(),
      scheduler_state: Self::scheduler_state_with_configured_jobs(&jobs),
      jobs,
    }
  }
}

/// A server A2S could not reach. Players come from Odin's log-based list; version and
/// max players are unknown.
impl From<ServerState> for ServerInfo {
  fn from(state: ServerState) -> ServerInfo {
    if state == ServerState::Offline {
      return ServerInfo::offline();
    }
    ServerInfo {
      online: state == ServerState::Online,
      state,
      players: u8::try_from(PlayerList::online().len()).unwrap_or(u8::MAX),
      bepinex: BepInExInfo::new(),
      ..ServerInfo::offline()
    }
  }
}

impl From<SocketAddrV4> for ServerInfo {
  fn from(address: SocketAddrV4) -> ServerInfo {
    ServerInfo::new(address)
  }
}

/// The version the server advertises in its A2S keywords field.
///
/// Whatever is on the other end of the query decides what to put here, and it is
/// free to send nothing. Unwrapping it meant a server that omitted the field took
/// down `/status` with a panic.
///
/// Current Valheim sends `g=<game version>,n=<network version>,m=<modifiers>`, e.g.
/// `g=1.0.20,n=41,m=`; the game version is the `g` entry. Anything without one is
/// passed through as it is.
fn version_from_keywords(keywords: Option<&str>) -> String {
  let game_version = keywords.and_then(|keywords| {
    keywords
      .split(',')
      .find_map(|entry| entry.trim().strip_prefix("g="))
      .map(str::trim)
      .filter(|version| !version.is_empty())
  });
  if let Some(version) = game_version {
    return version.to_string();
  }
  match keywords {
    Some(keywords) if !keywords.trim().is_empty() => keywords.trim().to_string(),
    _ => {
      error!("Server did not report a version in its A2S keywords field");
      String::from("Unknown")
    }
  }
}

impl From<Info> for ServerInfo {
  fn from(info: Info) -> ServerInfo {
    let version = version_from_keywords(info.extended_server_info.keywords.as_deref());
    let jobs = JobInfo::configured();
    ServerInfo {
      name: info.name,
      version,
      players: info.players,
      max_players: info.max_players,
      map: info.map,
      online: true,
      state: ServerState::Online,
      bepinex: BepInExInfo::new(),
      scheduler_state: Self::scheduler_state_with_configured_jobs(&jobs),
      jobs,
    }
  }
}

impl Display for ServerInfo {
  fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
    let bepinex = &self.bepinex;
    let mut server_info = vec![
      format!("Name: {}", &self.name),
      format!("Players: {}/{}", &self.players, &self.max_players),
      format!("Map: {}", &self.map),
      format!("BepInEx Enabled: {}", bepinex.enabled),
    ];
    if bepinex.enabled {
      let mods: Vec<String> = bepinex.mods.iter().map(|m| String::from(&m.name)).collect();
      server_info.push(format!("BepInEx Mods: {}", mods.join(", ")));
    }
    write!(f, "{}", server_info.join("\n"))
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use crate::constants::{AUTO_BACKUP_JOB, AUTO_UPDATE_JOB, SCHEDULED_RESTART_JOB};

  #[test]
  fn version_falls_back_when_the_server_sends_no_keywords() {
    assert_eq!(version_from_keywords(None), "Unknown");
  }

  #[test]
  fn version_falls_back_when_keywords_are_blank() {
    assert_eq!(version_from_keywords(Some("")), "Unknown");
    assert_eq!(version_from_keywords(Some("   ")), "Unknown");
  }

  #[test]
  fn version_is_the_reported_keywords() {
    assert_eq!(version_from_keywords(Some("0.217.46")), "0.217.46");
  }

  /// The keywords a Valheim 1.0.20 server sent in local testing.
  #[test]
  fn version_is_the_game_entry_of_structured_keywords() {
    assert_eq!(version_from_keywords(Some("g=1.0.20,n=41,m=")), "1.0.20");
    assert_eq!(version_from_keywords(Some("n=41, g=1.0.20")), "1.0.20");
  }

  #[test]
  fn structured_keywords_without_a_game_version_pass_through() {
    assert_eq!(version_from_keywords(Some("g=,n=41,m=")), "g=,n=41,m=");
  }

  #[test]
  fn local_state_follows_the_ports_and_the_marker() {
    use ServerState::*;
    // (running, game port, query port, session marker) -> state
    for (running, game, query, session, want) in [
      (false, true, true, true, Offline),
      (true, false, false, false, Starting),
      (true, false, true, false, Listening),
      (true, true, true, false, Online),
      (true, false, true, true, Online),
      (true, false, false, true, Online),
    ] {
      assert_eq!(
        local_state(running, game, query, session),
        want,
        "running={running} game={game} query={query} session={session}"
      );
    }
  }

  #[test]
  fn only_an_online_state_is_online() {
    assert!(!ServerInfo::from(ServerState::Offline).online);
    assert!(!ServerInfo::from(ServerState::Starting).online);
    assert!(!ServerInfo::from(ServerState::Listening).online);
    assert!(ServerInfo::from(ServerState::Online).online);
  }

  #[test]
  fn state_serializes_lowercase() {
    let json = serde_json::to_value(ServerInfo::from(ServerState::Listening)).unwrap();
    assert_eq!(json["state"], "listening");
    assert_eq!(json["online"], false);
  }

  #[test]
  fn configured_jobs_cover_every_scheduled_job() {
    let names: Vec<String> = JobInfo::configured()
      .into_iter()
      .map(|job| job.name)
      .collect();
    assert_eq!(
      names,
      vec![AUTO_UPDATE_JOB, AUTO_BACKUP_JOB, SCHEDULED_RESTART_JOB]
    );
  }
}
