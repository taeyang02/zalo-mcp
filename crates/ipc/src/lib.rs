#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{io, path::Path, time::Duration};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::UnixStream,
    time::timeout,
};

pub const MAX_REQUEST: usize = 4096;
pub const MAX_RESPONSE: usize = 2 * 1024 * 1024;
pub const DEADLINE: Duration = Duration::from_secs(40);

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "op", rename_all = "snake_case", deny_unknown_fields)]
pub enum Request {
    // Empty struct variant: reject extra fields in internally tagged JSON.
    Status {},
    List {
        account_id: String,
    },
    Read {
        account_id: String,
        conversation_id: String,
        offset: u32,
        limit: u32,
    },
    Search {
        account_id: String,
        conversation_id: String,
        phrase: String,
        limit: u32,
    },
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ErrorCode {
    AccessDenied,
    InvalidRequest,
    ProviderUnavailable,
    Transport,
    Busy,
    StorageUnavailable,
}

#[derive(Debug, Serialize, Deserialize, PartialEq)]
#[serde(tag = "result", rename_all = "snake_case", deny_unknown_fields)]
pub enum Reply {
    Ok { data: Value },
    Err { code: ErrorCode },
}

impl Reply {
    pub fn ok(data: Value) -> Self {
        Self::Ok { data }
    }

    pub fn error(code: ErrorCode) -> Self {
        Self::Err { code }
    }
}

fn invalid() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, "invalid IPC frame")
}

pub async fn read_frame<T: serde::de::DeserializeOwned>(
    stream: &mut UnixStream,
    maximum: usize,
) -> io::Result<T> {
    let len = stream.read_u32().await? as usize;
    if len == 0 || len > maximum {
        return Err(invalid());
    }
    let mut buffer = vec![0; len];
    stream.read_exact(&mut buffer).await?;
    serde_json::from_slice(&buffer).map_err(|_| invalid())
}

pub async fn write_frame<T: Serialize>(
    stream: &mut UnixStream,
    value: &T,
    maximum: usize,
) -> io::Result<()> {
    let bytes = serde_json::to_vec(value).map_err(|_| invalid())?;
    if bytes.is_empty() || bytes.len() > maximum || bytes.len() > u32::MAX as usize {
        return Err(invalid());
    }
    stream.write_u32(bytes.len() as u32).await?;
    stream.write_all(&bytes).await?;
    stream.flush().await
}

pub fn verify_peer(stream: &UnixStream, expected_uid: u32) -> io::Result<()> {
    if stream.peer_cred()?.uid() != expected_uid {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "IPC peer denied",
        ));
    }
    Ok(())
}

pub async fn call(path: &Path, daemon_uid: u32, request: &Request) -> Reply {
    let operation = async {
        let mut stream = UnixStream::connect(path).await?;
        verify_peer(&stream, daemon_uid)?;
        write_frame(&mut stream, request, MAX_REQUEST).await?;
        read_frame::<Reply>(&mut stream, MAX_RESPONSE).await
    };
    match timeout(DEADLINE, operation).await {
        Ok(Ok(reply)) => reply,
        _ => Reply::error(ErrorCode::Transport),
    }
}

/// Canonical positive decimal identifiers with no lossy JS-number conversion.
pub fn valid_id(id: &str) -> bool {
    id.parse::<u64>()
        .is_ok_and(|n| n > 0 && n <= i64::MAX as u64 && n.to_string() == id)
}

/// No wildcard, no whitespace, no empty list entries, maximum 256 IDs.
pub fn parse_allowlist(raw: &str) -> Option<Vec<String>> {
    if raw.is_empty() {
        return Some(Vec::new());
    }
    let ids: Vec<String> = raw.split(',').map(str::to_owned).collect();
    if ids.len() > 256 || ids.iter().any(|id| !valid_id(id)) {
        return None;
    }
    Some(ids)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_and_acl() {
        assert!(valid_id("9007199254740993"));
        for id in ["0", "01", "*", " 1", "-1", "9223372036854775808"] {
            assert!(!valid_id(id));
        }
        assert_eq!(parse_allowlist(""), Some(vec![]));
        assert!(parse_allowlist("8,9").is_some());
        assert!(parse_allowlist("8,*").is_none());
        assert!(parse_allowlist("8,").is_none());
    }

    #[test]
    fn rejects_write_and_extra_fields() {
        for invalid in [
            r#"{"op":"send"}"#,
            r#"{"op":"status","token":"x"}"#,
            r#"{"op":"status","op":"status"}"#,
            r#"{"op":"list","account_id":"7","token":"x"}"#,
            r#"{"op":"list","account_id":"7","account_id":"8"}"#,
            r#"{"op":"read","account_id":"7","conversation_id":"8","offset":0,"limit":1,"extra":true}"#,
            r#"{"op":"read","account_id":"7","conversation_id":"8","offset":0}"#,
        ] {
            assert!(
                serde_json::from_str::<Request>(invalid).is_err(),
                "{invalid}"
            );
        }
        assert_eq!(
            serde_json::from_str::<Request>(r#"{"op":"status"}"#).unwrap(),
            Request::Status {}
        );
    }

    #[tokio::test]
    async fn oversized_frame_is_rejected_before_body() {
        let (mut a, mut b) = UnixStream::pair().unwrap();
        a.write_u32((MAX_REQUEST + 1) as u32).await.unwrap();
        assert_eq!(
            read_frame::<Request>(&mut b, MAX_REQUEST)
                .await
                .unwrap_err()
                .kind(),
            io::ErrorKind::InvalidData
        );
    }

    #[tokio::test]
    async fn peer_uid_must_match() {
        let (a, _) = UnixStream::pair().unwrap();
        let uid = a.peer_cred().unwrap().uid();
        assert!(verify_peer(&a, uid).is_ok());
        assert_eq!(
            verify_peer(&a, uid ^ 1).unwrap_err().kind(),
            io::ErrorKind::PermissionDenied
        );
    }

    #[tokio::test]
    async fn frame_roundtrip() {
        let (mut a, mut b) = UnixStream::pair().unwrap();
        write_frame(&mut a, &Request::Status {}, MAX_REQUEST)
            .await
            .unwrap();
        assert_eq!(
            read_frame::<Request>(&mut b, MAX_REQUEST).await.unwrap(),
            Request::Status {}
        );
    }
}
