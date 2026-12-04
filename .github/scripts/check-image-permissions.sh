#!/usr/bin/env bash
# Checks that a built valheim image is usable by the uids people actually run it as,
# without downloading the game.
#
#   1000:1000 - the documented `user:` / `runAsUser` value, and the image's own steam user
#   111:1000  - steam's uid before #1507; existing `runAsUser: 111` setups rely on it
#   2002:1000 - an arbitrary uid in the steam group
#   1002:1001 - an arbitrary uid:gid the image knows nothing about (#1604)
#
# For each uid:gid, after the entrypoint's own prepare_rootless_env (odin rootless-env):
#   - it must have a passwd and group entry (built in for 1000/111, synthesized through
#     libnss_wrapper otherwise). The Valheim server segfaults at startup (in PlayFab's
#     logger) when getpwuid(getuid()) returns NULL.
#   - it must be able to write every directory odin's install preflight checks
#     (`preflight_write_checks` in src/odin/server/install.rs) plus $HOME, with the game,
#     backup and save directories left unmounted.
# It also checks a read-only root filesystem with the documented writable mounts.
# Sudo is blocked with no-new-privileges, as it is under `allowPrivilegeEscalation: false`,
# so the entrypoint's chown fallback cannot paper over a bad image.
#
# Usage: .github/scripts/check-image-permissions.sh <image>
set -euo pipefail

IMAGE="${1:?usage: $0 <image>}"
USERS=("1000:1000" "111:1000" "2002:1000" "1002:1001")

steam_uid="$(docker run --rm --entrypoint id "${IMAGE}" -u steam)"
if [ "${steam_uid}" != "1000" ]; then
  echo "FAIL: steam should be uid 1000, image has ${steam_uid}"
  exit 1
fi
echo "ok   steam is uid 1000"

home_mode="$(docker run --rm --entrypoint stat "${IMAGE}" -c %a /home/steam)"
if [ "${home_mode}" != "1777" ]; then
  echo "FAIL: /home/steam should be sticky and world-writable (1777), image has ${home_mode}"
  exit 1
fi
echo "ok   /home/steam is 1777, so any uid can seed its own Steam state"

game_mode="$(docker run --rm --entrypoint stat "${IMAGE}" -c %a /home/steam/valheim)"
if [ "${game_mode}" != "1777" ]; then
  echo "FAIL: /home/steam/valheim should be sticky and world-writable (1777) so an unmounted"
  echo "     game directory takes an install from any uid, image has ${game_mode}"
  exit 1
fi
echo "ok   /home/steam/valheim is 1777, so any uid can install the game without a volume"

# Nothing else the image ships may be world-writable: any uid could rewrite the steamcmd
# binaries.
world_writable="$(docker run --rm --entrypoint find "${IMAGE}" /home/steam -xdev -mindepth 1 \
  ! -type l -perm -o+w ! -path /home/steam/valheim)"
if [ -n "${world_writable}" ]; then
  echo "FAIL world-writable entries under /home/steam:"
  echo "${world_writable}" | head -20
  exit 1
fi
echo "ok   nothing else under /home/steam is world-writable"

failures=0
for user in "${USERS[@]}"; do
  if output="$(docker run --rm --user "${user}" --security-opt no-new-privileges \
    --entrypoint bash "${IMAGE}" -c '
      source /entrypoint.sh
      set -e
      prepare_rootless_env
      status=0
      if ! getent passwd "$(id -u)" >/dev/null; then
        echo "  no passwd entry for uid $(id -u); the Valheim server segfaults without one"
        status=1
      fi
      if ! getent group "$(id -g)" >/dev/null; then
        echo "  no group entry for gid $(id -g)"
        status=1
      fi
      if [ -n "${PUID:-}" ] || [ -n "${PGID:-}" ]; then
        echo "  PUID/PGID should not be baked into image ENV (got PUID=${PUID:-} PGID=${PGID:-})"
        status=1
      fi
      steamcmd32=/home/steam/.local/share/Steam/steamcmd/linux32/steamcmd
      if [ ! -x "$steamcmd32" ]; then
        echo "  prepare_rootless_env did not provide $steamcmd32"
        status=1
      elif grep -q "cannot be preloaded" <<<"$("$steamcmd32" --help 2>&1 || true)"; then
        echo "  32-bit steamcmd failed to preload libnss_wrapper.so"
        status=1
      fi
      # The game, backup and save locations, unmounted: the image directory or a new one.
      for p in "$GAME_LOCATION" "$BACKUP_LOCATION" "$SAVE_LOCATION"; do
        if ! mkdir -p "$p" 2>/dev/null; then
          echo "  cannot create $p ($(stat -c "%U:%G %a" "$(dirname "$p")"))"
          status=1
        fi
      done
      for p in "$HOME" "$GAME_LOCATION" "$BACKUP_LOCATION" "$SAVE_LOCATION" /home/steam/Steam /home/steam/.steam /home/steam/.local/share/Steam \
               /home/steam/steamcmd /home/steam/.local/share/Steam/steamcmd /tmp; do
        [ -d "$p" ] || continue
        if touch "$p/.permcheck" 2>/dev/null; then
          rm -f "$p/.permcheck"
        else
          echo "  not writable: $p ($(stat -c "%U:%G %a" "$p"))"
          status=1
        fi
      done
      exit $status' 2>&1)"; then
    echo "ok   --user ${user} has passwd/group entries and can write every preflight path"
  else
    echo "FAIL --user ${user}"
    echo "${output}"
    failures=$((failures + 1))
  fi
done

# A read-only root filesystem (readOnlyRootFilesystem / read_only) with the writable mounts
# docs/tutorials/rootless_design.md lists: the Steam state is seeded into the empty .steam
# and .local mounts, and every path the server writes is writable.
ro_user="1002:1001"
ro_mounts=(--read-only --tmpfs /tmp --tmpfs "/home/steam/valheim:uid=1002,gid=1001"
  --tmpfs "/home/steam/backups:uid=1002,gid=1001"
  --tmpfs "/home/steam/.config/unity3d/IronGate/Valheim:uid=1002,gid=1001")
if output="$(docker run --rm --user "${ro_user}" --security-opt no-new-privileges \
  "${ro_mounts[@]}" --tmpfs "/home/steam/.steam:exec,uid=1002,gid=1001" \
  --tmpfs "/home/steam/.local:exec,uid=1002,gid=1001" --entrypoint bash "${IMAGE}" -c '
    source /entrypoint.sh
    set -e
    prepare_rootless_env
    status=0
    getent passwd "$(id -u)" >/dev/null || { echo "  no passwd entry"; status=1; }
    [ -x /home/steam/.local/share/Steam/steamcmd/linux32/steamcmd ] ||
      { echo "  steamcmd was not seeded into the .local mount"; status=1; }
    for p in /home/steam/.steam /home/steam/.local/share/Steam/steamcmd "$GAME_LOCATION" \
             "$BACKUP_LOCATION" "$SAVE_LOCATION" /tmp; do
      touch "$p/.permcheck" 2>/dev/null && rm -f "$p/.permcheck" ||
        { echo "  not writable: $p"; status=1; }
    done
    exit $status' 2>&1)"; then
  echo "ok   --read-only with the documented mounts seeds Steam and can write every path"
else
  echo "FAIL --read-only with the documented mounts"
  echo "${output}"
  failures=$((failures + 1))
fi

# Without the .steam/.local mounts it cannot seed, and must say so with the ids and the doc.
output="$(docker run --rm --user "${ro_user}" --security-opt no-new-privileges \
  "${ro_mounts[@]}" --entrypoint odin "${IMAGE}" rootless-env 2>&1 >/dev/null || true)"
if grep -q "${ro_user}" <<<"${output}" && grep -q "rootless_design.md" <<<"${output}"; then
  echo "ok   --read-only without the Steam mounts explains which uid:gid needs what"
else
  echo "FAIL --read-only without the Steam mounts should warn with the uid:gid and the doc"
  echo "${output}"
  failures=$((failures + 1))
fi

[ "${failures}" -eq 0 ]
