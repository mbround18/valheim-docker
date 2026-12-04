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

If your uid is not `1000`, run the container as that uid in the steam group, with
`user: "<uid>:1000"` (for example `user: "1001:1000"`), and make sure your mounted volume
directories are writable by that uid or by gid `1000`. The entrypoint gives a uid that
has no account in the image a passwd entry through `libnss_wrapper`, so the server starts
without a custom `/etc/passwd` bind mount. Keep the group at `1000`: the image's own
Steam files are writable by that group, not by everyone.

If you prefer multiple host users to share access to the volumes, see [Group File System Access](./group_file_system_access.md).

## What Happens When a Volume Is Not Writable

Odin refuses to start when the game or Steam directories are not writable
(`Preflight write check failed`) and, since the save directory is checked too, when
`worlds_local/<world>` is not writable (`Save directory is not writable`). The second check
matters: the Valheim server itself keeps running when it cannot save, logging
`Error saving world!` on every save interval while the world on disk (and every backup taken
from it) stays stale. Fix the ownership of the mounted volumes rather than working around the
check.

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

> **Any non-root uid works in group `1000`.** Run as `user: "<uid>:1000"` (or
> `runAsUser: <uid>` with `runAsGroup: 1000`); the entrypoint synthesizes the passwd entry
> the Valheim server needs. A group other than `1000` cannot update SteamCMD inside the
> image. Running as root keeps volumes owned by `1000:1000` unless `PUID`/`PGID` say
> otherwise.
