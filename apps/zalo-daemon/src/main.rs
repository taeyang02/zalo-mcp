#![forbid(unsafe_code)]

mod cache;
mod personal;

use cache::Cache;
use personal::Snapshot;
use serde_json::json;
use std::{
    fs,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    sync::Arc,
};
use tokio::{
    net::{UnixListener, UnixStream},
    sync::Semaphore,
    time::timeout,
};
use zalo_ipc::{
    DEADLINE, ErrorCode, MAX_REQUEST, MAX_RESPONSE, Reply, Request, parse_allowlist, read_frame,
    valid_id, verify_peer, write_frame,
};
use zalo_policy::{Action, Policy};
use zalo_provider_oa::{MAX_PAGE, OaClient, load_token_file};
use zalo_storage::{AuditOperation, AuditOutcome, Message, Source, Store, Vault, load_key_file};

enum Provider {
    Fixture,
    Personal(Snapshot),
    Oa(OaClient),
}

struct Core {
    account: String,
    allowed: Vec<String>,
    policy: Policy,
    provider: Provider,
    cache: Option<Arc<Cache>>,
}

impl Core {
    fn mode(&self) -> &'static str {
        match &self.provider {
            Provider::Fixture => "synthetic_fixture",
            Provider::Personal(_) => "personal_snapshot",
            Provider::Oa(_) => "official_oa",
        }
    }

    async fn rejected(
        &self,
        operation: AuditOperation,
        outcome: AuditOutcome,
        code: ErrorCode,
    ) -> Reply {
        let Some(cache) = &self.cache else {
            return Reply::error(code);
        };
        match cache.audit(operation, outcome).await {
            Ok(()) => Reply::error(code),
            Err(error) => Reply::error(error),
        }
    }

    async fn handle(&self, request: Request) -> Reply {
        match request {
            Request::Status {} => Reply::ok(json!({
                "mode": self.mode(),
                "account_id": self.account,
                "connected": false,
                "live_verified": false,
                "writes_enabled": false,
                "cache_enabled": self.cache.is_some(),
            })),
            Request::List { account_id } => {
                if account_id != self.account {
                    return Reply::error(ErrorCode::AccessDenied);
                }
                if let Provider::Personal(snapshot) = &self.provider {
                    return Reply::ok(json!({
                        "source":"personal_snapshot",
                        "mode":self.mode(),
                        "conversations":snapshot.list()
                    }));
                }
                // A configured ACL is not an enumeration of upstream conversations.
                let conversations: Vec<_> =
                    self.allowed.iter().map(|id| json!({"id": id})).collect();
                Reply::ok(json!({
                    "source": "configured_allowlist",
                    "mode": self.mode(),
                    "conversations": conversations,
                }))
            }
            Request::Read {
                account_id,
                conversation_id,
                offset,
                limit,
            } => {
                if account_id != self.account
                    || !self.policy.authorize(Action::Read, &conversation_id)
                {
                    return self
                        .rejected(
                            AuditOperation::Read,
                            AuditOutcome::Denied,
                            ErrorCode::AccessDenied,
                        )
                        .await;
                }
                if !(1..=MAX_PAGE).contains(&limit) || offset > 100_000 {
                    return self
                        .rejected(
                            AuditOperation::Read,
                            AuditOutcome::Invalid,
                            ErrorCode::InvalidRequest,
                        )
                        .await;
                }
                match &self.provider {
                    Provider::Fixture => {
                        let rows = [
                            json!({"id":"fixture-1","text":"Synthetic data only"}),
                            json!({"id":"fixture-2","text":"No live Zalo connection"}),
                        ];
                        let messages: Vec<_> = rows
                            .into_iter()
                            .skip(offset as usize)
                            .take(limit as usize)
                            .collect();
                        if let Some(cache) = &self.cache {
                            let rows = messages
                                .iter()
                                .filter_map(|row| {
                                    Some(Message {
                                        id: row.get("id")?.as_str()?.into(),
                                        timestamp_ms: 0,
                                        text: row.get("text")?.as_str()?.into(),
                                    })
                                })
                                .collect();
                            if let Err(error) = cache.record(conversation_id, rows).await {
                                return Reply::error(error);
                            }
                        }
                        Reply::ok(json!({"source":"synthetic_fixture","messages":messages}))
                    }
                    Provider::Personal(snapshot) => snapshot
                        .read(&conversation_id, offset, limit)
                        .map_or_else(|| Reply::error(ErrorCode::AccessDenied), Reply::ok),
                    Provider::Oa(client) => {
                        match client.history(&conversation_id, offset, limit).await {
                            Ok(messages) => {
                                if let Some(cache) = &self.cache {
                                    let rows = messages
                                        .iter()
                                        .filter_map(|row| {
                                            Some(Message {
                                                id: row.id.clone(),
                                                timestamp_ms: i64::try_from(row.timestamp_ms)
                                                    .ok()?,
                                                text: row.text.clone()?,
                                            })
                                        })
                                        .collect();
                                    if let Err(error) = cache.record(conversation_id, rows).await {
                                        return Reply::error(error);
                                    }
                                }
                                Reply::ok(json!({"source":"official_oa","messages":messages}))
                            }
                            Err(_) => {
                                self.rejected(
                                    AuditOperation::Read,
                                    AuditOutcome::Unavailable,
                                    ErrorCode::ProviderUnavailable,
                                )
                                .await
                            }
                        }
                    }
                }
            }
            Request::Search {
                account_id,
                conversation_id,
                phrase,
                limit,
            } => {
                if account_id != self.account
                    || !self.policy.authorize(Action::Read, &conversation_id)
                {
                    return self
                        .rejected(
                            AuditOperation::Search,
                            AuditOutcome::Denied,
                            ErrorCode::AccessDenied,
                        )
                        .await;
                }
                if Store::validate_search(&phrase, limit).is_err() {
                    return self
                        .rejected(
                            AuditOperation::Search,
                            AuditOutcome::Invalid,
                            ErrorCode::InvalidRequest,
                        )
                        .await;
                }
                if let Provider::Personal(snapshot) = &self.provider {
                    return snapshot
                        .search(&conversation_id, &phrase, limit)
                        .map_or_else(|| Reply::error(ErrorCode::AccessDenied), Reply::ok);
                }
                let Some(cache) = &self.cache else {
                    return Reply::error(ErrorCode::StorageUnavailable);
                };
                match cache.search(conversation_id, phrase, limit).await {
                    Ok(messages) => Reply::ok(json!({
                        "source": "local_cache",
                        "mode": self.mode(),
                        "messages": messages,
                    })),
                    Err(error) => Reply::error(error),
                }
            }
        }
    }
}

async fn serve_one(mut stream: UnixStream, core: Arc<Core>) {
    let operation = async {
        let request = match read_frame::<Request>(&mut stream, MAX_REQUEST).await {
            Ok(request) => request,
            Err(_) => {
                let reply = Reply::error(ErrorCode::InvalidRequest);
                return write_frame(&mut stream, &reply, MAX_RESPONSE).await;
            }
        };
        let reply = core.handle(request).await;
        write_frame(&mut stream, &reply, MAX_RESPONSE).await
    };
    // No request content or provider errors are written to logs.
    let _ = timeout(DEADLINE, operation).await;
}

fn env_required(name: &str) -> Result<String, String> {
    std::env::var(name).map_err(|_| format!("missing configuration: {name}"))
}

fn bind(path: &Path) -> Result<UnixListener, Box<dyn std::error::Error>> {
    if !path.is_absolute() {
        return Err("socket path must be absolute".into());
    }
    let parent = path.parent().ok_or("missing socket directory")?;
    let meta = fs::symlink_metadata(parent)?;
    if !meta.is_dir() || meta.permissions().mode() & 0o027 != 0 {
        return Err("socket directory must deny group write and all other access".into());
    }
    // Operator creates a trusted directory; never remove an arbitrary stale path.
    let listener = UnixListener::bind(path)?;
    fs::set_permissions(path, fs::Permissions::from_mode(0o660))?;
    Ok(listener)
}

async fn run() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args == ["--help"] {
        eprintln!("Usage: zalo-daemon --personal-snapshot | --fixture | --oa");
        eprintln!("Set ZALO_SOCKET, ZALO_CLIENT_UID, ZALO_ACCOUNT_ID and ZALO_ALLOWED_IDS.");
        return Ok(());
    }
    if args != ["--fixture"] && args != ["--oa"] && args != ["--personal-snapshot"] {
        return Err("choose explicit provider mode; use --help".into());
    }
    let socket = PathBuf::from(env_required("ZALO_SOCKET")?);
    let uid: u32 = env_required("ZALO_CLIENT_UID")?.parse()?;
    let account = env_required("ZALO_ACCOUNT_ID")?;
    let allowed = parse_allowlist(&env_required("ZALO_ALLOWED_IDS")?).ok_or("invalid allowlist")?;
    if !valid_id(&account) || allowed.iter().any(|id| id == &account) {
        return Err("invalid account configuration".into());
    }
    let fixture = args == ["--fixture"];
    let personal = args == ["--personal-snapshot"];
    let provider = if fixture {
        Provider::Fixture
    } else if personal {
        if std::env::var_os("ZALO_CACHE_DIR").is_some()
            || std::env::var_os("ZALO_CACHE_KEY_FILE").is_some()
        {
            return Err("personal snapshot is memory-only; cache must be disabled".into());
        }
        let path = PathBuf::from(env_required("ZALO_PERSONAL_SNAPSHOT_FILE")?);
        Provider::Personal(Snapshot::load(&path, &account, &allowed)?)
    } else {
        let token = match (
            std::env::var_os("ZALO_OA_TOKEN_FILE"),
            std::env::var_os("ZALO_VAULT_DIR"),
            std::env::var_os("ZALO_VAULT_KEY_FILE"),
        ) {
            (Some(path), None, None) => load_token_file(PathBuf::from(path))?,
            (None, Some(dir), Some(key)) => {
                let key = load_key_file(Path::new(&key))?;
                let vault = Vault::open(Path::new(&dir), &key, &account)?;
                vault.token()?.ok_or("vault has no token")?
            }
            _ => return Err("choose exactly one OA token source".into()),
        };
        Provider::Oa(OaClient::new(token, &account)?)
    };
    let source = if fixture { Source::Fixture } else { Source::Oa };
    let cache = match (
        std::env::var_os("ZALO_CACHE_DIR"),
        std::env::var_os("ZALO_CACHE_KEY_FILE"),
    ) {
        (None, None) => None,
        (Some(dir), Some(key)) => Some(Cache::open(
            Path::new(&dir),
            Path::new(&key),
            &account,
            allowed.clone(),
            source,
        )?),
        _ => return Err("cache configuration incomplete".into()),
    };
    let core = Arc::new(Core {
        account,
        policy: Policy::new(allowed.clone()),
        allowed,
        provider,
        cache,
    });
    let listener = bind(&socket)?;
    let slots = Arc::new(Semaphore::new(8));
    // No public listener. Every accepted stream is checked against a pinned OS UID.
    loop {
        let (stream, _) = listener.accept().await?;
        if verify_peer(&stream, uid).is_err() {
            continue;
        }
        let Ok(permit) = slots.clone().try_acquire_owned() else {
            // Do not spawn unbounded tasks, even for authenticated peers.
            drop(stream);
            continue;
        };
        let core = core.clone();
        tokio::spawn(async move {
            let _permit = permit;
            serve_one(stream, core).await;
        });
        // Yield for other tasks under a continuous connection flood.
        tokio::task::yield_now().await;
    }
}

#[tokio::main]
async fn main() {
    if let Err(error) = run().await {
        eprintln!("zalo-daemon startup/accept failed: {error}");
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn core() -> Core {
        Core {
            account: "7".into(),
            allowed: vec!["8".into()],
            policy: Policy::new(vec!["8".into()]),
            provider: Provider::Fixture,
            cache: None,
        }
    }

    #[tokio::test]
    async fn cross_account_and_conversation_denied() {
        let core = core();
        for (account, conversation) in [("9", "8"), ("7", "9")] {
            assert_eq!(
                core.handle(Request::Read {
                    account_id: account.into(),
                    conversation_id: conversation.into(),
                    offset: 0,
                    limit: 1,
                })
                .await,
                Reply::error(ErrorCode::AccessDenied)
            );
        }
    }

    #[tokio::test]
    async fn fixture_pagination_and_bound() {
        let core = core();
        assert_eq!(
            core.handle(Request::Read {
                account_id: "7".into(),
                conversation_id: "8".into(),
                offset: 1,
                limit: 1,
            })
            .await,
            Reply::ok(json!({
                "source":"synthetic_fixture",
                "messages":[{"id":"fixture-2","text":"No live Zalo connection"}]
            }))
        );
        assert_eq!(
            core.handle(Request::Read {
                account_id: "7".into(),
                conversation_id: "8".into(),
                offset: 0,
                limit: 11,
            })
            .await,
            Reply::error(ErrorCode::InvalidRequest)
        );
    }
}
