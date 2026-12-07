//! User-supplied local text snapshots, not a Zalo protocol.
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    collections::HashSet,
    fs::{self, File},
    io::Read,
    os::unix::fs::{MetadataExt, PermissionsExt},
    path::Path,
};
use zalo_ipc::valid_id;
use zeroize::Zeroizing;

const MAX_FILE: usize = 1024 * 1024;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Snapshot {
    version: u32,
    account_id: String,
    conversations: Vec<Conversation>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Conversation {
    id: String,
    title: String,
    kind: Kind,
    messages: Vec<Message>,
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
enum Kind {
    Direct,
    Group,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Message {
    id: String,
    sender: String,
    timestamp_ms: i64,
    text: String,
}

fn label(value: &str, max: usize) -> bool {
    !value.trim().is_empty() && value.len() <= max && !value.chars().any(char::is_control)
}

impl Snapshot {
    pub fn load(path: &Path, account: &str, allowed: &[String]) -> Result<Self, &'static str> {
        if !path.is_absolute() {
            return Err("snapshot path must be absolute");
        }
        let parent = path.parent().ok_or("snapshot directory missing")?;
        let dir = fs::symlink_metadata(parent).map_err(|_| "snapshot directory unavailable")?;
        let before = fs::symlink_metadata(path).map_err(|_| "snapshot unavailable")?;
        if !dir.is_dir()
            || dir.permissions().mode() & 0o077 != 0
            || !before.is_file()
            || before.permissions().mode() & 0o077 != 0
            || before.uid() != dir.uid()
            || before.nlink() != 1
            || before.len() > MAX_FILE as u64
        {
            return Err("unsafe snapshot file");
        }
        let file = File::open(path).map_err(|_| "snapshot unavailable")?;
        let after = file.metadata().map_err(|_| "snapshot unavailable")?;
        if before.dev() != after.dev()
            || before.ino() != after.ino()
            || !after.is_file()
            || after.permissions().mode() & 0o077 != 0
            || after.uid() != dir.uid()
            || after.nlink() != 1
        {
            return Err("unsafe snapshot file");
        }
        let mut bytes = Zeroizing::new(Vec::new());
        file.take(MAX_FILE as u64 + 1)
            .read_to_end(&mut bytes)
            .map_err(|_| "snapshot unavailable")?;
        Self::parse(&bytes, account, allowed)
    }

    fn parse(bytes: &[u8], account: &str, allowed: &[String]) -> Result<Self, &'static str> {
        if bytes.len() > MAX_FILE {
            return Err("snapshot too large");
        }
        let mut snapshot: Self =
            serde_json::from_slice(bytes).map_err(|_| "invalid snapshot schema")?;
        if snapshot.version != 1
            || snapshot.account_id != account
            || !valid_id(account)
            || snapshot.conversations.len() > 256
        {
            return Err("invalid snapshot account or version");
        }
        let mut seen = HashSet::new();
        let mut total = 0_usize;
        for conversation in &mut snapshot.conversations {
            if !valid_id(&conversation.id)
                || conversation.id == account
                || !seen.insert(conversation.id.clone())
                || !allowed.contains(&conversation.id)
                || !label(&conversation.title, 256)
            {
                return Err("snapshot conversation denied or invalid");
            }
            total += conversation.messages.len();
            if total > 4096 {
                return Err("snapshot message count exceeded");
            }
            let mut ids = HashSet::new();
            for message in &conversation.messages {
                if !label(&message.id, 128)
                    || !ids.insert(message.id.clone())
                    || !label(&message.sender, 128)
                    || message.timestamp_ms < 0
                    || message.text.is_empty()
                    || message.text.len() > 4096
                    || message
                        .text
                        .chars()
                        .any(|c| c.is_control() && !matches!(c, '\n' | '\r' | '\t'))
                {
                    return Err("invalid snapshot message");
                }
            }
            conversation.messages.sort_by(|a, b| {
                b.timestamp_ms
                    .cmp(&a.timestamp_ms)
                    .then_with(|| a.id.cmp(&b.id))
            });
        }
        Ok(snapshot)
    }

    pub fn list(&self) -> Vec<Value> {
        self.conversations
            .iter()
            .map(|c| json!({"id":c.id,"title":c.title,"kind":c.kind}))
            .collect()
    }

    fn conversation(&self, id: &str) -> Option<&Conversation> {
        self.conversations.iter().find(|c| c.id == id)
    }

    pub fn read(&self, id: &str, offset: u32, limit: u32) -> Option<Value> {
        let messages: Vec<_> = self
            .conversation(id)?
            .messages
            .iter()
            .skip(offset as usize)
            .take(limit as usize)
            .collect();
        Some(json!({"source":"personal_snapshot","live":false,"messages":messages}))
    }

    pub fn search(&self, id: &str, phrase: &str, limit: u32) -> Option<Value> {
        let phrase = phrase.to_lowercase();
        let messages: Vec<_> = self
            .conversation(id)?
            .messages
            .iter()
            .filter(|message| message.text.to_lowercase().contains(&phrase))
            .take(limit as usize)
            .collect();
        Some(json!({"source":"personal_snapshot","live":false,"messages":messages}))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture() -> Value {
        json!({"version":1,"account_id":"7","conversations":[
            {"id":"8","title":"Example group","kind":"group","messages":[
                {"id":"a","sender":"A","timestamp_ms":1,"text":"first"},
                {"id":"b","sender":"B","timestamp_ms":2,"text":"Họp nhóm"}
            ]}
        ]})
    }

    fn parse(value: Value) -> Result<Snapshot, &'static str> {
        Snapshot::parse(&serde_json::to_vec(&value).unwrap(), "7", &["8".into()])
    }

    #[test]
    fn list_read_search_and_missing() {
        let snapshot = parse(fixture()).unwrap();
        assert_eq!(snapshot.list()[0]["kind"], "group");
        assert_eq!(snapshot.read("8", 0, 1).unwrap()["messages"][0]["id"], "b");
        assert_eq!(snapshot.read("8", 1, 1).unwrap()["messages"][0]["id"], "a");
        assert_eq!(
            snapshot.search("8", "HỌP", 1).unwrap()["messages"][0]["id"],
            "b"
        );
        assert!(snapshot.read("9", 0, 1).is_none());
    }

    #[test]
    fn rejects_wrong_account_unknown_field_and_unapproved_conversation() {
        for (key, value) in [
            ("account_id", json!("9")),
            ("version", json!(2)),
            ("token", json!("x")),
        ] {
            let mut input = fixture();
            input[key] = value;
            assert!(parse(input).is_err());
        }
        let mut input = fixture();
        input["conversations"][0]["id"] = json!("9");
        assert!(parse(input).is_err());
    }

    #[test]
    fn rejects_duplicate_and_oversized_message() {
        let mut input = fixture();
        input["conversations"][0]["messages"][1]["id"] = json!("a");
        assert!(parse(input).is_err());
        let mut input = fixture();
        input["conversations"][0]["messages"][0]["text"] = json!("x".repeat(4097));
        assert!(parse(input).is_err());
        assert!(Snapshot::parse(&vec![0; MAX_FILE + 1], "7", &[]).is_err());
    }
}
