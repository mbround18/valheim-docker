# Rootless Design Guide

This project uses a rootless container design to reduce security risk. The container does not run as root by default, and you should set an explicit user so mounted volumes have correct ownership.

## Why Rootless Matters

- Reduces the blast radius if a process is compromised
- Avoids writing files as `root` on the host
- Aligns with container security best practices

## Recommended Configuration

Use your host user/group IDs (most commonly `1000:1000`).

### Docker Compose

```yaml
services:
  valheim:
    image: mbround18/valheim:3
    user: "1000:1000"
```

### Docker Run

```bash
docker run --user 1000:1000 mbround18/valheim:3
```

### Kubernetes

```yaml
securityContext:
  runAsUser: 1000
```

## Find Your IDs

Run these commands on your host:

```bash
id -u
id -g
```

Any uid:gid works, for example `user: "1002:1001"`. Make sure your mounted volume
directories are writable by it. At startup the entrypoint gives a uid that has no account
in the image a passwd entry through `libnss_wrapper`, so the server starts without a
custom `/etc/passwd` bind mount. It also copies the image's Steam state into
`/home/steam` for that uid, so SteamCMD can update itself without sharing a group with
the image.

If you prefer multiple host users to share access to the volumes, see [Group File System Access](./group_file_system_access.md).

## What Happens When a Volume Is Not Writable

Odin refuses to start when the game or Steam directories are not writable
(`Preflight write check failed`) and, since the save directory is checked too, when
`worlds_local/<world>` is not writable (`Save directory is not writable`). The second check
matters: the Valheim server itself keeps running when it cannot save, logging
`Error saving world!` on every save interval while the world on disk (and every backup taken
from it) stays stale. Fix the ownership of the mounted volumes rather than working around the
check.

The error names the uid:gid the container runs as, so the fix is a `chown -R` of that
volume to those ids, or running as the volume's owner.

## Read-Only Root Filesystem

With `readOnlyRootFilesystem: true` (Kubernetes) or `read_only: true` (Compose), the
container cannot copy its Steam state into `/home/steam`. Give it writable mounts for the
paths it writes, and it seeds the empty `.steam` and `.local` mounts at startup:

| Path                                           | Holds                    | Mount                 |
| ---------------------------------------------- | ------------------------ | --------------------- |
| `/home/steam/valheim`                          | the game install         | volume                |
| `/home/steam/.config/unity3d/IronGate/Valheim` | worlds                   | volume                |
| `/home/steam/backups`                          | backups                  | volume                |
| `/home/steam/.steam`, `/home/steam/.local`     | SteamCMD and its updates | `tmpfs` or `emptyDir` |
| `/tmp`                                         | passwd entry, temp files | `tmpfs` or `emptyDir` |
| `/home/steam/.staging`                         | staged updates           | volume or `emptyDir`  |

```yaml
services:
  valheim:
    image: mbround18/valheim:3
    user: "1000:1000"
    read_only: true
    tmpfs:
      - /tmp
      - /home/steam/.steam:exec,uid=1000,gid=1000
      - /home/steam/.local:exec,uid=1000,gid=1000
    volumes:
      - ./valheim/server:/home/steam/valheim
      - ./valheim/saves:/home/steam/.config/unity3d/IronGate/Valheim
      - ./valheim/backups:/home/steam/backups
```

Set the tmpfs `uid`/`gid` to the ids the container runs as, and keep `exec` on `.steam` and
`.local`: Docker mounts a tmpfs `noexec` by default, and SteamCMD runs from there. In
Kubernetes, an `emptyDir` with `fsGroup` set does the same. Do not mount over `/home/steam`
itself: the scripts and the Steam template live there.

`/home/steam/.staging` is only needed with `STAGED_UPDATES=1`. An image built with
`STEAMCMD_64BIT_BINARIES=1` may also carry `Steam` and `steamcmd` in its template; mount
those under `/home/steam` the same way as `.steam` and `.local`. A mount that is not empty
(an ext4 volume's `lost+found`, or a copy cut short) gets only the missing files, and
existing ones are kept.

## Migration Checklist

1. Stop the running container.
2. Update your compose/run config with explicit `user`.
3. Ensure volume paths are owned by that user/group.
4. Start the container again.

Example permission fix:

```bash
sudo chown -R 1000:1000 ./valheim
```

Adjust `1000:1000` and paths to match your environment.

## Upgrading From Images Where `steam` Was uid 111

Older images created the `steam` user as uid `111`, so the documented `user: "1000:1000"`
could not write the image's own home directory and startup failed with
`Preflight write check failed`. `steam` is now uid `1000`, matching the examples above.
What that means for an existing server:

| Your setup                                        | What to do                                                                                                                                                                  |
| ------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| No `user:` set                                    | Nothing. On first start the container re-owns its volumes as `1000:1000`, so host files owned by uid `111` become owned by uid `1000`.                                      |
| `user: "1000:1000"` or `runAsUser: 1000`          | This now works as documented. If you had chowned your volumes to `111`, chown them to `1000` once (below).                                                                  |
| `user: "111:1000"` or `runAsUser: 111`            | Keeps working: the image keeps a `steam-legacy` account on uid `111` in group `1000`. Move to `1000:1000` when convenient: stop the server, chown (below), switch the user. |
| Kubernetes with `allowPrivilegeEscalation: false` | The container cannot re-own volumes by itself. Set `fsGroup: 1000` in the pod `securityContext`, or chown the volume once (below).                                          |

```bash
sudo chown -R 1000:1000 ./valheim ./saves ./backups
```

> **Any non-root uid:gid works.** Run as `user: "<uid>:<gid>"` (or `runAsUser` and
> `runAsGroup`) and make the volumes writable by it. Running as root keeps volumes owned
> by `1000:1000` unless `PUID`/`PGID` say otherwise.
