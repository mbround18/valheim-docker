//! Opening redb files across redb's file-format change.
//!
//! redb 3 moved to file format v3 and can no longer open v2 files, which is what every
//! redb 2.x release wrote (`player.redb`, `huginn-tracking.redb`). redb 2.6 can upgrade a
//! v2 file in place, so a file that needs it is upgraded once, the first time it is opened.

use log::info;
use redb::{Database, DatabaseError};
use std::fmt;
use std::path::Path;

/// Why a redb file could not be opened.
#[derive(Debug)]
pub enum OpenError {
  Open(DatabaseError),
  /// The file is in an old format and upgrading it failed.
  Upgrade(String),
}

impl fmt::Display for OpenError {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    match self {
      OpenError::Open(e) => write!(f, "{e}"),
      OpenError::Upgrade(e) => write!(f, "upgrading the file format failed: {e}"),
    }
  }
}

impl std::error::Error for OpenError {}

impl From<DatabaseError> for OpenError {
  fn from(e: DatabaseError) -> Self {
    OpenError::Open(e)
  }
}

/// Opens the redb file at `path`, creating it if it does not exist and upgrading it first
/// if an older redb wrote it.
pub fn open_or_create(path: &Path) -> Result<Database, OpenError> {
  if !path.exists() {
    return Ok(Database::create(path)?);
  }
  match Database::open(path) {
    Err(DatabaseError::UpgradeRequired(version)) => {
      info!(
        "Upgrading {} from redb file format v{version}",
        path.display()
      );
      upgrade_v2(path)?;
      Ok(Database::open(path)?)
    }
    other => Ok(other?),
  }
}

fn upgrade_v2(path: &Path) -> Result<(), OpenError> {
  let mut db = redb2::Database::open(path).map_err(|e| OpenError::Upgrade(e.to_string()))?;
  db.upgrade()
    .map(|_| ())
    .map_err(|e| OpenError::Upgrade(e.to_string()))
}

#[cfg(test)]
mod tests {
  use super::*;
  use redb::{ReadableDatabase, ReadableTable, TableDefinition};

  const TABLE: TableDefinition<&str, u64> = TableDefinition::new("t");
  const TABLE_V2: redb2::TableDefinition<&str, u64> = redb2::TableDefinition::new("t");

  #[test]
  fn creates_a_missing_file() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("new.redb");
    open_or_create(&path).unwrap();
    assert!(path.exists());
  }

  /// A file written by redb 2.x (every release before this one) keeps its data.
  #[test]
  fn upgrades_a_redb_2_file_and_keeps_its_data() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("old.redb");
    {
      let db = redb2::Database::create(&path).unwrap();
      let tx = db.begin_write().unwrap();
      tx.open_table(TABLE_V2)
        .unwrap()
        .insert("viking", 42)
        .unwrap();
      tx.commit().unwrap();
    }
    assert!(matches!(
      Database::open(&path),
      Err(DatabaseError::UpgradeRequired(_))
    ));

    let db = open_or_create(&path).unwrap();
    let tx = db.begin_read().unwrap();
    let value = tx
      .open_table(TABLE)
      .unwrap()
      .get("viking")
      .unwrap()
      .unwrap()
      .value();
    assert_eq!(value, 42);
    drop(tx);
    drop(db);

    // Already upgraded: the next open goes straight through.
    assert!(Database::open(&path).is_ok());
  }
}
