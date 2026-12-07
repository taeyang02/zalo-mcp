#![forbid(unsafe_code)]

//! Local encrypted cache and credential vault. No network, MCP or upstream protocol.

mod keys;
pub use keys::load_key_file;

use rusqlite::{Connection, OpenFlags, params};
use serde::{Deserialize, Serialize};
use std::{
    fmt::{self, Write},
    fs::{self, OpenOptions},
    os::unix::fs::{OpenOptionsExt, PermissionsExt},
    path::Path,
    time::Duration,
};
use zeroize::Zeroizing;

const MAX_TEXT: usize = 32 * 1024;
const MAX_LIMIT: u32 = 50;
const MAX_TOKEN: usize = 8192;
const MAX_RETENTION_MS: i64 = 30 * 24 * 60 * 60 * 1000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    InvalidInput,
    InvalidPermissions,
    Database,
    CipherUnavailable,
    BindingMismatch,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for Error {}

impl From<rusqlite::Error> for Error {
    fn from(_: rusqlite::Error) -> Self {
        // Do not expose SQL, keys, paths or stored values in errors.
        Self::Database
    }
}

type Result<T> = std::result::Result<T, Error>;

fn validate_account(id: &str) -> Result<()> {
    if zalo_ipc::valid_id(id) {
        Ok(())
    } else {
        Err(Error::InvalidInput)
    }
}

fn prepare_file(dir: &Path, name: &str) -> Result<std::path::PathBuf> {
    if !dir.is_absolute() {
        return Err(Error::InvalidPermissions);
    }
    let meta = fs::symlink_metadata(dir).map_err(|_| Error::InvalidPermissions)?;
    if !meta.is_dir() || meta.permissions().mode() & 0o077 != 0 {
        return Err(Error::InvalidPermissions);
    }
    // The operator must own and exclusively control this directory and its ancestors.
    let path = dir.join(name);
    match fs::symlink_metadata(&path) {
        Ok(meta) if meta.is_file() && meta.permissions().mode() & 0o077 == 0 => {}
        Ok(_) => return Err(Error::InvalidPermissions),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            OpenOptions::new()
                .write(true)
                .create_new(true)
                .mode(0o600)
                .open(&path)
                .map_err(|_| Error::InvalidPermissions)?;
        }
        Err(_) => return Err(Error::InvalidPermissions),
    }
    Ok(path)
}

fn open_db(
    dir: &Path,
    name: &str,
    key: &Zeroizing<[u8; 32]>,
    account: &str,
    kind: &str,
) -> Result<Connection> {
    validate_account(account)?;
    if key.iter().all(|byte| *byte == 0) {
        return Err(Error::InvalidInput);
    }
    let path = prepare_file(dir, name)?;
    let mut conn = Connection::open_with_flags(
        path,
        OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_NOFOLLOW,
    )?;
    let mut raw = Zeroizing::new(String::with_capacity(67));
    raw.push_str("x'");
    for byte in key.iter() {
        write!(&mut *raw, "{byte:02x}").map_err(|_| Error::InvalidInput)?;
    }
    raw.push('\'');
    conn.pragma_update(None, "key", raw.as_str())?;
    drop(raw);
    let version: String = conn
        .query_row("PRAGMA cipher_version", [], |row| row.get(0))
        .map_err(|_| Error::CipherUnavailable)?;
    if !version.starts_with("4.") {
        return Err(Error::CipherUnavailable);
    }
    let _: i64 = conn.query_row("SELECT count(*) FROM sqlite_master", [], |row| row.get(0))?;
    conn.busy_timeout(Duration::from_secs(3))?;
    conn.execute_batch(
        "PRAGMA temp_store=MEMORY;
         PRAGMA journal_mode=DELETE;
         PRAGMA secure_delete=ON;
         PRAGMA foreign_keys=ON;",
    )?;
    let tx = conn.transaction()?;
    tx.execute_batch(
        "CREATE TABLE IF NOT EXISTS binding (
             singleton INTEGER PRIMARY KEY CHECK(singleton=1),
             account TEXT NOT NULL,
             kind TEXT NOT NULL,
             version INTEGER NOT NULL
         );",
    )?;
    tx.execute(
        "INSERT OR IGNORE INTO binding VALUES (1,?1,?2,1)",
        params![account, kind],
    )?;
    let binding: (String, String, i64) = tx.query_row(
        "SELECT account,kind,version FROM binding WHERE singleton=1",
        [],
        |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
    )?;
    if binding != (account.to_owned(), kind.to_owned(), 1) {
        return Err(Error::BindingMismatch);
    }
    tx.commit()?;
    Ok(conn)
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Message {
    pub id: String,
    pub timestamp_ms: i64,
    pub text: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Source {
    Fixture,
    Oa,
}

impl Source {
    fn file(self) -> &'static str {
        match self {
            Self::Fixture => "fixture-messages.db",
            Self::Oa => "oa-messages.db",
        }
    }

    fn binding(self) -> &'static str {
        match self {
            Self::Fixture => "fixture-cache",
            Self::Oa => "oa-cache",
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub enum AuditOperation {
    Read,
    Search,
}

impl AuditOperation {
    fn as_str(self) -> &'static str {
        match self {
            Self::Read => "read",
            Self::Search => "search",
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub enum AuditOutcome {
    Allowed,
    Denied,
    Invalid,
    Unavailable,
}

impl AuditOutcome {
    fn as_str(self) -> &'static str {
        match self {
            Self::Allowed => "allowed",
            Self::Denied => "denied",
            Self::Invalid => "invalid",
            Self::Unavailable => "unavailable",
        }
    }
}

pub struct Store {
    conn: Connection,
    allowed: Vec<String>,
    retention_ms: i64,
}

impl Store {
    pub fn open(
        dir: &Path,
        key: &Zeroizing<[u8; 32]>,
        account: &str,
        allowed: Vec<String>,
        retention_ms: i64,
    ) -> Result<Self> {
        Self::open_impl(dir, key, account, allowed, retention_ms, None)
    }

    pub fn open_scoped(
        dir: &Path,
        key: &Zeroizing<[u8; 32]>,
        account: &str,
        allowed: Vec<String>,
        retention_ms: i64,
        source: Source,
    ) -> Result<Self> {
        Self::open_impl(dir, key, account, allowed, retention_ms, Some(source))
    }

    fn open_impl(
        dir: &Path,
        key: &Zeroizing<[u8; 32]>,
        account: &str,
        allowed: Vec<String>,
        retention_ms: i64,
        source: Option<Source>,
    ) -> Result<Self> {
        if !(1..=MAX_RETENTION_MS).contains(&retention_ms)
            || allowed.len() > 256
            || allowed
                .iter()
                .any(|id| !zalo_ipc::valid_id(id) || id == account)
        {
            return Err(Error::InvalidInput);
        }
        let (name, binding) = source.map_or(("messages.db", "messages"), |source| {
            (source.file(), source.binding())
        });
        let conn = open_db(dir, name, key, account, binding)?;
        conn.execute_batch(
            "BEGIN;
             CREATE TABLE IF NOT EXISTS messages (
                 rowid INTEGER PRIMARY KEY,
                 conversation TEXT NOT NULL,
                 message_id TEXT NOT NULL,
                 timestamp_ms INTEGER NOT NULL,
                 cached_ms INTEGER NOT NULL,
                 text TEXT NOT NULL,
                 UNIQUE(conversation,message_id)
             );
             CREATE TABLE IF NOT EXISTS audit_events (
                 id INTEGER PRIMARY KEY,
                 occurred_ms INTEGER NOT NULL,
                 operation TEXT NOT NULL,
                 outcome TEXT NOT NULL
             );
             CREATE INDEX IF NOT EXISTS audit_retention ON audit_events(occurred_ms);
             CREATE INDEX IF NOT EXISTS messages_retention ON messages(cached_ms);
             CREATE INDEX IF NOT EXISTS messages_history
                 ON messages(conversation,timestamp_ms,message_id);
             CREATE VIRTUAL TABLE IF NOT EXISTS messages_fts USING fts5(
                 text, content='messages', content_rowid='rowid',
                 tokenize='unicode61 remove_diacritics 2'
             );
             CREATE TRIGGER IF NOT EXISTS messages_ai AFTER INSERT ON messages BEGIN
                 INSERT INTO messages_fts(rowid,text) VALUES(new.rowid,new.text);
             END;
             CREATE TRIGGER IF NOT EXISTS messages_ad AFTER DELETE ON messages BEGIN
                 INSERT INTO messages_fts(messages_fts,rowid,text)
                     VALUES('delete',old.rowid,old.text);
             END;
             CREATE TRIGGER IF NOT EXISTS messages_au AFTER UPDATE ON messages BEGIN
                 INSERT INTO messages_fts(messages_fts,rowid,text)
                     VALUES('delete',old.rowid,old.text);
                 INSERT INTO messages_fts(rowid,text) VALUES(new.rowid,new.text);
             END;
             COMMIT;",
        )?;
        Ok(Self {
            conn,
            allowed,
            retention_ms,
        })
    }

    fn authorize(&self, conversation: &str) -> Result<()> {
        if self.allowed.iter().any(|id| id == conversation) {
            Ok(())
        } else {
            Err(Error::InvalidInput)
        }
    }

    fn cutoff(&self, now_ms: i64) -> Result<i64> {
        if now_ms < 0 {
            return Err(Error::InvalidInput);
        }
        Ok(now_ms.saturating_sub(self.retention_ms))
    }

    pub fn put(&mut self, conversation: &str, messages: &[Message], now_ms: i64) -> Result<()> {
        self.authorize(conversation)?;
        self.cutoff(now_ms)?;
        if messages.len() > MAX_LIMIT as usize
            || messages.iter().any(|m| {
                m.id.is_empty() || m.id.len() > 256 || m.text.len() > MAX_TEXT || m.timestamp_ms < 0
            })
        {
            return Err(Error::InvalidInput);
        }
        let tx = self.conn.transaction()?;
        for message in messages {
            tx.execute(
                "INSERT INTO messages(conversation,message_id,timestamp_ms,cached_ms,text)
                 VALUES(?1,?2,?3,?4,?5)
                 ON CONFLICT(conversation,message_id) DO UPDATE SET
                 timestamp_ms=excluded.timestamp_ms,text=excluded.text",
                params![
                    conversation,
                    message.id,
                    message.timestamp_ms,
                    now_ms,
                    message.text
                ],
            )?;
        }
        tx.commit()?;
        Ok(())
    }

    pub fn purge_expired(&self, now_ms: i64) -> Result<usize> {
        let cutoff = self.cutoff(now_ms)?;
        self.conn
            .execute("DELETE FROM audit_events WHERE occurred_ms <= ?1", [cutoff])?;
        Ok(self
            .conn
            .execute("DELETE FROM messages WHERE cached_ms <= ?1", [cutoff])?)
    }

    pub fn audit(
        &self,
        operation: AuditOperation,
        outcome: AuditOutcome,
        now_ms: i64,
    ) -> Result<()> {
        self.cutoff(now_ms)?;
        self.conn.execute(
            "INSERT INTO audit_events(occurred_ms,operation,outcome) VALUES(?1,?2,?3)",
            params![now_ms, operation.as_str(), outcome.as_str()],
        )?;
        self.conn.execute(
            "DELETE FROM audit_events WHERE id <=
             (SELECT max(id)-10000 FROM audit_events)",
            [],
        )?;
        Ok(())
    }

    pub fn validate_search(phrase: &str, limit: u32) -> Result<()> {
        if !(1..=MAX_LIMIT).contains(&limit)
            || phrase.len() > 256
            || !phrase.chars().any(char::is_alphanumeric)
            || phrase.chars().any(char::is_control)
        {
            return Err(Error::InvalidInput);
        }
        Ok(())
    }

    pub fn search(
        &self,
        conversation: &str,
        phrase: &str,
        limit: u32,
        now_ms: i64,
    ) -> Result<Vec<Message>> {
        self.authorize(conversation)?;
        let cutoff = self.cutoff(now_ms)?;
        Self::validate_search(phrase, limit)?;
        // Bind a literal phrase, not arbitrary FTS operators or SQL.
        let pattern = format!("\"{}\"", phrase.replace('"', "\"\""));
        let mut stmt = self.conn.prepare(
            "SELECT m.message_id,m.timestamp_ms,m.text
             FROM messages_fts JOIN messages m ON m.rowid=messages_fts.rowid
             WHERE messages_fts MATCH ?1 AND m.conversation=?2 AND m.cached_ms>?3
             ORDER BY m.timestamp_ms DESC,m.message_id LIMIT ?4",
        )?;
        let rows = stmt.query_map(params![pattern, conversation, cutoff, limit], |row| {
            Ok(Message {
                id: row.get(0)?,
                timestamp_ms: row.get(1)?,
                text: row.get(2)?,
            })
        })?;
        Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
    }
}

/// Operator-only encrypted credential container. Never expose via MCP.
/// Use a separate random key and directory from the message cache.
pub struct Vault {
    conn: Connection,
}

impl Vault {
    pub fn open(dir: &Path, key: &Zeroizing<[u8; 32]>, account: &str) -> Result<Self> {
        let conn = open_db(dir, "vault.db", key, account, "credentials")?;
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS credential (
                singleton INTEGER PRIMARY KEY CHECK(singleton=1),
                token BLOB NOT NULL
             );",
        )?;
        Ok(Self { conn })
    }

    pub fn set_token(&self, token: &Zeroizing<String>) -> Result<()> {
        if token.is_empty()
            || token.len() > MAX_TOKEN
            || !token.bytes().all(|byte| byte.is_ascii_graphic())
        {
            return Err(Error::InvalidInput);
        }
        self.conn.execute(
            "INSERT INTO credential VALUES(1,?1)
             ON CONFLICT(singleton) DO UPDATE SET token=excluded.token",
            [token.as_bytes()],
        )?;
        Ok(())
    }

    pub fn token(&self) -> Result<Option<Zeroizing<String>>> {
        use rusqlite::OptionalExtension;

        let value: Option<Vec<u8>> = self
            .conn
            .query_row(
                "SELECT token FROM credential WHERE singleton=1",
                [],
                |row| row.get(0),
            )
            .optional()?;
        match value {
            Some(bytes) => {
                let bytes = Zeroizing::new(bytes);
                let token = std::str::from_utf8(&bytes).map_err(|_| Error::Database)?;
                if token.is_empty()
                    || token.len() > MAX_TOKEN
                    || !token.bytes().all(|byte| byte.is_ascii_graphic())
                {
                    return Err(Error::Database);
                }
                Ok(Some(Zeroizing::new(token.to_owned())))
            }
            None => Ok(None),
        }
    }

    pub fn clear(&self) -> Result<()> {
        self.conn.execute("DELETE FROM credential", [])?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn private_dir() -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        fs::set_permissions(dir.path(), fs::Permissions::from_mode(0o700)).unwrap();
        dir
    }

    fn key(n: u8) -> Zeroizing<[u8; 32]> {
        Zeroizing::new([n; 32])
    }

    fn message(id: &str, text: &str) -> Message {
        Message {
            id: id.into(),
            timestamp_ms: 100,
            text: text.into(),
        }
    }

    #[test]
    fn encrypted_cache_search_acl_and_retention() {
        let dir = private_dir();
        let mut store = Store::open(dir.path(), &key(1), "7", vec!["8".into()], 1000).unwrap();
        store
            .put(
                "8",
                &[message("m1", "Tiếng Việt confidential-marker")],
                2000,
            )
            .unwrap();
        assert_eq!(store.search("8", "tieng viet", 5, 2001).unwrap().len(), 1);
        assert!(store.search("9", "tieng", 5, 2001).is_err());
        assert!(store.search("8", "tieng", 51, 2001).is_err());
        assert!(store.search("8", "tieng", 5, 3000).unwrap().is_empty());
        assert_eq!(store.purge_expired(3000).unwrap(), 1);
        assert!(store.search("8", "tieng", 5, 3000).unwrap().is_empty());
    }

    #[test]
    fn wrong_key_wrong_account_and_plaintext_header_denied() {
        let dir = private_dir();
        let mut store = Store::open(dir.path(), &key(1), "7", vec!["8".into()], 1000).unwrap();
        store
            .put("8", &[message("m1", "secret-marker-54321")], 2000)
            .unwrap();
        drop(store);
        let bytes = fs::read(dir.path().join("messages.db")).unwrap();
        assert!(!bytes.starts_with(b"SQLite format 3"));
        assert!(
            !bytes
                .windows(b"secret-marker-54321".len())
                .any(|w| w == b"secret-marker-54321")
        );
        assert!(Store::open(dir.path(), &key(2), "7", vec![], 1000).is_err());
        assert!(matches!(
            Store::open(dir.path(), &key(1), "9", vec![], 1000),
            Err(Error::BindingMismatch)
        ));
    }

    #[test]
    fn upsert_does_not_extend_retention_or_leak_old_search() {
        let dir = private_dir();
        let mut store = Store::open(dir.path(), &key(1), "7", vec!["8".into()], 1000).unwrap();
        store.put("8", &[message("m", "old text")], 2000).unwrap();
        store.put("8", &[message("m", "new text")], 2500).unwrap();
        assert!(store.search("8", "old", 5, 2501).unwrap().is_empty());
        assert_eq!(store.search("8", "new", 5, 2501).unwrap().len(), 1);
        assert!(store.search("8", "new", 5, 3000).unwrap().is_empty());
    }

    #[test]
    fn vault_roundtrip_clear_and_wrong_key() {
        let dir = private_dir();
        let vault = Vault::open(dir.path(), &key(3), "7").unwrap();
        assert!(vault.token().unwrap().is_none());
        vault
            .set_token(&Zeroizing::new("fixture-token-987654".into()))
            .unwrap();
        assert_eq!(
            vault.token().unwrap().unwrap().as_str(),
            "fixture-token-987654"
        );
        drop(vault);
        let bytes = fs::read(dir.path().join("vault.db")).unwrap();
        assert!(
            !bytes
                .windows(b"fixture-token-987654".len())
                .any(|w| w == b"fixture-token-987654")
        );
        assert!(Vault::open(dir.path(), &key(4), "7").is_err());
        let vault = Vault::open(dir.path(), &key(3), "7").unwrap();
        vault.clear().unwrap();
        assert!(vault.token().unwrap().is_none());
    }

    #[test]
    fn scoped_cache_separates_modes_and_audit_contains_only_metadata() {
        let dir = private_dir();
        let mut fixture = Store::open_scoped(
            dir.path(),
            &key(1),
            "7",
            vec!["8".into()],
            1000,
            Source::Fixture,
        )
        .unwrap();
        fixture
            .put("8", &[message("m", "fixture only")], 2000)
            .unwrap();
        fixture
            .audit(AuditOperation::Search, AuditOutcome::Denied, 2001)
            .unwrap();
        let oa = Store::open_scoped(dir.path(), &key(1), "7", vec!["8".into()], 1000, Source::Oa)
            .unwrap();
        assert!(oa.search("8", "fixture", 1, 2001).unwrap().is_empty());
        let event: (String, String) = fixture
            .conn
            .query_row("SELECT operation,outcome FROM audit_events", [], |row| {
                Ok((row.get(0)?, row.get(1)?))
            })
            .unwrap();
        assert_eq!(event, ("search".into(), "denied".into()));
        fixture.purge_expired(3001).unwrap();
        let count: i64 = fixture
            .conn
            .query_row("SELECT count(*) FROM audit_events", [], |row| row.get(0))
            .unwrap();
        assert_eq!(count, 0);
    }

    #[test]
    fn unsafe_directory_and_symlink_refused() {
        let dir = private_dir();
        fs::set_permissions(dir.path(), fs::Permissions::from_mode(0o755)).unwrap();
        assert!(Vault::open(dir.path(), &key(1), "7").is_err());
        fs::set_permissions(dir.path(), fs::Permissions::from_mode(0o700)).unwrap();
        std::os::unix::fs::symlink("/dev/null", dir.path().join("vault.db")).unwrap();
        assert!(Vault::open(dir.path(), &key(1), "7").is_err());
    }
}
