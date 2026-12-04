#!/usr/bin/env bash

# Exit immediately if a command exits with a non-zero status
set -e

export HOME="/home/steam"
export GAME_LOCATION=${GAME_LOCATION:-"${HOME}/valheim"}
export SAVE_LOCATION=${SAVE_LOCATION:-"${GAME_LOCATION}/saves"}
export MODS_LOCATION=${MODS_LOCATION:-"${GAME_LOCATION}/BepInEx/plugins"}
export BACKUP_LOCATION=${BACKUP_LOCATION:-"${GAME_LOCATION}/backups"}
export LOG_LOCATION="${GAME_LOCATION}/logs"

# Logging via odin
log() {
  odin log --message "$*"
}

# Return a best-effort runtime user label, even for numeric-only UIDs.
runtime_user_label() {
  if id -un >/dev/null 2>&1; then
    id -un
  else
    printf "uid:%s" "$(id -u)"
  fi
}

# Synthesize passwd/group entries via libnss_wrapper when the runtime UID or GID
# is absent from /etc/passwd or /etc/group. The Valheim server segfaults at startup
# (in PlayFab's logger) when getpwuid(getuid()) returns NULL, so arbitrary non-root
# UIDs need a virtual entry without requiring root or bind-mounting /etc/passwd.
setup_nss_wrapper() {
  local src_passwd="${1:-/etc/passwd}"
  local src_group="${2:-/etc/group}"
  local out_dir="${3:-/tmp}"
  local uid="${4:-$(id -u)}"
  local gid="${5:-$(id -g)}"

  local need_passwd=0 need_group=0
  if ! awk -F: -v id="$uid" '$3 == id { found=1; exit } END { exit !found }' "$src_passwd" 2>/dev/null; then
    need_passwd=1
  fi
  if ! awk -F: -v id="$gid" '$3 == id { found=1; exit } END { exit !found }' "$src_group" 2>/dev/null; then
    need_group=1
  fi
  if [ "$need_passwd" -eq 0 ] && [ "$need_group" -eq 0 ]; then
    return 0
  fi

  # mktemp names are unpredictable and created exclusively, so nothing planted at a
  # guessable path in a shared /tmp can be written through.
  local passwd_file group_file
  if [ "$need_passwd" -eq 1 ]; then
    if ! passwd_file="$(mktemp "${out_dir}/valheim-nss-passwd.XXXXXX" 2>/dev/null)" ||
      ! {
        cat "$src_passwd"
        printf 'steam-%s:x:%s:%s:Steam User:%s:/bin/bash\n' "$uid" "$uid" "$gid" "${HOME:-/home/steam}"
      } >"$passwd_file" 2>/dev/null; then
      log "Could not write a passwd file in ${out_dir}; getpwuid(${uid}) may fail"
      return 1
    fi
    export NSS_WRAPPER_PASSWD="$passwd_file"
  else
    export NSS_WRAPPER_PASSWD="$src_passwd"
  fi

  if [ "$need_group" -eq 1 ]; then
    if ! group_file="$(mktemp "${out_dir}/valheim-nss-group.XXXXXX" 2>/dev/null)" ||
      ! {
        cat "$src_group"
        printf 'steam-%s:x:%s:\n' "$gid" "$gid"
      } >"$group_file" 2>/dev/null; then
      log "Could not write a group file in ${out_dir}; getgrgid(${gid}) may fail"
      return 1
    fi
    export NSS_WRAPPER_GROUP="$group_file"
  else
    export NSS_WRAPPER_GROUP="$src_group"
  fi

  case ":${LD_PRELOAD:-}:" in
    *:libnss_wrapper.so:*) ;;
    "::") export LD_PRELOAD="libnss_wrapper.so" ;;
    *) export LD_PRELOAD="${LD_PRELOAD}:libnss_wrapper.so" ;;
  esac
}

# Run a command with elevated privileges when possible.
# If elevation is not available (common in explicit rootless user mode),
# return non-zero and let the caller decide whether to skip.
run_privileged() {
  if [ "$(id -u)" -eq 0 ]; then
    "$@"
    return $?
  fi

  if command -v sudo >/dev/null 2>&1 && sudo -n true >/dev/null 2>&1; then
    sudo "$@"
    return $?
  fi

  return 1
}

# Best-effort wrapper for privileged commands.
run_privileged_or_warn() {
  if ! run_privileged "$@"; then
    log "Skipping privileged command (no sudo/root): $*"
  fi
}

# Function to check and log the current user and steam user's ID and group ID
check_user_and_group() {
  log "Runtime user: $(runtime_user_label)"
  log "Runtime uid: $(id -u)"
  log "Runtime gid: $(id -g)"
  if id -u steam >/dev/null 2>&1; then
    log "Steam uid: $(id -u steam)"
    log "Steam gid: $(id -g steam)"
  else
    log "Steam user entry not found in /etc/passwd"
  fi
}

# Function to set up the environment, including sourcing utility scripts and setting environment variables
# A user-mounted /home/steam can still shut the runtime uid out. Fail with the fix instead
# of a trail of "command not found" errors.
# Usage: check_home_access [home]
check_home_access() {
  local home="${1:-/home/steam}"
  if [ -x "$home" ] && [ -r "$home" ]; then
    return 0
  fi
  log "Cannot enter ${home}: make it readable and searchable by uid:gid $(id -u):$(id -g)"
  return 1
}

# The image keeps the Steam client state (~/.steam, ~/.local/share/Steam) as a read-only
# template, and /home/steam is sticky and world-writable like /tmp. Each container copies the
# template in, so the copy belongs to whatever uid:gid the container runs as, while the
# image's own files stay writable only by steam.
# Usage: seed_steam_home [template] [home]
seed_steam_home() {
  local template="${1:-/home/steam/.steam-template}"
  local home="${2:-$HOME}"
  [ -d "$template" ] || return 0

  local entry name
  for entry in "$template"/.[!.]* "$template"/*; do
    [ -e "$entry" ] || [ -L "$entry" ] || continue
    name="${entry##*/}"
    if [ -e "${home}/${name}" ] || [ -L "${home}/${name}" ]; then
      continue
    fi
    if ! cp -RP --preserve=mode,timestamps "$entry" "${home}/${name}" 2>/dev/null ||
      ! chmod -R u+rwX "${home}/${name}" 2>/dev/null; then
      log "Could not copy ${entry} into ${home}; SteamCMD cannot run. Make ${home} writable by uid:gid $(id -u):$(id -g)"
      return 1
    fi
  done
}

setup_environment() {
  if [ -f "/home/steam/scripts/utils.sh" ]; then
    source "/home/steam/scripts/utils.sh"
  fi

  export NAME
  NAME=$(sed -e 's/^"//' -e 's/"$//' <<<"$NAME")
  export WORLD
  WORLD=$(sed -e 's/^"//' -e 's/"$//' <<<"$WORLD")
  export PASSWORD
  PASSWORD=$(sed -e 's/^"//' -e 's/"$//' <<<"$PASSWORD")
  export ODIN_CONFIG_FILE="${ODIN_CONFIG_FILE:-"${GAME_LOCATION}/config.json"}"
  export ODIN_DISCORD_FILE="${ODIN_DISCORD_FILE:-"${GAME_LOCATION}/discord.json"}"

  # Set timezone (best effort). In rootless mode, /etc may be read-only.
  if [ -f "/usr/share/zoneinfo/$TZ" ]; then
    run_privileged_or_warn ln -snf "/usr/share/zoneinfo/$TZ" /etc/localtime
  else
    log "Timezone '$TZ' not found under /usr/share/zoneinfo; skipping /etc/localtime update"
  fi
  run_privileged_or_warn sh -c 'printf "%s\n" "$1" > /etc/timezone' sh "$TZ"
}

# STEAMCMD_64BIT=1 makes odin run SteamCMD's 64-bit binary (it sets STEAM_PLATFORM=linux64
# for every steamcmd call). Fail early when the image does not ship that binary: the 32-bit
# fallback cannot run under the runtimes this option exists for (gVisor, Kata).
check_steamcmd_64bit() {
  local steamcmd_dir="${1:-${HOME}/.local/share/Steam/steamcmd}"
  is_truthy "${STEAMCMD_64BIT:-0}" || return 0

  if [ -x "${steamcmd_dir}/linux64/steamcmd" ]; then
    log "STEAMCMD_64BIT is set: SteamCMD runs as 64-bit (linux64)"
    return 0
  fi

  log "STEAMCMD_64BIT is set but ${steamcmd_dir}/linux64/steamcmd is missing or not executable. Use an image built with STEAMCMD_64BIT_BINARIES=1, and do not mount a volume over ${steamcmd_dir}."
  return 1
}

# Debian's /usr/bin/steamcmd wrapper only seeds the steamcmd dir when it does not exist, so a
# dir that exists but lacks steamcmd.sh makes every steamcmd call exit 127. 3.8.11 shipped
# that dir empty, and a named volume first mounted under 3.8.11 keeps it empty on every later
# image. Restore just the missing files from the packaged copy (as the wrapper would);
# steamcmd replaces them with newer ones itself on first run.
repair_steamcmd_seed() {
  local steamcmd_dir="${1:-${HOME}/.local/share/Steam/steamcmd}"
  local packaged_dir="${2:-/usr/lib/games/steam}"

  [ -d "$steamcmd_dir" ] || return 0
  if [ -e "${steamcmd_dir}/steamcmd.sh" ] && [ -e "${steamcmd_dir}/linux32/steamcmd" ]; then
    return 0
  fi

  if mkdir -p "${steamcmd_dir}/linux32" &&
    { [ -e "${steamcmd_dir}/steamcmd.sh" ] || cp "${packaged_dir}/steamcmd.sh" "${steamcmd_dir}/"; } &&
    { [ -e "${steamcmd_dir}/linux32/steamcmd" ] || cp "${packaged_dir}/steamcmd" "${steamcmd_dir}/linux32/"; }; then
    log "Re-seeded ${steamcmd_dir} from ${packaged_dir}: it existed without steamcmd.sh or linux32/steamcmd (left empty by 3.8.11 in a persisted volume)"
    return 0
  fi

  log "Could not re-seed ${steamcmd_dir} from ${packaged_dir}; steamcmd will fail with exit 127. Delete that directory (or the volume holding it) and restart."
  return 1
}

# Function to safely shut down the server
clean_up() {
  log "Safely shutting down..."
}

# Trap signals for safe shutdown
trap clean_up INT TERM

# Function to create directories with specified ownership and permissions
create_dir_with_ownership() {
  local user=$1
  local group=$2
  local dir=$3

  mkdir -p "${dir}"
  run_privileged_or_warn chown -R "${user}:${group}" "${dir}"
  run_privileged_or_warn chmod -R ug+rw "${dir}"
}

# Function to set up the filesystem, ensuring correct ownership and permissions
setup_filesystem() {
  log "Setting up file systems"

  run_privileged_or_warn chown -R "$PUID:$PGID" "$HOME"
  run_privileged_or_warn chmod -R ug+rwx "$HOME"
  # Ensure /tmp remains writable for steamcmd/work files even when host-mounted.
  run_privileged_or_warn mkdir -p /tmp
  run_privileged_or_warn chown root:root /tmp
  run_privileged_or_warn chmod 1777 /tmp

  create_dir_with_ownership "$PUID" "$PGID" "$SAVE_LOCATION"
  create_dir_with_ownership "$PUID" "$PGID" "$MODS_LOCATION"
  create_dir_with_ownership "$PUID" "$PGID" "$BACKUP_LOCATION"
  create_dir_with_ownership "$PUID" "$PGID" "$GAME_LOCATION"
  create_dir_with_ownership "$PUID" "$PGID" "$GAME_LOCATION/logs"
  mkdir -p /home/steam/scripts || log "Could not create /home/steam/scripts without elevated permissions"

  run_privileged_or_warn usermod -d /home/steam steam
}

# Validate that key runtime paths are writable for the current user.
validate_runtime_paths() {
  local path
  for path in "$HOME" "$GAME_LOCATION" "$SAVE_LOCATION" "$MODS_LOCATION" "$BACKUP_LOCATION" /tmp; do
    mkdir -p "$path" 2>/dev/null || true
    if [ ! -w "$path" ]; then
      log "Path is not writable by runtime user: $path"
      log "If you run with a custom user, ensure mounted volumes and /home/steam are writable by uid:gid $(id -u):$(id -g)"
    fi
  done
}

# Parse total memory, in whole MB, from /proc/meminfo content on stdin.
# Prints nothing when the input has no MemTotal line.
parse_total_memory_mb() {
  awk '/^MemTotal:/ { printf "%d", $2 / 1024; exit }'
}

# Total system memory in whole MB, or empty if it cannot be determined.
#
# /proc/meminfo is used in preference to `free`, whose human-readable output is
# both locale-dependent and suffixed ("31Gi" on current procps), which silently
# broke the arithmetic this check used to do.
total_memory_mb() {
  if [ -r /proc/meminfo ]; then
    parse_total_memory_mb </proc/meminfo
  else
    free -m 2>/dev/null | awk '/^Mem:/ { printf "%d", $2; exit }'
  fi
}

# Render whole MB as GB with a single decimal place.
format_memory_gb() {
  awk -v mb="$1" 'BEGIN { printf "%.1f", mb / 1024 }'
}

# Function to check if the system has sufficient memory
check_memory() {
  local total_mb
  total_mb=$(total_memory_mb)

  case "$total_mb" in
    "" | *[!0-9]*)
      log "Unable to determine total system memory; skipping memory check"
      return 0
      ;;
  esac

  if [ "$total_mb" -lt 2048 ]; then
    log "Your system has less than 2GB of RAM! Valheim might not run on your system."
  else
    log "Total memory: $(format_memory_gb "$total_mb") GB"
  fi
}

# Main script execution
main() {
  # Provide virtual passwd/group entries when running as an arbitrary UID/GID
  setup_nss_wrapper || true

  log "Valheim Server - $(date)"
  log "Initializing your container..."

  # Check current user and steam user details
  check_user_and_group
  check_home_access || exit 1

  # Give this uid its own copy of the Steam state (any uid:gid, no shared group needed)
  seed_steam_home || true

  # Set up environment (sources utils.sh)
  setup_environment

  # Default ownership targets to the runtime UID/GID when not explicitly set
  # (the steam user when running as root).
  export PUID="${PUID:-$(default_owner_id "$(id -u)" "$(id -u)")}"
  export PGID="${PGID:-$(default_owner_id "$(id -u)" "$(id -g)")}"

  # Verify the 64-bit SteamCMD opt-in can be honoured
  check_steamcmd_64bit || exit 1

  # Check system memory
  check_memory

  # Set up the filesystem
  setup_filesystem

  # Validate runtime write access in rootless mode
  validate_runtime_paths

  # Repair a steamcmd dir left empty in a persisted volume (#1588)
  repair_steamcmd_seed || true

  # Navigate to the Valheim game directory
  log "Navigating to steam home..."
  cd /home/steam/valheim || exit 1

  # Launch the Valheim server
  log "Launching server..."
  exec /home/steam/scripts/start_valheim.sh
}

# Only run when executed, so tests can source this file for its functions.
if [ "${BASH_SOURCE[0]}" = "${0}" ]; then
  main "$@"
fi
