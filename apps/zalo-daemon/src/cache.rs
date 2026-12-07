use std::{
    path::Path,
    sync::{Arc, Mutex},
    time::{Duration, SystemTime, UNIX_EPOCH},
};
use tokio::{sync::Semaphore, task, time};
use zalo_ipc::ErrorCode;
use zalo_storage::{AuditOperation, AuditOutcome, Message, Source, Store, load_key_file};

pub struct Cache {
    store: Arc<Mutex<Store>>,
    slot: Arc<Semaphore>,
}

fn clock_ms() -> Result<i64, ErrorCode> {
    let duration = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|_| ErrorCode::StorageUnavailable)?;
    i64::try_from(duration.as_millis()).map_err(|_| ErrorCode::StorageUnavailable)
}

impl Cache {
    pub fn open(
        dir: &Path,
        key_file: &Path,
        account: &str,
        allowed: Vec<String>,
        source: Source,
    ) -> Result<Arc<Self>, Box<dyn std::error::Error>> {
        let key = load_key_file(key_file)?;
        let store = Store::open_scoped(dir, &key, account, allowed, 86_400_000, source)?;
        store.purge_expired(clock_ms().map_err(|_| "system clock unavailable")?)?;
        let cache = Arc::new(Self {
            store: Arc::new(Mutex::new(store)),
            slot: Arc::new(Semaphore::new(1)),
        });
        let weak = Arc::downgrade(&cache);
        tokio::spawn(async move {
            let mut interval = time::interval(Duration::from_secs(60));
            interval.set_missed_tick_behavior(time::MissedTickBehavior::Skip);
            interval.tick().await;
            loop {
                interval.tick().await;
                let Some(cache) = weak.upgrade() else {
                    break;
                };
                if cache
                    .run(|store, now| store.purge_expired(now))
                    .await
                    .is_err()
                {
                    // Bounded metadata only; no messages, paths, keys or upstream errors.
                    eprintln!("cache maintenance unavailable");
                }
            }
        });
        Ok(cache)
    }

    async fn run<T, F>(&self, operation: F) -> Result<T, ErrorCode>
    where
        T: Send + 'static,
        F: FnOnce(&mut Store, i64) -> Result<T, zalo_storage::Error> + Send + 'static,
    {
        // Keep permit inside the blocking task: timeout/cancellation cannot
        // release it early and grow an unbounded SQLite work queue.
        let permit = self
            .slot
            .clone()
            .try_acquire_owned()
            .map_err(|_| ErrorCode::Busy)?;
        let store = self.store.clone();
        task::spawn_blocking(move || {
            let _permit = permit;
            let mut store = store.lock().map_err(|_| ErrorCode::StorageUnavailable)?;
            operation(&mut store, clock_ms()?).map_err(|_| ErrorCode::StorageUnavailable)
        })
        .await
        .map_err(|_| ErrorCode::StorageUnavailable)?
    }

    pub async fn audit(
        &self,
        operation: AuditOperation,
        outcome: AuditOutcome,
    ) -> Result<(), ErrorCode> {
        self.run(move |store, now| store.audit(operation, outcome, now))
            .await
    }

    pub async fn record(&self, conversation: String, rows: Vec<Message>) -> Result<(), ErrorCode> {
        self.run(move |store, now| {
            store.purge_expired(now)?;
            store.put(&conversation, &rows, now)?;
            store.audit(AuditOperation::Read, AuditOutcome::Allowed, now)
        })
        .await
    }

    pub async fn search(
        &self,
        conversation: String,
        phrase: String,
        limit: u32,
    ) -> Result<Vec<Message>, ErrorCode> {
        self.run(move |store, now| {
            let rows = store.search(&conversation, &phrase, limit, now)?;
            store.audit(AuditOperation::Search, AuditOutcome::Allowed, now)?;
            Ok(rows)
        })
        .await
    }
}
