#!/usr/bin/env bash
#
# Tests for the pure helper functions in src/scripts/entrypoint.sh.
#
# entrypoint.sh guards its main flow behind a BASH_SOURCE check, so sourcing it
# here defines the functions without launching a server.
#
# Run with: ./src/scripts/tests/entrypoint_test.sh

set -uo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

# shellcheck source=../entrypoint.sh
source "${SCRIPT_DIR}/../entrypoint.sh"
set +e

failures=0
assertions=0

assert_eq() {
  local expected="$1" actual="$2" name="$3"
  assertions=$((assertions + 1))
  if [ "$expected" = "$actual" ]; then
    printf 'ok   %s\n' "$name"
  else
    printf 'FAIL %s\n       expected: %q\n       actual:   %q\n' "$name" "$expected" "$actual"
    failures=$((failures + 1))
  fi
}

assert_contains() {
  local haystack="$1" needle="$2" name="$3"
  assertions=$((assertions + 1))
  if [[ "$haystack" == *"$needle"* ]]; then
    printf 'ok   %s\n' "$name"
  else
    printf 'FAIL %s\n       %q does not contain %q\n' "$name" "$haystack" "$needle"
    failures=$((failures + 1))
  fi
}

# --- parse_total_memory_mb -------------------------------------------------

assert_eq "32022" \
  "$(printf 'MemTotal:       32791208 kB\nMemFree:  1000 kB\n' | parse_total_memory_mb)" \
  "parse_total_memory_mb reads MemTotal in kB"

assert_eq "1024" \
  "$(printf 'MemTotal:        1048576 kB\n' | parse_total_memory_mb)" \
  "parse_total_memory_mb converts exactly 1GiB"

assert_eq "" \
  "$(printf 'SwapTotal:  0 kB\n' | parse_total_memory_mb)" \
  "parse_total_memory_mb yields empty without a MemTotal line"

assert_eq "" \
  "$(printf '' | parse_total_memory_mb)" \
  "parse_total_memory_mb yields empty on empty input"

# Regression: the previous implementation piped `free -h` through `tr -d 'G'`,
# which leaves the "i" of "31Gi" behind and fed "31i" to bc.
assert_eq "" \
  "$(printf 'MemTotal: 31Gi\n' | parse_total_memory_mb | tr -dc 'a-z')" \
  "parse_total_memory_mb never emits a unit suffix"

# --- format_memory_gb ------------------------------------------------------

assert_eq "31.3" "$(format_memory_gb 32022)" "format_memory_gb renders one decimal"
assert_eq "1.0" "$(format_memory_gb 1024)" "format_memory_gb renders whole GB"
assert_eq "0.5" "$(format_memory_gb 512)" "format_memory_gb renders sub-GB"

# --- check_memory ----------------------------------------------------------
# Stub log() and total_memory_mb() to capture what check_memory reports.

log() { printf '%s\n' "$*"; }

total_memory_mb() { printf '32022'; }
assert_contains "$(check_memory)" "Total memory: 31.3 GB" "check_memory reports total on a large host"

total_memory_mb() { printf '2048'; }
assert_contains "$(check_memory)" "Total memory: 2.0 GB" "check_memory accepts exactly 2GB"

total_memory_mb() { printf '1024'; }
assert_contains "$(check_memory)" "less than 2GB of RAM" "check_memory warns below 2GB"

total_memory_mb() { printf ''; }
assert_contains "$(check_memory)" "Unable to determine total system memory" \
  "check_memory degrades gracefully when memory is unknown"

# Guard against the old failure mode: a non-numeric reading must not produce a
# shell error, it must take the "unknown" branch.
total_memory_mb() { printf '31i'; }
output="$(check_memory 2>&1)"
assert_contains "$output" "Unable to determine total system memory" \
  "check_memory handles a non-numeric reading"
assert_eq "" "$(printf '%s' "$output" | grep -c 'syntax error' | tr -d '0')" \
  "check_memory emits no arithmetic syntax error"

# --- check_steamcmd_64bit ----------------------------------------------------

# shellcheck source=../utils.sh
source "${SCRIPT_DIR}/../utils.sh"
log() { printf '%s\n' "$*"; }

steamcmd_dir="$(mktemp -d)"
trap 'rm -rf "$steamcmd_dir"' EXIT

unset STEAMCMD_64BIT
check_steamcmd_64bit "$steamcmd_dir" >/dev/null
assert_eq "0" "$?" "check_steamcmd_64bit is a no-op when STEAMCMD_64BIT is unset"

STEAMCMD_64BIT=0 check_steamcmd_64bit "$steamcmd_dir" >/dev/null
assert_eq "0" "$?" "check_steamcmd_64bit is a no-op when STEAMCMD_64BIT=0"

output="$(STEAMCMD_64BIT=1 check_steamcmd_64bit "$steamcmd_dir")"
assert_eq "1" "$?" "check_steamcmd_64bit fails when linux64/steamcmd is missing"
assert_contains "$output" "STEAMCMD_64BIT_BINARIES=1" "check_steamcmd_64bit explains how to fix a missing binary"

mkdir -p "$steamcmd_dir/linux64"
printf '#!/bin/sh\n' >"$steamcmd_dir/linux64/steamcmd"
chmod 644 "$steamcmd_dir/linux64/steamcmd"
STEAMCMD_64BIT=1 check_steamcmd_64bit "$steamcmd_dir" >/dev/null
assert_eq "1" "$?" "check_steamcmd_64bit fails when linux64/steamcmd is not executable"

chmod 755 "$steamcmd_dir/linux64/steamcmd"
output="$(STEAMCMD_64BIT=TRUE check_steamcmd_64bit "$steamcmd_dir")"
assert_eq "0" "$?" "check_steamcmd_64bit passes with an executable linux64/steamcmd"
assert_contains "$output" "64-bit" "check_steamcmd_64bit reports the 64-bit mode"

# --- repair_steamcmd_seed ----------------------------------------------------

seed_root="$(mktemp -d)"
trap 'rm -rf "$steamcmd_dir" "$seed_root"' EXIT
packaged="$seed_root/packaged"
mkdir -p "$packaged"
printf 'packaged-sh\n' >"$packaged/steamcmd.sh"
printf 'packaged-bin\n' >"$packaged/steamcmd"
chmod 755 "$packaged/steamcmd.sh" "$packaged/steamcmd"

missing="$seed_root/missing/steamcmd"
repair_steamcmd_seed "$missing" "$packaged" >/dev/null
assert_eq "0" "$?" "repair_steamcmd_seed is a no-op when the steamcmd dir does not exist"
assert_eq "no" "$([ -e "$missing" ] && echo yes || echo no)" "repair_steamcmd_seed leaves a missing dir for the wrapper to seed"

empty="$seed_root/empty/steamcmd"
mkdir -p "$empty"
output="$(repair_steamcmd_seed "$empty" "$packaged")"
assert_eq "0" "$?" "repair_steamcmd_seed succeeds on an empty steamcmd dir"
assert_eq "packaged-sh" "$(cat "$empty/steamcmd.sh" 2>/dev/null)" "repair_steamcmd_seed restores steamcmd.sh"
assert_eq "packaged-bin" "$(cat "$empty/linux32/steamcmd" 2>/dev/null)" "repair_steamcmd_seed restores linux32/steamcmd"
assert_contains "$output" "Re-seeded" "repair_steamcmd_seed logs the repair"

healthy="$seed_root/healthy/steamcmd"
mkdir -p "$healthy/linux32"
printf 'updated-sh\n' >"$healthy/steamcmd.sh"
printf 'updated-bin\n' >"$healthy/linux32/steamcmd"
output="$(repair_steamcmd_seed "$healthy" "$packaged")"
assert_eq "0" "$?" "repair_steamcmd_seed succeeds on a healthy steamcmd dir"
assert_eq "updated-sh" "$(cat "$healthy/steamcmd.sh")" "repair_steamcmd_seed keeps a self-updated steamcmd.sh"
assert_eq "updated-bin" "$(cat "$healthy/linux32/steamcmd")" "repair_steamcmd_seed keeps a self-updated linux32/steamcmd"
assert_eq "" "$output" "repair_steamcmd_seed is silent when nothing is missing"

partial="$seed_root/partial/steamcmd"
mkdir -p "$partial/linux32"
printf 'updated-bin\n' >"$partial/linux32/steamcmd"
repair_steamcmd_seed "$partial" "$packaged" >/dev/null
assert_eq "packaged-sh" "$(cat "$partial/steamcmd.sh" 2>/dev/null)" "repair_steamcmd_seed restores only the missing steamcmd.sh"
assert_eq "updated-bin" "$(cat "$partial/linux32/steamcmd")" "repair_steamcmd_seed does not overwrite an existing linux32/steamcmd"

broken="$seed_root/broken/steamcmd"
mkdir -p "$broken"
output="$(repair_steamcmd_seed "$broken" "$seed_root/nope")"
assert_eq "1" "$?" "repair_steamcmd_seed fails when the packaged copy is unavailable"
assert_contains "$output" "Could not re-seed" "repair_steamcmd_seed explains a failed repair"

# --- prepare_rootless_env ----------------------------------------------------
# The logic lives in `odin rootless-env` (unit tests in src/odin/utils/rootless.rs);
# these check the shim evaluates its output and survives its failure.

(
  unset LD_PRELOAD NSS_WRAPPER_PASSWD NSS_WRAPPER_GROUP
  odin() {
    [ "$1" = rootless-env ] || return 99
    printf "export NSS_WRAPPER_PASSWD='/tmp/a b'\nexport LD_PRELOAD='x.so:libnss_wrapper.so'\n"
  }
  prepare_rootless_env
  printf '%s|%s|%s' "$?" "${NSS_WRAPPER_PASSWD-}" "${LD_PRELOAD-}"
) >"$seed_root/shim1"
assert_eq "0|/tmp/a b|x.so:libnss_wrapper.so" "$(cat "$seed_root/shim1")" \
  "prepare_rootless_env exports what odin rootless-env prints"

(
  unset LD_PRELOAD
  odin() {
    if [ "$1" = rootless-env ]; then
      echo "export LD_PRELOAD=bad"
      return 1
    fi
    echo "$*"
  }
  output="$(prepare_rootless_env)"
  printf '%s|%s|%s' "$?" "${LD_PRELOAD-}" "$output"
) >"$seed_root/shim2"
assert_contains "$(cat "$seed_root/shim2")" "1||" "prepare_rootless_env exports nothing when odin fails"
assert_contains "$(cat "$seed_root/shim2")" "rootless-env failed" "prepare_rootless_env logs the failure"

# --- check_home_access -------------------------------------------------------

home_root="$(mktemp -d)"
mkdir -p "$home_root/ok"
check_home_access "$home_root/ok" >/dev/null
assert_eq "0" "$?" "check_home_access passes for an accessible home"

# Root ignores permission bits, so the denied case is only meaningful for other uids.
if [ "$(id -u)" -ne 0 ]; then
  mkdir -p "$home_root/denied"
  chmod 000 "$home_root/denied"
  output="$(check_home_access "$home_root/denied")"
  assert_eq "1" "$?" "check_home_access fails when the home cannot be entered"
  assert_contains "$output" "$(id -u):$(id -g)" "check_home_access names the uid:gid that needs access"
  chmod 755 "$home_root/denied"
fi
rm -rf "$home_root"

chmod -R u+w "$seed_root"
rm -rf "$seed_root"

# --- summary ---------------------------------------------------------------

printf '\n%d assertions, %d failures\n' "$assertions" "$failures"
[ "$failures" -eq 0 ]
