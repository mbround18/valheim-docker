//! Startup setup that lets the container run as any uid:gid.
//!
//! Two things break when the runtime uid:gid is not one the image knows:
//!
//! - The Valheim server segfaults at startup (in PlayFab's logger) when
//!   `getpwuid(getuid())` returns NULL. libnss_wrapper fixes that without root: it is
//!   preloaded and reads passwd/group files named by `NSS_WRAPPER_PASSWD` and
//!   `NSS_WRAPPER_GROUP`, which here are copies of the image's files plus one entry.
//! - SteamCMD updates itself in `~/.local/share/Steam`, so it needs a copy of the Steam
//!   client state it can write. The image keeps that state as a read-only template, and
//!   [`seed_home`] copies it into `$HOME` for whichever uid the container runs as.
//!
//! `odin rootless-env` runs both before anything else and prints `export` lines that the
//! entrypoint evaluates, so every later process (steamcmd, odin, the server) inherits them.

use crate::utils::common_paths;
use std::fs;
use std::io::{self, Write};
use std::os::unix::fs::{symlink, MetadataExt, PermissionsExt};
use std::path::{Path, PathBuf};

pub const NSS_WRAPPER_LIB: &str = "libnss_wrapper.so";

/// The files and directories [`prepare`] reads and writes. Tests point these at temp dirs.
#[derive(Debug, Clone)]
pub struct RootlessPaths {
  pub passwd: PathBuf,
  pub group: PathBuf,
  /// Where synthesized passwd/group files are created.
  pub out_dir: PathBuf,
  pub template: PathBuf,
  pub home: PathBuf,
}

impl Default for RootlessPaths {
  fn default() -> Self {
    RootlessPaths {
      passwd: PathBuf::from("/etc/passwd"),
      group: PathBuf::from("/etc/group"),
      out_dir: std::env::temp_dir(),
      template: PathBuf::from(common_paths::steam_template_directory()),
      home: PathBuf::from(
        std::env::var("HOME").unwrap_or_else(|_| common_paths::STEAM_HOME.to_string()),
      ),
    }
  }
}

/// What [`prepare`] did: variables to export, entries seeded into `$HOME`, and problems
/// that did not stop it but will likely make the server or SteamCMD fail later.
#[derive(Debug, Default)]
pub struct RootlessEnv {
  pub exports: Vec<(&'static str, String)>,
  pub seeded: Vec<PathBuf>,
  pub warnings: Vec<String>,
}

/// The process's own uid and gid, read from the owner of `/proc/self` (no libc needed).
pub fn runtime_ids() -> io::Result<(u32, u32)> {
  let meta = fs::metadata("/proc/self")?;
  Ok((meta.uid(), meta.gid()))
}

/// Whether a passwd- or group-format database has an entry with this numeric id.
pub fn has_id(db: &str, id: u32) -> bool {
  let id = id.to_string();
  db.lines()
    .any(|line| line.split(':').nth(2) == Some(id.as_str()))
}

pub fn passwd_entry(uid: u32, gid: u32, home: &Path) -> String {
  format!(
    "steam-{uid}:x:{uid}:{gid}:Steam User:{}:/bin/bash\n",
    home.display()
  )
}

pub fn group_entry(gid: u32) -> String {
  format!("steam-{gid}:x:{gid}:\n")
}

/// Appends `lib` to a colon-separated `LD_PRELOAD` list, once.
pub fn add_ld_preload(existing: &str, lib: &str) -> String {
  let trimmed = existing.trim_matches(|c: char| c == ':' || c.is_ascii_whitespace());
  if trimmed.split(':').any(|entry| entry == lib) {
    trimmed.to_string()
  } else if trimmed.is_empty() {
    lib.to_string()
  } else {
    format!("{trimmed}:{lib}")
  }
}

/// Single-quotes a value for POSIX shells.
pub fn shell_quote(value: &str) -> String {
  format!("'{}'", value.replace('\'', r"'\''"))
}

pub fn export_lines(exports: &[(&'static str, String)]) -> String {
  exports
    .iter()
    .map(|(name, value)| format!("export {name}={}\n", shell_quote(value)))
    .collect()
}

/// Writes `src` plus `extra` to a new, unpredictably named file in `out_dir`. The file is
/// created exclusively, so nothing planted at a guessable path in a shared /tmp is written
/// through.
fn write_db_copy(src: &Path, extra: &str, out_dir: &Path, prefix: &str) -> io::Result<PathBuf> {
  let original = fs::read_to_string(src).unwrap_or_default();
  let mut file = tempfile::Builder::new()
    .prefix(prefix)
    .tempfile_in(out_dir)?;
  file.write_all(original.as_bytes())?;
  if !original.is_empty() && !original.ends_with('\n') {
    file.write_all(b"\n")?;
  }
  file.write_all(extra.as_bytes())?;
  let (_, path) = file.keep().map_err(|e| e.error)?;
  // Other processes in the container may run as different ids (sudo, root jobs).
  fs::set_permissions(&path, fs::Permissions::from_mode(0o644))?;
  Ok(path)
}

/// Written into a seeded directory once its copy is complete. A directory without it (an
/// empty or `lost+found`-only mount point, or a copy cut short by a full disk or a kill)
/// gets the template's missing entries filled in on the next start.
pub const SEED_MARKER: &str = ".odin-seeded";

/// Copies each top-level entry of `template` into `home`: entirely when `home` lacks it,
/// and, for a directory without [`SEED_MARKER`], only the files it is missing. Nothing
/// that exists is overwritten, so a container restart keeps SteamCMD's self-update. Every
/// entry is tried; the error lists each one that failed.
pub fn seed_home(template: &Path, home: &Path) -> io::Result<Vec<PathBuf>> {
  if !template.is_dir() {
    return Ok(Vec::new());
  }
  let mut entries: Vec<_> = fs::read_dir(template)?.collect::<Result<_, _>>()?;
  entries.sort_by_key(|e| e.file_name());

  let mut seeded = Vec::new();
  let mut failures = Vec::new();
  for entry in entries {
    let target = home.join(entry.file_name());
    let is_dir = entry.file_type()?.is_dir();
    let needed = match fs::symlink_metadata(&target) {
      Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(true),
      Ok(meta) if meta.is_dir() && is_dir => Ok(!target.join(SEED_MARKER).exists()),
      Ok(_) => Ok(false),
      Err(e) => Err(e),
    };
    let result = needed.and_then(|needed| {
      if !needed {
        return Ok(false);
      }
      copy_tree(&entry.path(), &target)?;
      if is_dir {
        fs::write(target.join(SEED_MARKER), "")?;
      }
      Ok(true)
    });
    match result {
      Ok(true) => seeded.push(target),
      Ok(false) => {}
      Err(e) => failures.push(format!(
        "copying {} to {}: {e}",
        entry.path().display(),
        target.display()
      )),
    }
  }
  if failures.is_empty() {
    Ok(seeded)
  } else {
    Err(io::Error::other(failures.join("; ")))
  }
}

/// Copies a tree, keeping symlinks as symlinks and giving the owner write access to what
/// it creates (`chmod u+rwX`), since the template itself is read-only. Anything that
/// already exists at the destination is left as it is.
fn copy_tree(src: &Path, dst: &Path) -> io::Result<()> {
  let meta = fs::symlink_metadata(src)?;
  let file_type = meta.file_type();
  let existing = fs::symlink_metadata(dst).ok();
  if file_type.is_dir() {
    // An existing directory (a mount point, or a partial copy) is not ours to chmod.
    let created = match existing {
      None => {
        fs::create_dir(dst)?;
        true
      }
      Some(m) if m.is_dir() => false,
      Some(_) => {
        return Err(io::Error::new(
          io::ErrorKind::AlreadyExists,
          format!("{} is not a directory", dst.display()),
        ))
      }
    };
    for entry in fs::read_dir(src)? {
      let entry = entry?;
      copy_tree(&entry.path(), &dst.join(entry.file_name()))?;
    }
    if created {
      fs::set_permissions(dst, owner_writable(meta.mode(), true))?;
    }
    Ok(())
  } else if existing.is_some() {
    Ok(())
  } else if file_type.is_symlink() {
    symlink(fs::read_link(src)?, dst)
  } else {
    fs::copy(src, dst)?;
    fs::set_permissions(dst, owner_writable(meta.mode(), false))
  }
}

fn owner_writable(mode: u32, is_dir: bool) -> fs::Permissions {
  let mut mode = (mode & 0o7777) | 0o600;
  if is_dir || mode & 0o111 != 0 {
    mode |= 0o100;
  }
  fs::Permissions::from_mode(mode)
}

/// Seeds `$HOME` and, when the runtime uid or gid has no entry, synthesizes one through
/// libnss_wrapper. Failures become warnings: the server or SteamCMD then reports the
/// concrete problem, and odin's preflight names the path.
pub fn prepare(paths: &RootlessPaths, uid: u32, gid: u32, ld_preload: &str) -> RootlessEnv {
  let mut env = RootlessEnv::default();

  match seed_home(&paths.template, &paths.home) {
    Ok(seeded) => env.seeded = seeded,
    Err(e) => env.warnings.push(format!(
      "Could not copy the Steam state into {}: {e}. SteamCMD cannot run. Make {} writable by uid:gid {uid}:{gid}, or mount writable volumes at {}/.steam and {}/.local (see docs/tutorials/rootless_design.md).",
      paths.home.display(),
      paths.home.display(),
      paths.home.display(),
      paths.home.display(),
    )),
  }

  let passwd = fs::read_to_string(&paths.passwd).unwrap_or_default();
  let group = fs::read_to_string(&paths.group).unwrap_or_default();
  let need_passwd = !has_id(&passwd, uid);
  let need_group = !has_id(&group, gid);
  if !need_passwd && !need_group {
    return env;
  }

  let mut db = |need: bool, src: &Path, extra: String, prefix: &str, what: &str| {
    if !need {
      return Some(src.display().to_string());
    }
    match write_db_copy(src, &extra, &paths.out_dir, prefix) {
      Ok(path) => Some(path.display().to_string()),
      Err(e) => {
        env.warnings.push(format!(
          "Could not write a {what} file in {}: {e}. The Valheim server may crash looking up uid {uid}.",
          paths.out_dir.display()
        ));
        None
      }
    }
  };
  let passwd_file = db(
    need_passwd,
    &paths.passwd,
    passwd_entry(uid, gid, &paths.home),
    "valheim-nss-passwd.",
    "passwd",
  );
  let group_file = db(
    need_group,
    &paths.group,
    group_entry(gid),
    "valheim-nss-group.",
    "group",
  );

  if let (Some(passwd_file), Some(group_file)) = (passwd_file, group_file) {
    env.exports.push(("NSS_WRAPPER_PASSWD", passwd_file));
    env.exports.push(("NSS_WRAPPER_GROUP", group_file));
    env
      .exports
      .push(("LD_PRELOAD", add_ld_preload(ld_preload, NSS_WRAPPER_LIB)));
  }
  env
}

#[cfg(test)]
mod tests {
  use super::*;
  use tempfile::TempDir;

  const PASSWD: &str =
    "root:x:0:0:root:/root:/bin/bash\nsteam:x:1000:1000::/home/steam:/bin/bash\n";
  const GROUP: &str = "root:x:0:\nsteam:x:1000:\n";

  struct Fixture {
    _dir: TempDir,
    paths: RootlessPaths,
  }

  // The template is made read-only like the image's; give write access back so TempDir
  // can delete it.
  impl Drop for Fixture {
    fn drop(&mut self) {
      fn writable(path: &Path) {
        let Ok(meta) = fs::symlink_metadata(path) else {
          return;
        };
        if meta.is_dir() {
          let _ = fs::set_permissions(path, fs::Permissions::from_mode(meta.mode() | 0o700));
          for entry in fs::read_dir(path).into_iter().flatten().flatten() {
            writable(&entry.path());
          }
        }
      }
      writable(self._dir.path());
    }
  }

  fn fixture() -> Fixture {
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    fs::write(root.join("passwd"), PASSWD).unwrap();
    fs::write(root.join("group"), GROUP).unwrap();
    for d in [
      "out",
      "home",
      "template/.local/share/Steam/steamcmd/linux32",
      "template/.steam",
    ] {
      fs::create_dir_all(root.join(d)).unwrap();
    }
    let steamcmd = root.join("template/.local/share/Steam/steamcmd");
    fs::write(steamcmd.join("steamcmd.sh"), "sh\n").unwrap();
    fs::set_permissions(
      steamcmd.join("steamcmd.sh"),
      fs::Permissions::from_mode(0o555),
    )
    .unwrap();
    symlink(
      "/home/steam/.local/share/Steam/steamcmd/linux32",
      root.join("template/.steam/sdk32"),
    )
    .unwrap();
    fs::set_permissions(&steamcmd, fs::Permissions::from_mode(0o555)).unwrap();
    let paths = RootlessPaths {
      passwd: root.join("passwd"),
      group: root.join("group"),
      out_dir: root.join("out"),
      template: root.join("template"),
      home: root.join("home"),
    };
    Fixture { _dir: dir, paths }
  }

  fn export<'a>(env: &'a RootlessEnv, name: &str) -> Option<&'a str> {
    env
      .exports
      .iter()
      .find(|(n, _)| *n == name)
      .map(|(_, v)| v.as_str())
  }

  #[test]
  fn has_id_matches_the_numeric_id_field_only() {
    assert!(has_id(PASSWD, 1000));
    assert!(has_id(PASSWD, 0));
    assert!(!has_id(PASSWD, 1001));
    // A name or home that looks like the id is not a match.
    assert!(!has_id("1001:x:5:5::/1001:/bin/sh\n", 1001));
  }

  #[test]
  fn add_ld_preload_appends_once() {
    assert_eq!(add_ld_preload("", "libnss_wrapper.so"), "libnss_wrapper.so");
    assert_eq!(
      add_ld_preload(" : ", "libnss_wrapper.so"),
      "libnss_wrapper.so"
    );
    assert_eq!(add_ld_preload("a.so:", "b.so"), "a.so:b.so");
    assert_eq!(
      add_ld_preload("libnss_wrapper.so:a.so", "libnss_wrapper.so"),
      "libnss_wrapper.so:a.so"
    );
  }

  #[test]
  fn shell_quote_survives_single_quotes() {
    assert_eq!(shell_quote("/tmp/a b"), "'/tmp/a b'");
    assert_eq!(shell_quote("it's"), r"'it'\''s'");
    assert_eq!(export_lines(&[("X", "1".to_string())]), "export X='1'\n");
  }

  #[test]
  fn known_ids_need_nothing() {
    let f = fixture();
    let env = prepare(&f.paths, 1000, 1000, "");
    assert!(env.exports.is_empty());
    assert!(env.warnings.is_empty());
    assert!(fs::read_dir(&f.paths.out_dir).unwrap().next().is_none());
  }

  #[test]
  fn unknown_uid_and_gid_get_entries_and_the_preload() {
    let f = fixture();
    let env = prepare(&f.paths, 1002, 1001, "/game/doorstop.so");
    assert!(env.warnings.is_empty(), "{:?}", env.warnings);

    let passwd = export(&env, "NSS_WRAPPER_PASSWD").unwrap();
    assert!(Path::new(passwd).starts_with(&f.paths.out_dir));
    assert!(Path::new(passwd)
      .file_name()
      .unwrap()
      .to_string_lossy()
      .starts_with("valheim-nss-passwd."));
    let content = fs::read_to_string(passwd).unwrap();
    assert!(content.starts_with(PASSWD), "keeps the existing entries");
    assert!(content.ends_with(&format!(
      "steam-1002:x:1002:1001:Steam User:{}:/bin/bash\n",
      f.paths.home.display()
    )));

    let group = fs::read_to_string(export(&env, "NSS_WRAPPER_GROUP").unwrap()).unwrap();
    assert_eq!(group, format!("{GROUP}steam-1001:x:1001:\n"));
    assert_eq!(
      export(&env, "LD_PRELOAD"),
      Some("/game/doorstop.so:libnss_wrapper.so")
    );
  }

  #[test]
  fn unknown_uid_in_a_known_group_points_group_at_the_original() {
    let f = fixture();
    let env = prepare(&f.paths, 2002, 1000, "");
    assert_eq!(
      export(&env, "NSS_WRAPPER_GROUP"),
      Some(f.paths.group.to_str().unwrap())
    );
    assert!(export(&env, "NSS_WRAPPER_PASSWD").is_some());
  }

  #[test]
  fn synthesized_files_never_write_through_a_planted_name() {
    let f = fixture();
    let planted = f.paths.out_dir.join("planted");
    fs::write(&planted, "planted").unwrap();
    for name in [
      "valheim-nss-passwd-1002",
      "valheim-nss-passwd.",
      "valheim-nss-group-1001",
    ] {
      symlink(&planted, f.paths.out_dir.join(name)).unwrap();
    }
    let env = prepare(&f.paths, 1002, 1001, "");
    assert!(env.warnings.is_empty());
    assert_eq!(fs::read_to_string(&planted).unwrap(), "planted");
  }

  #[test]
  fn unwritable_out_dir_is_a_warning_without_exports() {
    let mut f = fixture();
    f.paths.out_dir = f.paths.out_dir.join("missing");
    let env = prepare(&f.paths, 1002, 1001, "");
    assert!(env.exports.is_empty());
    // One per database it could not write (passwd and group).
    assert_eq!(env.warnings.len(), 2, "{:?}", env.warnings);
    assert!(env.warnings.iter().all(|w| w.contains("uid 1002")));
  }

  #[test]
  fn seed_home_copies_the_template_owned_and_writable() {
    let f = fixture();
    let seeded = seed_home(&f.paths.template, &f.paths.home).unwrap();
    assert_eq!(
      seeded,
      vec![f.paths.home.join(".local"), f.paths.home.join(".steam")]
    );
    let steamcmd = f.paths.home.join(".local/share/Steam/steamcmd");
    assert_eq!(
      fs::read_to_string(steamcmd.join("steamcmd.sh")).unwrap(),
      "sh\n"
    );
    assert_eq!(
      fs::read_link(f.paths.home.join(".steam/sdk32")).unwrap(),
      PathBuf::from("/home/steam/.local/share/Steam/steamcmd/linux32")
    );
    let script_mode = fs::metadata(steamcmd.join("steamcmd.sh")).unwrap().mode();
    assert_eq!(script_mode & 0o700, 0o700, "owner can update the script");
    fs::write(steamcmd.join("probe"), "x").expect("owner can write the copied dir");
  }

  #[test]
  fn seed_home_keeps_existing_state() {
    let f = fixture();
    seed_home(&f.paths.template, &f.paths.home).unwrap();
    let script = f.paths.home.join(".local/share/Steam/steamcmd/steamcmd.sh");
    fs::write(&script, "updated").unwrap();
    assert!(seed_home(&f.paths.template, &f.paths.home)
      .unwrap()
      .is_empty());
    assert_eq!(fs::read_to_string(&script).unwrap(), "updated");
  }

  #[test]
  fn seed_home_fills_an_empty_mount_point() {
    let f = fixture();
    fs::create_dir(f.paths.home.join(".local")).unwrap();
    let seeded = seed_home(&f.paths.template, &f.paths.home).unwrap();
    assert!(seeded.contains(&f.paths.home.join(".local")));
    assert!(f
      .paths
      .home
      .join(".local/share/Steam/steamcmd/steamcmd.sh")
      .exists());
  }

  #[test]
  fn seed_home_completes_a_partial_copy_without_overwriting() {
    let f = fixture();
    // A first start cut short: the script landed, linux32 did not, and no marker.
    let steamcmd = f.paths.home.join(".local/share/Steam/steamcmd");
    fs::create_dir_all(&steamcmd).unwrap();
    fs::write(steamcmd.join("steamcmd.sh"), "updated").unwrap();
    let seeded = seed_home(&f.paths.template, &f.paths.home).unwrap();
    assert!(seeded.contains(&f.paths.home.join(".local")));
    assert!(
      steamcmd.join("linux32").is_dir(),
      "missing entries are filled in"
    );
    assert_eq!(
      fs::read_to_string(steamcmd.join("steamcmd.sh")).unwrap(),
      "updated",
      "existing files are kept"
    );
    assert!(f.paths.home.join(".local").join(SEED_MARKER).exists());
  }

  #[test]
  fn seed_home_fills_a_volume_with_lost_and_found() {
    let f = fixture();
    fs::create_dir_all(f.paths.home.join(".local/lost+found")).unwrap();
    seed_home(&f.paths.template, &f.paths.home).unwrap();
    assert!(f
      .paths
      .home
      .join(".local/share/Steam/steamcmd/steamcmd.sh")
      .exists());
  }

  #[test]
  fn seed_home_tries_every_entry_and_reports_each_failure() {
    let f = fixture();
    // `.local` sorts first and cannot be filled (a read-only mount, say); `.steam` can.
    let local = f.paths.home.join(".local");
    fs::create_dir(&local).unwrap();
    fs::set_permissions(&local, fs::Permissions::from_mode(0o555)).unwrap();
    if fs::write(local.join("probe"), "x").is_ok() {
      return; // running as root, which ignores permission bits
    }
    let err = seed_home(&f.paths.template, &f.paths.home).unwrap_err();
    fs::set_permissions(&local, fs::Permissions::from_mode(0o755)).unwrap();
    assert!(err.to_string().contains(".local"), "{err}");
    assert!(
      f.paths.home.join(".steam/sdk32").symlink_metadata().is_ok(),
      "entries after the failing one are still seeded"
    );
    assert!(f.paths.home.join(".steam").join(SEED_MARKER).exists());
  }

  #[test]
  fn seed_home_without_a_template_is_a_no_op() {
    let f = fixture();
    let seeded = seed_home(&f.paths.home.join("none"), &f.paths.home).unwrap();
    assert!(seeded.is_empty());
  }

  #[test]
  fn unwritable_home_is_a_warning_naming_the_ids() {
    let f = fixture();
    fs::set_permissions(&f.paths.home, fs::Permissions::from_mode(0o555)).unwrap();
    if fs::write(f.paths.home.join("probe"), "x").is_ok() {
      return; // running as root, which ignores permission bits
    }
    let env = prepare(&f.paths, 1002, 1001, "");
    fs::set_permissions(&f.paths.home, fs::Permissions::from_mode(0o755)).unwrap();
    assert!(env.warnings.iter().any(|w| w.contains("1002:1001")));
  }
}
