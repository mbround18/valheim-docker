# v3.8.1 (Sat Sep 12 2026)

#### 🐛 Bug Fix

- fix(huginn): report memory and swap in bytes (from @ksc98) + a regression test [#1517](https://github.com/mbround18/valheim-docker/pull/1517) ([@ksc98](https://github.com/ksc98) [@mbround18](https://github.com/mbround18))
- Huginn: report memory and swap in bytes (values were 1024× too large) [#1514](https://github.com/mbround18/valheim-docker/pull/1514) ([@ksc98](https://github.com/ksc98))

#### Authors: 2

- kyle ([@ksc98](https://github.com/ksc98))
- Michael ([@mbround18](https://github.com/mbround18))

---

# v3.8.0 (Thu Sep 10 2026)

#### 🚀 Enhancement

- Rootless uid 1000, SteamCMD app-info retry and Huginn player presence (from @ksc98) + follow-ups and container tests [#1512](https://github.com/mbround18/valheim-docker/pull/1512) ([@ksc98](https://github.com/ksc98) [@mbround18](https://github.com/mbround18))

#### 🐛 Bug Fix

- feat(mods): support Hexium as a mod repository [#1511](https://github.com/mbround18/valheim-docker/pull/1511) ([@mbround18](https://github.com/mbround18) [@kodiakhq[bot]](https://github.com/kodiakhq[bot]))
- Merge branch 'pr-1509' into ksc98-local [#1509](https://github.com/mbround18/valheim-docker/pull/1509) ([@mbround18](https://github.com/mbround18))
- Merge branch 'pr-1508' into ksc98-local [#1508](https://github.com/mbround18/valheim-docker/pull/1508) ([@mbround18](https://github.com/mbround18))
- Merge branch 'pr-1507' into ksc98-local [#1507](https://github.com/mbround18/valheim-docker/pull/1507) ([@mbround18](https://github.com/mbround18))

#### Authors: 3

- [@kodiakhq[bot]](https://github.com/kodiakhq[bot])
- kyle ([@ksc98](https://github.com/ksc98))
- Michael ([@mbround18](https://github.com/mbround18))

---

# v3.7.2 (Wed Sep 09 2026)

#### 🐛 Bug Fix

- feat(webhooks): silent Discord notifications, Join Server button, JSON escaping fix [#1506](https://github.com/mbround18/valheim-docker/pull/1506) ([@mbround18](https://github.com/mbround18) [@kodiakhq[bot]](https://github.com/kodiakhq[bot]))

#### Authors: 2

- [@kodiakhq[bot]](https://github.com/kodiakhq[bot])
- Michael ([@mbround18](https://github.com/mbround18))

---

# v3.7.1 (Wed Sep 09 2026)

#### 🐛 Bug Fix

- fix: recover from stuck SteamCMD updates and repair the memory check [#1505](https://github.com/mbround18/valheim-docker/pull/1505) ([@mbround18](https://github.com/mbround18))
- Update Rust crate reqwest to v0.13.5 [#1501](https://github.com/mbround18/valheim-docker/pull/1501) ([@renovate[bot]](https://github.com/renovate[bot]))

#### 📝 Documentation

- docs: fix relative links broken by the README move [#1500](https://github.com/mbround18/valheim-docker/pull/1500) ([@mbround18](https://github.com/mbround18))

#### Authors: 2

- [@renovate[bot]](https://github.com/renovate[bot])
- Michael ([@mbround18](https://github.com/mbround18))

---

# v3.7.0 (Tue Sep 08 2026)

#### 🚀 Enhancement

- feat(mods): make Thunderstore downloads rate-limit aware [#1499](https://github.com/mbround18/valheim-docker/pull/1499) ([@skint007](https://github.com/skint007) [@mbround18](https://github.com/mbround18))

#### 🐛 Bug Fix

- Update actions-rust-lang/setup-rust-toolchain action to v2 [#1497](https://github.com/mbround18/valheim-docker/pull/1497) ([@renovate[bot]](https://github.com/renovate[bot]) [@kodiakhq[bot]](https://github.com/kodiakhq[bot]))
- Update Rust crate serde_with to v3.23.0 [#1496](https://github.com/mbround18/valheim-docker/pull/1496) ([@renovate[bot]](https://github.com/renovate[bot]))
- Update Rust crate cached to v4 [#1495](https://github.com/mbround18/valheim-docker/pull/1495) ([@renovate[bot]](https://github.com/renovate[bot]))
- Update Rust crate cc to v1.4.5 [#1494](https://github.com/mbround18/valheim-docker/pull/1494) ([@renovate[bot]](https://github.com/renovate[bot]))
- Update Rust crate flate2 to v1.1.10 [#1493](https://github.com/mbround18/valheim-docker/pull/1493) ([@renovate[bot]](https://github.com/renovate[bot]))
- Update Rust crate cached to v3.1.1 [#1492](https://github.com/mbround18/valheim-docker/pull/1492) ([@renovate[bot]](https://github.com/renovate[bot]))
- Update Rust crate which to v8.0.6 [#1491](https://github.com/mbround18/valheim-docker/pull/1491) ([@renovate[bot]](https://github.com/renovate[bot]))
- Update Rust crate cached to v3.1.0 [#1490](https://github.com/mbround18/valheim-docker/pull/1490) ([@renovate[bot]](https://github.com/renovate[bot]))
- Update Rust crate serial_test to v4 [#1489](https://github.com/mbround18/valheim-docker/pull/1489) ([@renovate[bot]](https://github.com/renovate[bot]) [@kodiakhq[bot]](https://github.com/kodiakhq[bot]))
- Update Rust crate cached to v3 [#1488](https://github.com/mbround18/valheim-docker/pull/1488) ([@renovate[bot]](https://github.com/renovate[bot]))
- Update rust Docker tag to v1.98 [#1486](https://github.com/mbround18/valheim-docker/pull/1486) ([@renovate[bot]](https://github.com/renovate[bot]) [@kodiakhq[bot]](https://github.com/kodiakhq[bot]))
- Update actions/setup-node action to v7 [#1487](https://github.com/mbround18/valheim-docker/pull/1487) ([@renovate[bot]](https://github.com/renovate[bot]) [@kodiakhq[bot]](https://github.com/kodiakhq[bot]))
- Update actions/cache action to v6 [#1474](https://github.com/mbround18/valheim-docker/pull/1474) ([@renovate[bot]](https://github.com/renovate[bot]) [@kodiakhq[bot]](https://github.com/kodiakhq[bot]))
- feat: support Thunderstore Basic Auth for mod downloads [#1484](https://github.com/mbround18/valheim-docker/pull/1484) ([@mbround18](https://github.com/mbround18))
- chore: bump dependencies, fix flaky tests, clippy/fmt cleanup [#1483](https://github.com/mbround18/valheim-docker/pull/1483) ([@mbround18](https://github.com/mbround18))

#### Authors: 4

- [@kodiakhq[bot]](https://github.com/kodiakhq[bot])
- [@renovate[bot]](https://github.com/renovate[bot])
- [@skint007](https://github.com/skint007)
- Michael ([@mbround18](https://github.com/mbround18))

---

# v3.6.1 (Wed Jun 17 2026)

#### 🐛 Bug Fix

- fix/mod support [#1468](https://github.com/mbround18/valheim-docker/pull/1468) ([@mbround18](https://github.com/mbround18))
- Update Rust crate handlebars to v6.4.1 [#1453](https://github.com/mbround18/valheim-docker/pull/1453) ([@renovate[bot]](https://github.com/renovate[bot]) [@kodiakhq[bot]](https://github.com/kodiakhq[bot]))
- Update Rust crate sysinfo to v0.39.2 [#1454](https://github.com/mbround18/valheim-docker/pull/1454) ([@renovate[bot]](https://github.com/renovate[bot]))
- Update Rust crate nix to v0.31.3 [#1452](https://github.com/mbround18/valheim-docker/pull/1452) ([@renovate[bot]](https://github.com/renovate[bot]))
- Update Rust crate sysinfo to v0.39.1 [#1451](https://github.com/mbround18/valheim-docker/pull/1451) ([@renovate[bot]](https://github.com/renovate[bot]))
- Update Rust crate serde_with to v3.20.0 [#1450](https://github.com/mbround18/valheim-docker/pull/1450) ([@renovate[bot]](https://github.com/renovate[bot]))
- Update Rust crate tokio to v1.52.3 [#1447](https://github.com/mbround18/valheim-docker/pull/1447) ([@renovate[bot]](https://github.com/renovate[bot]))
- Update Rust crate cc to v1.2.62 [#1446](https://github.com/mbround18/valheim-docker/pull/1446) ([@renovate[bot]](https://github.com/renovate[bot]))
- Update Rust crate sysinfo to 0.39.0 [#1445](https://github.com/mbround18/valheim-docker/pull/1445) ([@renovate[bot]](https://github.com/renovate[bot]))
- Update Rust crate tokio to v1.52.2 [#1442](https://github.com/mbround18/valheim-docker/pull/1442) ([@renovate[bot]](https://github.com/renovate[bot]) [@kodiakhq[bot]](https://github.com/kodiakhq[bot]))
- Update Rust crate serde_with to v3.19.0 [#1441](https://github.com/mbround18/valheim-docker/pull/1441) ([@renovate[bot]](https://github.com/renovate[bot]))
- Update Rust crate warp to v0.4.3 [#1444](https://github.com/mbround18/valheim-docker/pull/1444) ([@renovate[bot]](https://github.com/renovate[bot]))
- docs: remove explicit docker compose version number [#1433](https://github.com/mbround18/valheim-docker/pull/1433) ([@jterrace](https://github.com/jterrace) [@kodiakhq[bot]](https://github.com/kodiakhq[bot]))
- Update Rust crate json-patch to v4.2.0 [#1440](https://github.com/mbround18/valheim-docker/pull/1440) ([@renovate[bot]](https://github.com/renovate[bot]))
- Update Rust crate reqwest to v0.13.3 [#1439](https://github.com/mbround18/valheim-docker/pull/1439) ([@renovate[bot]](https://github.com/renovate[bot]))
- Update Rust crate zip to v8.6.0 [#1438](https://github.com/mbround18/valheim-docker/pull/1438) ([@renovate[bot]](https://github.com/renovate[bot]))
- Update Rust crate cc to v1.2.61 [#1437](https://github.com/mbround18/valheim-docker/pull/1437) ([@renovate[bot]](https://github.com/renovate[bot]))
- Update rust Docker tag to v1.95 [#1434](https://github.com/mbround18/valheim-docker/pull/1434) ([@renovate[bot]](https://github.com/renovate[bot]))
- Update Rust crate tokio to v1.52.1 [#1432](https://github.com/mbround18/valheim-docker/pull/1432) ([@renovate[bot]](https://github.com/renovate[bot]))
- Update Rust crate tokio to v1.52.0 [#1430](https://github.com/mbround18/valheim-docker/pull/1430) ([@renovate[bot]](https://github.com/renovate[bot]) [@kodiakhq[bot]](https://github.com/kodiakhq[bot]))
- Update Rust crate clap to v4.6.1 [#1431](https://github.com/mbround18/valheim-docker/pull/1431) ([@renovate[bot]](https://github.com/renovate[bot]))
- Update Rust crate rand to v0.10.1 [SECURITY] [#1429](https://github.com/mbround18/valheim-docker/pull/1429) ([@renovate[bot]](https://github.com/renovate[bot]))
- Update Rust crate cc to v1.2.60 [#1426](https://github.com/mbround18/valheim-docker/pull/1426) ([@renovate[bot]](https://github.com/renovate[bot]))
- Update Rust crate tokio to v1.51.1 [#1425](https://github.com/mbround18/valheim-docker/pull/1425) ([@renovate[bot]](https://github.com/renovate[bot]))
- Update Rust crate zip to v8.5.1 [#1424](https://github.com/mbround18/valheim-docker/pull/1424) ([@renovate[bot]](https://github.com/renovate[bot]))
- Update Rust crate semver to v1.0.28 [#1423](https://github.com/mbround18/valheim-docker/pull/1423) ([@renovate[bot]](https://github.com/renovate[bot]))
- Update Rust crate cc to v1.2.59 [#1422](https://github.com/mbround18/valheim-docker/pull/1422) ([@renovate[bot]](https://github.com/renovate[bot]))
- Update Rust crate zip to v8.5.0 [#1420](https://github.com/mbround18/valheim-docker/pull/1420) ([@renovate[bot]](https://github.com/renovate[bot]))
- Update Rust crate tokio to v1.51.0 [#1421](https://github.com/mbround18/valheim-docker/pull/1421) ([@renovate[bot]](https://github.com/renovate[bot]))
- Update Rust crate zip to v8.4.0 [#1417](https://github.com/mbround18/valheim-docker/pull/1417) ([@renovate[bot]](https://github.com/renovate[bot]) [@kodiakhq[bot]](https://github.com/kodiakhq[bot]))
- Update Rust crate cc to v1.2.58 [#1419](https://github.com/mbround18/valheim-docker/pull/1419) ([@renovate[bot]](https://github.com/renovate[bot]))
- Update Rust crate cached to 0.59.0 [#1416](https://github.com/mbround18/valheim-docker/pull/1416) ([@renovate[bot]](https://github.com/renovate[bot]))
- Update Rust crate zip to v8.3.1 [#1415](https://github.com/mbround18/valheim-docker/pull/1415) ([@renovate[bot]](https://github.com/renovate[bot]))
- Update Rust crate tar to v0.4.45 [#1413](https://github.com/mbround18/valheim-docker/pull/1413) ([@renovate[bot]](https://github.com/renovate[bot]))
- Update Rust crate zip to v8.3.0 [#1412](https://github.com/mbround18/valheim-docker/pull/1412) ([@renovate[bot]](https://github.com/renovate[bot]))
- Update Rust crate serde_with to v3.18.0 [#1410](https://github.com/mbround18/valheim-docker/pull/1410) ([@renovate[bot]](https://github.com/renovate[bot]) [@kodiakhq[bot]](https://github.com/kodiakhq[bot]))
- Update Rust crate cc to v1.2.57 [#1409](https://github.com/mbround18/valheim-docker/pull/1409) ([@renovate[bot]](https://github.com/renovate[bot]))
- Update Rust crate tracing-subscriber to v0.3.23 [#1408](https://github.com/mbround18/valheim-docker/pull/1408) ([@renovate[bot]](https://github.com/renovate[bot]))
- Update Rust crate clap to v4.6.0 [#1407](https://github.com/mbround18/valheim-docker/pull/1407) ([@renovate[bot]](https://github.com/renovate[bot]))
- Update Rust crate clap to v4.5.61 [#1406](https://github.com/mbround18/valheim-docker/pull/1406) ([@renovate[bot]](https://github.com/renovate[bot]))
- Update Rust crate once_cell to v1.21.4 [#1405](https://github.com/mbround18/valheim-docker/pull/1405) ([@renovate[bot]](https://github.com/renovate[bot]))
- Update Rust crate cached to 0.58.0 [#1402](https://github.com/mbround18/valheim-docker/pull/1402) ([@renovate[bot]](https://github.com/renovate[bot]) [@kodiakhq[bot]](https://github.com/kodiakhq[bot]))
- Update Rust crate sysinfo to v0.38.4 [#1403](https://github.com/mbround18/valheim-docker/pull/1403) ([@renovate[bot]](https://github.com/renovate[bot]))
- Update Rust crate tempfile to v3.27.0 [#1404](https://github.com/mbround18/valheim-docker/pull/1404) ([@renovate[bot]](https://github.com/renovate[bot]))
- Update Rust crate cached to 0.57.0 [#1401](https://github.com/mbround18/valheim-docker/pull/1401) ([@renovate[bot]](https://github.com/renovate[bot]))
- Update Rust crate which to v8.0.2 [#1400](https://github.com/mbround18/valheim-docker/pull/1400) ([@renovate[bot]](https://github.com/renovate[bot]))
- Update Rust crate which to v8.0.1 [#1399](https://github.com/mbround18/valheim-docker/pull/1399) ([@renovate[bot]](https://github.com/renovate[bot]))
- Update docker/build-push-action action to v7 [#1397](https://github.com/mbround18/valheim-docker/pull/1397) ([@renovate[bot]](https://github.com/renovate[bot]))
- Update rust Docker tag to v1.94 [#1398](https://github.com/mbround18/valheim-docker/pull/1398) ([@renovate[bot]](https://github.com/renovate[bot]))
- Update docker/setup-buildx-action action to v4 [#1395](https://github.com/mbround18/valheim-docker/pull/1395) ([@renovate[bot]](https://github.com/renovate[bot]) [@kodiakhq[bot]](https://github.com/kodiakhq[bot]))
- Update crazy-max/ghaction-docker-meta action to v6 [#1396](https://github.com/mbround18/valheim-docker/pull/1396) ([@renovate[bot]](https://github.com/renovate[bot]))
- Update Rust crate tokio to v1.50.0 [#1392](https://github.com/mbround18/valheim-docker/pull/1392) ([@renovate[bot]](https://github.com/renovate[bot]) [@kodiakhq[bot]](https://github.com/kodiakhq[bot]))
- Update docker/login-action action to v4 [#1393](https://github.com/mbround18/valheim-docker/pull/1393) ([@renovate[bot]](https://github.com/renovate[bot]))
- Update Rust crate zip to v8.2.0 [#1391](https://github.com/mbround18/valheim-docker/pull/1391) ([@renovate[bot]](https://github.com/renovate[bot]))
- Update Rust crate tempfile to v3.26.0 [#1390](https://github.com/mbround18/valheim-docker/pull/1390) ([@renovate[bot]](https://github.com/renovate[bot]))
- Update Rust crate nix to v0.31.2 [#1388](https://github.com/mbround18/valheim-docker/pull/1388) ([@renovate[bot]](https://github.com/renovate[bot]))
- Update Rust crate sysinfo to v0.38.3 [#1389](https://github.com/mbround18/valheim-docker/pull/1389) ([@renovate[bot]](https://github.com/renovate[bot]))
- Update Rust crate serde_with to v3.17.0 [#1387](https://github.com/mbround18/valheim-docker/pull/1387) ([@renovate[bot]](https://github.com/renovate[bot]) [@kodiakhq[bot]](https://github.com/kodiakhq[bot]))
- Update Rust crate chrono to v0.4.44 [#1386](https://github.com/mbround18/valheim-docker/pull/1386) ([@renovate[bot]](https://github.com/renovate[bot]))
- Update Rust crate serial_test to v3.4.0 [#1384](https://github.com/mbround18/valheim-docker/pull/1384) ([@renovate[bot]](https://github.com/renovate[bot]))
- Update Rust crate anyhow to v1.0.102 [#1381](https://github.com/mbround18/valheim-docker/pull/1381) ([@renovate[bot]](https://github.com/renovate[bot]))
- Update Rust crate clap to v4.5.60 [#1380](https://github.com/mbround18/valheim-docker/pull/1380) ([@renovate[bot]](https://github.com/renovate[bot]) [@kodiakhq[bot]](https://github.com/kodiakhq[bot]))

#### Authors: 4

- [@kodiakhq[bot]](https://github.com/kodiakhq[bot])
- [@renovate[bot]](https://github.com/renovate[bot])
- Jeff Terrace ([@jterrace](https://github.com/jterrace))
- Michael ([@mbround18](https://github.com/mbround18))

## v3.8.2 (2026-09-12)

- spike(ci): replace GitHub Actions CI/CD with paws (#1513)
- chore(deps): refresh the lockfile and align odin's reqwest requirement (#1520)

## v3.8.3 (2026-09-12)

- fix(odin): refuse to start into an unwritable save directory (from @ksc98) + a container regression test (#1523)
- chore(deps): update mbround18/paws action to v0.0.1-prerelease.50 - abandoned - autoclosed (#1522)
- ci: pin paws to v0.0.1-prerelease.50 for the release-asset fix (#1521)

## v3.8.4 (2026-09-14)

- chore(deps): update mbround18/paws action to v0.0.1-prerelease.51 (#1524)
- chore(deps): update mbround18/paws action to v0.0.1-prerelease.52 (#1526)
- ci: auto-assign new issues and PRs to their CODEOWNERS (#1525)
- fix(mods): install package folders to their BepInEx routes (#1527)

## v3.8.5 (2026-09-16)

- fix(odin): keep tailing valheim_server.log across truncation and replacement (#1535)
- fix(odin): stop reporting failed Steam registration as a successful start (#1536)
- chore(deps): update rust crate clap to v4.6.7 (#1532)
- chore(deps): update rust crate cc to v1.4.6 (#1528)
- feat(valheim): support TYPE=ValheimPlus again (#1537)

## v3.8.6 (2026-09-18)

- Merge ksc98's fixes: quoted TYPE values (#1541) and BepInEx config preservation (#1542) (#1545)

## v3.8.7 (2026-09-18)

- feat(mods): Gale profile sync and recovery from interrupted updates (#1546)

## v3.8.8 (2026-09-19)

- Fix Gale sync when mods moved from Thunderstore to Hexium (#1551)

## v3.8.9 (2026-09-28)

- chore(clippy): scoped PR 1 mechanical format-args cleanup (#1552)
- ci: require approval for Renovate/Dependabot runs (#1560)
- ci: remove enforce-labels workflow (#1561)
- fix(mods): follow the Gale profile redirect when syncing configs, paced and bounded (#1565)

## v3.8.10 (2026-10-15)

- fix(server): bound the shutdown wait, plus consolidated dependency refresh (#1566)
- fix(gale): use selected mod stores from profile ZIP (85da56e)
- fix(gale): reject symlinked config paths from profile ZIP (d77a274)
- Merge branch 'integration/pr1577-review' (87996d5)
- chore(deps): refresh Rust dependency set and harden Gale ZIP handling (#1578)
- fix(notifications): clean up NAME env var in discord tests (#1579)

## v3.8.11 (2026-10-31)

- Harden #1585 integration and stabilize CI (#1586)

## v3.8.12 (2026-11-02)

- fix(docker): seed steamcmd from packaged copy instead of an empty dir (#1589)

## v3.8.13 (2026-11-23)

- feat: opt-in 64-bit SteamCMD for gVisor and Kata (integrates #1596) (#1599)

## v3.8.14 (2026-11-30)

- fix(entrypoint): re-seed a steamcmd dir left empty in a persisted volume (#1601)

## v3.8.15 (2026-12-02)

- chore(deps): update rust crate zip to v9.0.5 [security] (#1591)

## v3.9.0 (2026-12-05)

- chore(odin): drop unused notify and json-patch dependencies (#1603)
- feat(rootless): support arbitrary non-root UIDs via libnss_wrapper (#1605)

## v3.9.1 (2026-12-06)

- docs: drift pass after v3.9.0 (#1606)
- docs(ports): the server needs PORT and PORT+1, not three ports (#1607)
- fix(odin): pass -setkey after -preset and -modifier (#1608)
- fix(player-tracking): GA redb tracking + crossplay status keyword fix (#1584)

## v3.9.2 (2026-12-09)

- docs(webhooks): document JOIN_CODE_NOTIFICATION (#1609)
- fix(status): report server state when A2S gets no answer (crossplay, PUBLIC=0) (#1612)

## v3.9.3 (2026-12-09)

- fix(compose): use UPDATE_ON_STARTUP in the example compose file (#1613)
- fix(deps): update rust dependencies (#1582)
- fix(deps): redb 5 with in-place file upgrade, serde-saphyr 3, Rust 1.100 (#1614)
