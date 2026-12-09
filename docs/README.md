# [Valheim]

<img src="./assets/valheim_docker_logo.png" width="500" height="auto" alt="Valheim Docker Logo">
<br>
<!-- Docker Pulls -->
<a href="https://hub.docker.com/r/mbround18/valheim">
  <img src="https://img.shields.io/docker/pulls/mbround18/valheim?style=for-the-badge" alt="Docker Pulls">
</a>

<!-- Docker Release Workflow -->
<a href="https://github.com/mbround18/valheim-docker/actions/workflows/images.yml">
  <img src="https://img.shields.io/github/actions/workflow/status/mbround18/valheim-docker/images.yml?label=Docker&style=for-the-badge" alt="Publish Images Workflow">
</a>

<!-- ALL-CONTRIBUTORS-BADGE:START - Do not remove or modify this section -->

[![All Contributors](https://img.shields.io/badge/all_contributors-18-orange.svg?style=flat-square)](#contributors-)

<!-- ALL-CONTRIBUTORS-BADGE:END -->

## Table of Contents

- [Valheim](#valheim)
  - [Running on a Bare-Metal Linux Server](#running-on-a-bare-metal-linux-server)
    - [From Release](#from-release)
    - [From Source](#from-source)
  - [Running with Docker](#running-with-docker)
    - [Download Locations](#download-locations)
      - [DockerHub](#dockerhub)
      - [GitHub Container Registry](#github-container-registry)
    - [Environment Variables](#environment-variables)
      - [Container Env Variables](#container-env-variables)
      - [Auto Update](#auto-update)
      - [Auto Backup](#auto-backup)
      - [Scheduled Restarts](#scheduled-restarts)
    - [Security: Migration to Rootless Design](#security-migration-to-rootless-design)
  - [Docker Compose](#docker-compose)
    - [Simple](#simple)
    - [Everything but the Kitchen Sink](#everything-but-the-kitchen-sink)
  - [Bundled Tools](#bundled-tools)
    - [Odin](#odin)
    - [Huginn HTTP Server](#huginn-http-server)
  - [Feature Information](#feature-information)
    - [BepInEx Support](#bepinex-support)
    - [Webhook Support](#webhook-support)
  - [Guides](#guides)
    - [Rootless Design Guide](#rootless-design-guide)
    - [How to Transfer Files](#how-to-transfer-files)
  - [Additional Information](#additional-information)
    - [Discord Release Notifications](#discord-release-notifications)
    - [Versions](#versions)
  - [Sponsors](#sponsors)
  - [Contributors ✨](#contributors-)
    - [External Guides](#external-guides)

## Running on a Bare-Metal Linux Server

### From Release

1. Navigate to [the latest release](https://github.com/mbround18/valheim-docker/releases/latest)
2. Download the archive for your platform (`odin+huginn-<version>-x86_64-unknown-linux-gnu.zip`) to your server
3. Extract it
4. Make the files executable `chmod +x {odin,huginn}`
5. Optional: Add the files to your PATH.
6. Navigate to the folder where you want your server installed.
7. Run `odin configure --password "Your Super Strong Password"` (you can also supply `--name "Server Name"`, `--port "Server Port"`, or other arguments available).
8. Finally, run `odin start`.

**More in-depth How-to Article:** [Running Valheim on a Linux Server](https://dev.to/mbround18/running-valheim-on-an-linux-server-4kh1)

### From Source

This repo bundles its tools in a way that you can run them without having to install Docker!
If you purely want to run this on a Linux-based system, without Docker, take a look at the links below:

- [Installing & Using Odin](../src/odin/README.md): Odin runs the show and does almost all the heavy lifting in this repo. It starts, stops, and manages your Valheim server instance.
- [Installing & Using Huginn](../src/huginn/README.md): Huginn is an HTTP server built on the same source as Odin and uses these capabilities to expose a few HTTP endpoints.

> Using the binaries to run on an Ubuntu Server, you will have to be more involved and configure a few things manually.
> If you want a managed, easy one-two punch to manage your server, then look at the Docker section.

## Running with Docker

### Mods Quick Start

Want to run Valheim with mods? Here's the shortest path:

- Set `TYPE=BepInEx` (installs the BepInEx framework automatically)
- Provide mods via `MODS` as a newline-separated list of dependency strings or direct URLs

Example (compose):

```yaml
services:
  valheim:
    image: mbround18/valheim:3
    user: "1000:1000"
    environment:
      - TYPE=BepInEx
      - |
        MODS=ValheimModding-Jotunn-*
        OdinPlus-OdinHorse-1.4.12
        https://cdn.thunderstore.io/live/repository/packages/abearcodes-SimpleRecycling-0.0.10.zip
```

Notes:

- Wildcards are supported and resolve to the latest version at startup:
  - `Author-Package-*` (latest)
  - `Author-Package-1.*` (latest matching major)
  - `Author-Package-1.2.*` (latest matching major/minor)
- Prefer pinning exact versions for stability in production
- With many mods, consider disabling automatic updates to avoid mismatch issues
- Mods come from Thunderstore by default. Set `MODS_REPOSITORY=hexium` to use [Hexium](https://hexium.gg), or prefix single entries with `hex:` / `ts:` to mix them. See [Mod Repositories](./tutorials/mod_repositories.md)

See the full guide: docs/tutorials/getting_started_with_mods.md

> This image uses version 3+ for all of its compose examples.
> Please use Docker engine >=20 or make adjustments accordingly.
> For production, pin to a major/minor tag (for example `:3`) and avoid `:latest`.
>
> [Guide to get started](https://github.com/mbround18/valheim-docker/discussions/28)
>
> Mod support is available through BepInEx. You are responsible for debugging mod-related startup issues. Modding is not officially supported by the Valheim developers, so incompatibilities can happen.
> See [Getting started with mods](./tutorials/getting_started_with_mods.md)

### Download Locations

#### DockerHub

<a href="https://hub.docker.com/r/mbround18/valheim">
  <img alt="DockerHub Valheim" src="https://img.shields.io/badge/DockerHub-Valheim-blue?style=for-the-badge">
</a>
<a href="https://hub.docker.com/r/mbround18/valheim-odin">
  <img alt="DockerHub Odin" src="https://img.shields.io/badge/DockerHub-Odin-blue?style=for-the-badge">
</a>

#### GitHub Container Registry

<a href="https://github.com/users/mbround18/packages/container/package/valheim">
  <img alt="GHCR Valheim" src="https://img.shields.io/badge/GHCR-Valheim-blue?style=for-the-badge">
</a>
<a href="https://github.com/users/mbround18/packages/container/package/valheim-odin">
  <img alt="GHCR Odin" src="https://img.shields.io/badge/GHCR-Odin-blue?style=for-the-badge">
</a>

### Environment Variables

> See further down for advanced environment variables.

| Variable                        | Default                                | Required | Description                                                                                                                                                                                                                                                                                                                               |
| ------------------------------- | -------------------------------------- | -------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| PORT                            | `2456`                                 | TRUE     | Sets the port your server will listen on. The server uses `PORT` and `PORT + 1` over UDP (2456-2457 by default), so forward or publish both. With `ENABLE_CROSSPLAY=1` traffic goes through a relay and no port forwarding is needed. The port still tells apart several servers on one public IP.                                        |
| APPID                           | `896660`                               | FALSE    | Steam App ID exported for server startup compatibility. Override only if you know exactly why you need to.                                                                                                                                                                                                                                |
| NAME                            | `Valheim Docker`                       | TRUE     | The name of your server! Make it fun and unique!                                                                                                                                                                                                                                                                                          |
| WORLD                           | `Dedicated`                            | TRUE     | This is used to generate the name of your world.                                                                                                                                                                                                                                                                                          |
| PUBLIC                          | `1`                                    | FALSE    | Sets whether or not your server is public on the server list.                                                                                                                                                                                                                                                                             |
| PASSWORD                        | `<please set me>`                      | TRUE     | Set this to something unique!                                                                                                                                                                                                                                                                                                             |
| ALLOW_BLANK_PASSWORD            | `false`                                | FALSE    | Set to `true` to skip the public server empty password check for modded servers. `TYPE=Vanilla` still requires a password and will fail startup if `PASSWORD` is blank.                                                                                                                                                                   |
| ENABLE_CROSSPLAY                | `0`                                    | FALSE    | Enable crossplay support as of `Valheim Version >0.211.8`                                                                                                                                                                                                                                                                                 |
| TYPE                            | `Vanilla`                              | FALSE    | This can be set to `Vanilla`, `BepInEx`, or `ValheimPlus`                                                                                                                                                                                                                                                                                 |
| PRESET                          | ``                                     | FALSE    | Normal, Casual, Easy, Hard, Hardcore, Immersive, Hammer                                                                                                                                                                                                                                                                                   |
| MODIFIERS                       | ``                                     | FALSE    | Comma-separated array of modifiers. EX: `combat=easy,raids=muchmore`                                                                                                                                                                                                                                                                      |
| SET_KEY                         | ``                                     | FALSE    | Can be any of the following: nobuildcost, playerevents, passivemobs, nomap                                                                                                                                                                                                                                                                |
| MODS                            | `<nothing>`                            | FALSE    | This is an array of mods separated by comma and a new line. [Examples](./tutorials/getting_started_with_mods.md). Supported files are `zip`, `dll`, and `cfg`.                                                                                                                                                                            |
| MODS_CONTINUE_ON_FAILURE        | `false`                                | FALSE    | Set to `true` to install every mod that downloads successfully and only warn about the rest, instead of failing the whole run (and restarting the container) on the first error.                                                                                                                                                          |
| GALE_SYNC_CODE                  | `<nothing>`                            | FALSE    | A [Gale profile sync](./tutorials/gale_profile_sync.md) code. Installs the enabled mods of that profile at their exact versions, ahead of `MODS`. Needs `TYPE=BepInEx`.                                                                                                                                                                   |
| GALE_SYNC_CONFIGS               | `false`                                | FALSE    | Set to `true` to also copy the Gale profile's `BepInEx/config` files over the server's on every start.                                                                                                                                                                                                                                    |
| VALHEIM_PLUS_RELEASE            | `latest`                               | FALSE    | Which ValheimPlus release `TYPE=ValheimPlus` installs. Defaults to the newest one, pin it to a tag such as `0.10.1.2` to stay on a known version.                                                                                                                                                                                         |
| VALHEIM_PLUS_REPOSITORY         | `Grantapher/ValheimPlus`               | FALSE    | The GitHub repository `TYPE=ValheimPlus` pulls `ValheimPlus.dll` from. Change it to run a different fork.                                                                                                                                                                                                                                 |
| VALHEIM_PLUS_DOWNLOAD_URL       | `<derived>`                            | FALSE    | A full URL to a `ValheimPlus.dll`, used verbatim. Overrides both settings above.                                                                                                                                                                                                                                                          |
| MODS_REPOSITORY                 | `thunderstore`                         | FALSE    | Default repository for unprefixed `MODS` dependency strings: `thunderstore` (or `ts`) or `hexium` (or `hex`). Individual entries can override it with a `ts:` or `hex:` prefix. [Details](./tutorials/mod_repositories.md).                                                                                                               |
| HEXIUM_TOKEN                    | `<nothing>`                            | FALSE    | Optional Hexium API token (`hexium_...`). Sent as `Authorization: Bearer` to `hexium.gg` and its subdomains only. Not needed to install mods.                                                                                                                                                                                             |
| HEXIUM_BASE_URL                 | `https://hexium.gg`                    | FALSE    | Base URL used for Hexium API lookups. Override to point at a mirror, or at a local server for testing. Credentials are only attached to `hexium.gg` and its subdomains.                                                                                                                                                                   |
| THUNDERSTORE_TOKEN              | `<nothing>`                            | FALSE    | Thunderstore service account API token (`tss_...`). [How to create one](./tutorials/thunderstore_token.md). Sent as `Authorization: Bearer` to `thunderstore.io` and its subdomains. Note that mod listing, version resolution and downloads are public endpoints, so a token is optional and does **not** exempt you from rate limiting. |
| THUNDERSTORE_BASE_URL           | `https://thunderstore.io`              | FALSE    | Base URL used for Thunderstore API lookups and download URLs. Override to point at a mirror, or at a local server for testing. Note that credentials are only attached to `thunderstore.io` and its subdomains.                                                                                                                           |
| THUNDERSTORE_USERNAME           | `<nothing>`                            | FALSE    | Legacy, non-functional. Thunderstore ignores HTTP Basic auth (it answers as an anonymous user rather than rejecting it), so this pair has no effect. Use `THUNDERSTORE_TOKEN` instead. Kept only for backwards compatibility.                                                                                                             |
| THUNDERSTORE_PASSWORD           | `<nothing>`                            | FALSE    | Legacy, non-functional. See `THUNDERSTORE_USERNAME`.                                                                                                                                                                                                                                                                                      |
| CONCURRENT_DOWNLOADS_ENABLED    | `true`                                 | FALSE    | Set to `false` to download mods one at a time (and skip chunked range downloads). Helps when Thunderstore/Cloudflare rate limits (HTTP 429) the burst of parallel requests.                                                                                                                                                               |
| MAX_CONCURRENT_DOWNLOADS        | `4`                                    | FALSE    | Total requests in flight at once, shared across mod downloads **and** the range chunks a single download splits into. Ignored when concurrency is disabled.                                                                                                                                                                               |
| DOWNLOAD_RETRY_ATTEMPTS         | `5`                                    | FALSE    | Attempts per mod request before giving up. Rate limited responses honor the `Retry-After` header and otherwise back off exponentially (capped at 60s).                                                                                                                                                                                    |
| DOWNLOAD_STAGGER_MS             | `250`                                  | FALSE    | Milliseconds between the start of each concurrent download, so requests are spaced instead of all opening at once. Set to `0` to disable.                                                                                                                                                                                                 |
| DOWNLOAD_POOL_MAX_IDLE_PER_HOST | `8`                                    | FALSE    | Idle keep-alive connections the HTTP pool retains per host for reuse.                                                                                                                                                                                                                                                                     |
| DOWNLOAD_POOL_IDLE_TIMEOUT_SECS | `90`                                   | FALSE    | How long an idle pooled connection is kept before being dropped.                                                                                                                                                                                                                                                                          |
| DOWNLOAD_REQUEST_TIMEOUT_SECS   | `300`                                  | FALSE    | Whole-request timeout for mod downloads. Raise for very large archives on slow links.                                                                                                                                                                                                                                                     |
| DOWNLOAD_CONNECT_TIMEOUT_SECS   | `15`                                   | FALSE    | TCP/TLS connect timeout.                                                                                                                                                                                                                                                                                                                  |
| WEBHOOK_URL                     | `<nothing>`                            | FALSE    | Set this to send status notifications to your webhook or Discord endpoint. [How to create a Discord webhook URL](https://help.dashe.io/en/articles/2521940-how-to-create-a-discord-webhook-url)                                                                                                                                           |
| WEBHOOK_INCLUDE_PUBLIC_IP       | `0`                                    | FALSE    | Optionally include your server's public IP in webhook notifications, useful if not using a static IP address. NOTE: If your server is behind a NAT using PAT with more than one external IP address (very unlikely on a home network), this could be inaccurate if your NAT doesn't maintain your server to a single external IP.         |
| WEBHOOK_SUPPRESS_NOTIFICATIONS  | `0`                                    | FALSE    | Set to `1` to send Discord notifications silently (adds Discord's `SUPPRESS_NOTIFICATIONS` flag, `4096`). Messages still post to the channel but do not ping members. Discord webhooks only; see [webhooks.md](./webhooks.md).                                                                                                            |
| WEBHOOK_JOIN_URL                | `<nothing>`                            | FALSE    | An `https://` URL to place behind a **Join Server** button on successful start notifications. Blank disables the button. Discord rejects `steam://`, so point this at a redirect such as a reverse-proxied Huginn `/connect/remote`; see [webhooks.md](./webhooks.md).                                                                    |
| JOIN_CODE_NOTIFICATION          | `0`                                    | FALSE    | Set to `1` to send a webhook when Odin detects a PlayFab/crossplay join code in logs. Emits `event_type.name=JoinCode`, `event_type.status=Triggered`, and the code in `event_message`.                                                                                                                                                   |
| PLAYER_EVENT_NOTIFICATIONS      | `0`                                    | FALSE    | Optional, if you have a webhook url supplied and turn this to one. It will post when a player joins/leaves the server.                                                                                                                                                                                                                    |
| UPDATE_ON_STARTUP               | `1`                                    | FALSE    | Tries to update the server when the container starts.                                                                                                                                                                                                                                                                                     |
| FORCE_INSTALL                   | `0`                                    | FALSE    | Set to `1` to run a full `odin install` on every start, even when the server is already installed, and to reinstall the BepInEx framework for modded types. Existing BepInEx config files are kept.                                                                                                                                       |
| ADDITIONAL_STEAMCMD_ARGS        | ``                                     | FALSE    | Sets optional arguments for install                                                                                                                                                                                                                                                                                                       |
| STEAMCMD_RETRY_ATTEMPTS         | `3`                                    | FALSE    | Number of retry attempts for SteamCMD commands (install/app_info).                                                                                                                                                                                                                                                                        |
| STEAMCMD_RETRY_BASE_DELAY_SECS  | `5`                                    | FALSE    | Base delay in seconds for exponential backoff between SteamCMD retries.                                                                                                                                                                                                                                                                   |
| STEAMCMD_64BIT                  | `0`                                    | FALSE    | Set to `1` to run SteamCMD as a 64-bit program (`linux64/steamcmd`), needed under runtimes without 32-bit support such as gVisor (`runsc`) and Kata Containers. The image must be built with `STEAMCMD_64BIT_BINARIES=1` (published images are); the container exits at startup if the 64-bit binary is missing.                          |
| BETA_BRANCH                     | `public-test`                          | FALSE    | Sets the beta branch for the server.                                                                                                                                                                                                                                                                                                      |
| BETA_BRANCH_PASSWORD            | `yesimadebackups`                      | FALSE    | Sets the password for the beta branch.                                                                                                                                                                                                                                                                                                    |
| USE_PUBLIC_BETA                 | `0`                                    | FALSE    | Set to `1` to enable the configured beta branch for install/update flows.                                                                                                                                                                                                                                                                 |
| VALIDATE_ON_INSTALL             | `1`                                    | FALSE    | Set to `0` to skip SteamCMD `validate` during install/update.                                                                                                                                                                                                                                                                             |
| CLEAN_INSTALL                   | `0`                                    | FALSE    | Set to `1` to clear install contents before install (ignored for live dir when `STAGED_UPDATES=1`).                                                                                                                                                                                                                                       |
| CLEAR_STEAM_CACHE_ON_INSTALL    | `1`                                    | FALSE    | Set to `0` to skip pre-install Steam cache cleanup.                                                                                                                                                                                                                                                                                       |
| STEAMCMD_RESET_ON_FAILURE       | `1`                                    | FALSE    | Set to `0` to stop Odin clearing SteamCMD's download state and retrying once after a failed app update (the `state is 0x6 after update job` loop).                                                                                                                                                                                        |
| SERVER_EXTRA_LAUNCH_ARGS        | ``                                     | FALSE    | Additional launch args appended to the Valheim server command.                                                                                                                                                                                                                                                                            |
| ADDITIONAL_SERVER_ARGS          | ``                                     | FALSE    | Legacy/compat additional launch args appended after `SERVER_EXTRA_LAUNCH_ARGS`.                                                                                                                                                                                                                                                           |
| STAGED_UPDATES                  | `0`                                    | FALSE    | Set to `1` to install updates into a staging directory first and only promote to live after validation.                                                                                                                                                                                                                                   |
| STAGED_INSTALL_DIR              | `/home/steam/.staging/valheim-pending` | FALSE    | Override the staging installation directory used when `STAGED_UPDATES=1`.                                                                                                                                                                                                                                                                 |

#### Container Env Variables

| Variable | Default               | Required | Description                                                                                                                                                   |
| -------- | --------------------- | -------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| TZ       | `America/Los_Angeles` | FALSE    | Sets the timezone your container uses for timestamps and scheduled jobs. [Valid timezone list](https://en.wikipedia.org/wiki/List_of_tz_database_time_zones). |

#### Auto Update

| Variable                       | Default     | Required | Description                                                                                                                                                                                                                                                                     |
| ------------------------------ | ----------- | -------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| AUTO_UPDATE                    | `0`         | FALSE    | Set to `1` if you want your container to auto update! This means at the times indicated by `AUTO_UPDATE_SCHEDULE` it will check for server updates. If there is an update then the server will be shut down, updated, and brought back online if the server was running before. |
| AUTO_UPDATE_SCHEDULE           | `0 1 * * *` | FALSE    | This works in conjunction with `AUTO_UPDATE` and sets the schedule for Odin's built-in auto-update job. [Cron expression helper](https://crontab.guru/#0_1____)                                                                                                                 |
| AUTO_UPDATE_PAUSE_WITH_PLAYERS | `0`         | FALSE    | Does not process an update for the server if there are players online.                                                                                                                                                                                                          |

#### Auto Backup

| Variable                          | Default        | Required | Description                                                                                                                                           |
| --------------------------------- | -------------- | -------- | ----------------------------------------------------------------------------------------------------------------------------------------------------- |
| AUTO_BACKUP                       | `0`            | FALSE    | Set to `1` to enable auto backups. Backups are stored under `/home/steam/backups` which means you will have to add a volume mount for this directory. |
| AUTO_BACKUP_SCHEDULE              | `*/15 * * * *` | FALSE    | Sets how frequently backups run via Odin's built-in scheduler. [Cron expression helper](https://crontab.guru/#0_1____).                               |
| AUTO_BACKUP_NICE_LEVEL            | `NOT SET`      | FALSE    | [Do NOT set this variable unless you are following this guide here](https://github.com/mbround18/valheim-docker/discussions/532)                      |
| AUTO_BACKUP_REMOVE_OLD            | `1`            | FALSE    | Set to `0` to keep all backups or manually manage them.                                                                                               |
| AUTO_BACKUP_DAYS_TO_LIVE          | `3`            | FALSE    | Number of days to keep backups. Backups are compressed and generally small, but adjust this value to fit your storage limits.                         |
| AUTO_BACKUP_ON_UPDATE             | `0`            | FALSE    | Create a backup on right before updating and starting your server.                                                                                    |
| AUTO_BACKUP_ON_SHUTDOWN           | `0`            | FALSE    | Create a backup on shutdown.                                                                                                                          |
| AUTO_BACKUP_PAUSE_WITH_NO_PLAYERS | `0`            | FALSE    | Will skip creating a backup if there are no players. `PUBLIC` must be set to `1` for this to work!                                                    |

#### Scheduled Restarts

Scheduled restarts allow the operator to trigger restarts using Odin's built-in scheduler

| Variable                   | Default     | Required | Description                                                                     |
| -------------------------- | ----------- | -------- | ------------------------------------------------------------------------------- |
| SCHEDULED_RESTART          | `0`         | FALSE    | Allows you to enable scheduled restarts                                         |
| SCHEDULED_RESTART_SCHEDULE | `0 2 * * *` | FALSE    | Defaults to everyday at 2 am but can be configured with a valid cron expression |

#### Scheduler State

`odin jobs` persists runtime state at `ODIN_SCHEDULER_STATE_FILE` if set, otherwise `${GAME_LOCATION}/logs/jobs_state.json`.
This state is included in `odin status --json` and Huginn `/status` as `scheduler_state`.

#### Migration Note (Cron Removed)

System cron is no longer used inside the container.
If you previously relied on container cron files, keep using the same `AUTO_*_SCHEDULE` and `SCHEDULED_RESTART_SCHEDULE` variables; they now run through Odin's built-in scheduler.

<a id="security-migration-to-rootless-design"></a>

### 🛡️ Security: Migration to Rootless Design

To follow security best practices, this image has been moved to a **rootless design**. This means the container no longer runs as root by default. While this is a big win for security, it might require a quick tweak to your configuration to handle volume permissions correctly.

For the most reliable experience, we recommend explicitly setting the **user directive** to match your host user (usually `1000:1000`). Here is how to implement that across different platforms:

| Platform           | Implementation                                     |
| :----------------- | :------------------------------------------------- |
| **Docker Compose** | Add `user: "1000:1000"` to your service            |
| **Docker Run**     | Use the `--user 1000:1000` flag                    |
| **Kubernetes**     | Define `runAsUser: 1000` in your `securityContext` |

> **Quick Tip:** If you aren't sure what your IDs are, run `id -u` and `id -g` on your host machine to find the correct numbers to use!

For a complete walkthrough, see [Rootless Design Guide](./tutorials/rootless_design.md).

## Docker Compose

> This image uses version 3+ for all of its compose examples.
> Please use Docker engine >=20 or make adjustments accordingly.

### Simple

> This is a basic example of a Docker Compose file. You can apply any of the variables above to the `environment` section below but be sure to follow each variable's description notes!

```yaml
services:
  valheim:
    image: mbround18/valheim:3
    user: "1000:1000"
    stop_signal: SIGINT
    ports:
      - "2456:2456/udp"
      - "2457:2457/udp"
    environment:
      PORT: 2456
      NAME: "Created With Valheim Docker"
      WORLD: "Dedicated"
      PASSWORD: "Banana Phone"
      TZ: "America/Chicago"
      PUBLIC: 1
    volumes:
      - ./valheim/saves:/home/steam/.config/unity3d/IronGate/Valheim
      - ./valheim/server:/home/steam/valheim
```

### Everything but the Kitchen Sink

```yaml
services:
  valheim:
    image: mbround18/valheim:3
    user: "1000:1000"
    stop_signal: SIGINT
    ports:
      - "2456:2456/udp"
      - "2457:2457/udp"
    environment:
      PORT: 2456
      NAME: "Created With Valheim Docker"
      WORLD: "Dedicated"
      PASSWORD: "Strong! Password @ Here"
      TZ: "America/Chicago"
      PUBLIC: 1
      AUTO_UPDATE: 1
      AUTO_UPDATE_SCHEDULE: "0 1 * * *"
      AUTO_BACKUP: 1
      AUTO_BACKUP_SCHEDULE: "*/15 * * * *"
      AUTO_BACKUP_REMOVE_OLD: 1
      AUTO_BACKUP_DAYS_TO_LIVE: 3
      AUTO_BACKUP_ON_UPDATE: 1
      AUTO_BACKUP_ON_SHUTDOWN: 1
      WEBHOOK_URL: "https://discord.com/api/webhooks/IM_A_SNOWFLAKE/AND_I_AM_A_SECRET"
      WEBHOOK_INCLUDE_PUBLIC_IP: 1
      UPDATE_ON_STARTUP: 0
    volumes:
      - ./valheim/saves:/home/steam/.config/unity3d/IronGate/Valheim
      - ./valheim/server:/home/steam/valheim
      - ./valheim/backups:/home/steam/backups
```

## Bundled Tools

### [Odin]

This repo includes a CLI tool called [Odin] for managing the server inside the container.

[View advanced Odin environment variables](../src/odin/README.md)

### [Huginn] HTTP Server

| Variable                   | Default              | Required | Description                                                                                                                                                                        |
| -------------------------- | -------------------- | -------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| ADDRESS                    | `127.0.0.1:(PORT+1)` | FALSE    | Query address Huginn uses for server info. If unset, it defaults to loopback query port (`PORT+1`, usually `2457`). Set this if Huginn should query a different interface or host. |
| HTTP_PORT                  | `3000`               | FALSE    | HTTP port Huginn listens on. Huginn binds to `0.0.0.0` and logs `127.0.0.1` links for local convenience.                                                                           |
| HUGINN_INFO_CACHE_TTL_SECS | `2`                  | FALSE    | Status cache TTL in seconds for A2S-backed responses (`/status`, `/health`, `/readiness`, `/players`). Lower values increase freshness but also query load.                        |
| CONNECT_REMOTE_HOST        | `<unset>`            | FALSE    | Optional host/IP override for `/connect/remote`. If unset, Huginn falls back to `PUBLIC_ADDRESS`, then `ADDRESS`, then Odin public IP resolution.                                  |
| CONNECT_STEAM_APP_ID       | `892970`             | FALSE    | Steam app id used for connect deeplink generation (`steam://run/<APP_ID>//+connect%20HOST:PORT`).                                                                                  |

- `/metrics` provides Prometheus metrics, listed in [metrics.md](./metrics.md).
- `/status` provides a more traditional status page.
- `/connect/local` redirects to `steam://run/892970//+connect%20127.0.0.1:PORT` (or returns JSON for browser CORS fetch clients).
- `/connect/remote` redirects to `steam://run/892970//+connect%20<public host>:PORT` (or returns JSON for browser CORS fetch clients).
- `/health` provides health status (200 when online, 503 when offline).
- `/readiness` provides Kubernetes-style readiness.
- `/liveness` provides Kubernetes-style liveness.
- `/mods` provides installed mod metadata.
- `/players` provides player counts and names when available.
- `/metadata` provides safe Odin/Huginn runtime metadata.
- `/openapi.json` provides API spec.
- `/docs` provides Swagger UI.

> Note on `ADDRESS`: This can be set to `127.0.0.1:<your query port>` or `<your public IP>:<your query port>` but does not have to be set. If it is set, it will prevent Odin from reaching out to AWS IP service to ask for your public IP address. Keep in mind, your query port is +1 of what you set in the `PORT` env variable for your Valheim server.
>
> Another note: Player counts and version come from a Steam query, which only answers when your server is public (`PUBLIC=1`) and crossplay is off. Otherwise Huginn works the status out locally: `state` in `/status` and `/health` is `starting` while the process boots, `listening` once the query port opens and the world is loading, and `online` once the server accepts players (the game port opens, or for crossplay, the log reports the session registered with a join code). In that mode players are counted from the server log and version shows as unknown.

## Feature Information

### [BepInEx Support](./bepinex.md)

As of [March 2021](./bepinex.md), the TYPE variable can be used to automatically install BepInEx. For details, see [Getting started with mods](./tutorials/getting_started_with_mods.md).

### [Metrics](./metrics.md)

Huginn exposes Prometheus metrics for the server, the players online and the host: [metrics reference](./metrics.md).

### [Webhook Support](./webhooks.md)

This repo can automatically send notifications to Discord via the WEBHOOK_URL variable.
Only use the documentation link below if you want advanced settings!

[View webhook support documentation](./webhooks.md)

## Guides

### [Rootless Design Guide](./tutorials/rootless_design.md)

This guide covers the rootless model, host permission expectations, and migration steps from older setups.

[View the rootless design guide](./tutorials/rootless_design.md)

### [How to Transfer Files](./tutorials/how_to_transfer_files.md)

This guide covers a recommended path for transferring files between hosts, including world data, BepInEx configs, and backups.

[View the file transfer tutorial](./tutorials/how_to_transfer_files.md)

### How to Access Your Container in Docker

```bash
docker exec -it $CONTAINER_NAME gosu steam bash
```

### How to Restore a Backup

[See the guide for restoring a backup](./tutorials/how_to_restore.md)

## Additional Information

### Discord Release Notifications

If you want release notifications in your Discord server:

<a href="https://discord.gg/3kTNUZz276">
  <img src="https://img.shields.io/badge/Discord-Release%20Notifications-blue?label=Docker&style=for-the-badge" alt="Discord Banner">
</a>

**Note**: This Discord is only for release notifications; chat permissions are disabled.
[Any support for this repository must take place on the Discussions.](https://github.com/mbround18/valheim-docker/discussions)

### Versions

- 3.x.x (Stable): LTS, minor fixes
- 2.x.x (Stable): Mod support and cleaned up the code base.
- 1.4.x (Stable): Webhook for Discord upgrade.
- 1.3.x (Stable): Health of codebase improvements.
- 1.2.0 (Stable): Added additional stop features and SIG for stopping.
- 1.1.1 (Stable): Patch to fix arguments.
- 1.1.0 (Unstable): Cleaned up image and made it faster.
- 1.0.0 (Stable): It works!

[//]: <> "Links below"
[Odin]: ../src/odin/README.md
[Huginn]: ../src/huginn/README.md
[Valheim]: https://www.valheimgame.com/

## External Guides

- [Hosting with Dokku? Check out this guide!](https://tkte.ch/articles/2023/03/03/Valheim.html)
- [Hosting Valheim on Rocket Pi X](https://ikarus.sg/valheim-server-rock-pi-x/)
- [Valheim on AWS](https://aws.amazon.com/getting-started/hands-on/valheim-on-aws/)
- [How to host a dedicated Valheim server on Amazon Lightsail](https://updateloop.dev/dedicated-valheim-lightsail/)
- [Experience With Valheim Game Hosting With Docker](https://norton-setup.support/games/experience-with-valheim-game-hosting-with-docker/)
- [AWS Cloudformation template using Elastic Container Service with a Spot Instance for cost savings](https://github.com/apeabody/Valheim-AWS-ECS-Spot)
