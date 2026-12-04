#!/usr/bin/env bash
# Checks that a built valheim image is usable by the uids people actually run it as,
# without downloading the game.
#
#   1000:1000 - the documented `user:` / `runAsUser` value, and the image's own steam user
#   111:1000  - steam's uid before #1507; existing `runAsUser: 111` setups rely on it
#   2002:1000 - an arbitrary uid in the steam group; it has no passwd entry in the image,
#               so entrypoint.sh synthesizes one through libnss_wrapper (#1604)
#
# For each uid:
#   - it must have a passwd entry (built-in for 1000/111, synthesized via setup_nss_wrapper
#     for arbitrary uids). The Valheim server segfaults at startup (in PlayFab's logger)
#     when getpwuid(getuid()) returns NULL.
#   - it must be able to write every directory odin's install preflight checks
#     (`preflight_write_checks` in src/odin/server/install.rs) plus $HOME.
# Sudo is blocked with no-new-privileges, as it is under `allowPrivilegeEscalation: false`,
# so the entrypoint's chown fallback cannot paper over a bad image.
#
# Usage: .github/scripts/check-image-permissions.sh <image>
set -euo pipefail

IMAGE="${1:?usage: $0 <image>}"
BUILTIN_USERS=("1000:1000" "111:1000")
ARBITRARY_USERS=("2002:1000")

steam_uid="$(docker run --rm --entrypoint id "${IMAGE}" -u steam)"
if [ "${steam_uid}" != "1000" ]; then
  echo "FAIL: steam should be uid 1000, image has ${steam_uid}"
  exit 1
fi
echo "ok   steam is uid 1000"

# Group-writable is enough for every supported uid (all share gid 1000). A world-writable
# file under /home/steam would let any uid rewrite the steamcmd binaries.
world_writable="$(docker run --rm --entrypoint find "${IMAGE}" /home/steam -xdev -type f -perm -o+w)"
if [ -n "${world_writable}" ]; then
  echo "FAIL world-writable files under /home/steam:"
  echo "${world_writable}" | head -20
  exit 1
fi
echo "ok   nothing under /home/steam is world-writable"

failures=0
for user in "${BUILTIN_USERS[@]}"; do
  if output="$(docker run --rm --user "${user}" --security-opt no-new-privileges \
    --entrypoint bash "${IMAGE}" -c '
      status=0
      if ! getent passwd "$(id -u)" >/dev/null; then
        echo "  no passwd entry for uid $(id -u); the Valheim server segfaults without one"
        status=1
      fi
      for p in "$HOME" /home/steam/Steam /home/steam/.steam /home/steam/.local/share/Steam \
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
    echo "ok   --user ${user} has a passwd entry and can write every preflight path"
  else
    echo "FAIL --user ${user}"
    echo "${output}"
    failures=$((failures + 1))
  fi
done

for user in "${ARBITRARY_USERS[@]}"; do
  if output="$(docker run --rm --user "${user}" --security-opt no-new-privileges \
    --entrypoint bash "${IMAGE}" -c '
      set -e
      source /entrypoint.sh
      setup_nss_wrapper
      status=0
      if ! getent passwd "$(id -u)" >/dev/null; then
        echo "  setup_nss_wrapper did not provide a passwd entry for uid $(id -u)"
        status=1
      fi
      if ! getent group "$(id -g)" >/dev/null; then
        echo "  setup_nss_wrapper did not provide a group entry for gid $(id -g)"
        status=1
      fi
      if [ -n "${PUID:-}" ] || [ -n "${PGID:-}" ]; then
        echo "  PUID/PGID should not be baked into image ENV (got PUID=${PUID:-} PGID=${PGID:-})"
        status=1
      fi
      # Verify 32-bit binaries (steamcmd) preload libnss_wrapper without ELF-class errors.
      if [ -x /home/steam/.local/share/Steam/steamcmd/linux32/steamcmd ]; then
        ld_err="$(/home/steam/.local/share/Steam/steamcmd/linux32/steamcmd --help 2>&1 || true)"
        if grep -q "cannot be preloaded" <<<"$ld_err"; then
          echo "  32-bit binary failed to preload libnss_wrapper.so:"
          echo "  $ld_err"
          status=1
        fi
      fi
      for p in "$HOME" /home/steam/Steam /home/steam/.steam /home/steam/.local/share/Steam \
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
    echo "ok   --user ${user} gets nss_wrapper passwd/group entries and can write every preflight path"
  else
    echo "FAIL --user ${user}"
    echo "${output}"
    failures=$((failures + 1))
  fi
done

[ "${failures}" -eq 0 ]
