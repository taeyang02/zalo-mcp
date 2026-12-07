#![forbid(unsafe_code)]

//! Read-only adapter for publicly documented, authorized OA OpenAPI.
//! No private Personal protocol, cookies, refresh tokens or arbitrary URL tools.

mod token;
pub use token::load_token_file;

use reqwest::{Client, header::HeaderValue, redirect::Policy};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{fmt, time::Duration};
use zeroize::Zeroizing;

const ROOT: &str = "https://openapi.zalo.me/v2.0/oa/";
const MAX_BODY: usize = 512 * 1024;
pub const MAX_PAGE: u32 = 10;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    InvalidToken,
    InvalidId,
    InvalidPage,
    Transport,
    Http(u16),
    TooLarge,
    Protocol,
    Api(i64),
    AccountMismatch,
    ConversationMismatch,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Errors never include upstream strings, headers, URLs or body content.
        write!(f, "{self:?}")
    }
}

impl std::error::Error for Error {}

#[derive(Serialize, Debug, PartialEq, Eq)]
pub struct Account {
    pub id: String,
    pub name: String,
}

#[derive(Serialize, Debug, PartialEq, Eq)]
pub struct Message {
    pub id: String,
    pub timestamp_ms: u64,
    pub direction: &'static str,
    pub kind: String,
    pub text: Option<String>,
}

#[derive(Deserialize)]
struct Envelope {
    error: i64,
    data: Option<Value>,
}

#[derive(Clone, Copy)]
enum Route {
    Account,
    History,
}

impl Route {
    fn url(self) -> String {
        format!(
            "{ROOT}{}",
            match self {
                Self::Account => "getoa",
                Self::History => "conversation",
            }
        )
    }
}

pub struct OaClient {
    client: Client,
    token: HeaderValue,
    expected_account: u64,
}

/// Parse a canonical, positive signed-64-bit decimal ID without losing precision.
pub fn parse_id(s: &str) -> Result<u64, Error> {
    let n: u64 = s.parse().map_err(|_| Error::InvalidId)?;
    if n == 0 || n > i64::MAX as u64 || n.to_string() != s {
        return Err(Error::InvalidId);
    }
    Ok(n)
}

fn wire_id(v: &Value) -> Result<u64, Error> {
    match v {
        Value::String(s) => parse_id(s),
        Value::Number(n) => parse_id(&n.to_string()),
        _ => Err(Error::InvalidId),
    }
}

fn unpack(body: &[u8]) -> Result<Value, Error> {
    if body.len() > MAX_BODY {
        return Err(Error::TooLarge);
    }
    let envelope: Envelope = serde_json::from_slice(body).map_err(|_| Error::Protocol)?;
    if envelope.error != 0 {
        return Err(Error::Api(envelope.error));
    }
    envelope.data.ok_or(Error::Protocol)
}

fn decode_account(data: &Value, expected: u64) -> Result<Account, Error> {
    // The published example uses oaid; the field table uses oa_id.
    let id = match (data.get("oaid"), data.get("oa_id")) {
        (Some(a), Some(b)) if wire_id(a)? == wire_id(b)? => wire_id(a)?,
        (Some(_), Some(_)) => return Err(Error::Protocol),
        (Some(a), None) | (None, Some(a)) => wire_id(a)?,
        _ => return Err(Error::Protocol),
    };
    if id != expected {
        return Err(Error::AccountMismatch);
    }
    let name = data
        .get("name")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty() && s.len() <= 1024)
        .ok_or(Error::Protocol)?;
    Ok(Account {
        id: id.to_string(),
        name: name.into(),
    })
}

fn page(user: u64, offset: u32, count: u32) -> Result<String, Error> {
    if !(1..=MAX_PAGE).contains(&count) || offset > 100_000 {
        return Err(Error::InvalidPage);
    }
    Ok(json!({"user_id": user, "offset": offset, "count": count}).to_string())
}

fn decode_history(
    data: &Value,
    account: u64,
    user: u64,
    count: u32,
) -> Result<Vec<Message>, Error> {
    let rows = data.as_array().ok_or(Error::Protocol)?;
    if rows.len() > count as usize {
        return Err(Error::Protocol);
    }
    rows.iter()
        .map(|row| {
            let from = wire_id(row.get("from_id").ok_or(Error::Protocol)?)?;
            let to = wire_id(row.get("to_id").ok_or(Error::Protocol)?)?;
            let direction = match row.get("src").and_then(Value::as_u64) {
                Some(0) if from == account && to == user => "outbound",
                Some(1) if from == user && to == account => "inbound",
                _ => return Err(Error::ConversationMismatch),
            };
            let id = row
                .get("message_id")
                .and_then(Value::as_str)
                .filter(|s| !s.is_empty() && s.len() <= 256)
                .ok_or(Error::Protocol)?;
            let timestamp_ms = row
                .get("time")
                .and_then(Value::as_u64)
                .ok_or(Error::Protocol)?;
            let kind = row
                .get("type")
                .and_then(Value::as_str)
                .filter(|s| !s.is_empty() && s.len() <= 64)
                .ok_or(Error::Protocol)?;
            // Do not return media URLs, avatars, location or arbitrary fields.
            let text = if kind == "text" {
                Some(
                    row.get("message")
                        .and_then(Value::as_str)
                        .filter(|s| s.len() <= 32 * 1024)
                        .ok_or(Error::Protocol)?
                        .to_owned(),
                )
            } else {
                None
            };
            Ok(Message {
                id: id.into(),
                timestamp_ms,
                direction,
                kind: kind.into(),
                text,
            })
        })
        .collect()
}

impl OaClient {
    pub fn new(token: Zeroizing<String>, expected_account: &str) -> Result<Self, Error> {
        let expected_account = parse_id(expected_account)?;
        if token.is_empty() || token.len() > 8192 || !token.bytes().all(|b| b.is_ascii_graphic()) {
            return Err(Error::InvalidToken);
        }
        let mut header = HeaderValue::from_str(token.as_str()).map_err(|_| Error::InvalidToken)?;
        header.set_sensitive(true);
        let client = Client::builder()
            .https_only(true)
            .no_proxy()
            .redirect(Policy::none())
            .connect_timeout(Duration::from_secs(5))
            .timeout(Duration::from_secs(15))
            .build()
            .map_err(|_| Error::Transport)?;
        Ok(Self {
            client,
            token: header,
            expected_account,
        })
    }

    async fn get(&self, route: Route, query: Option<String>) -> Result<Value, Error> {
        let mut request = self
            .client
            .get(route.url())
            .header("access_token", self.token.clone());
        if let Some(data) = query {
            request = request.query(&[("data", data)]);
        }
        let mut response = request.send().await.map_err(|_| Error::Transport)?;
        if !response.status().is_success() {
            return Err(Error::Http(response.status().as_u16()));
        }
        if response
            .content_length()
            .is_some_and(|n| n > MAX_BODY as u64)
        {
            return Err(Error::TooLarge);
        }
        let mut body = Zeroizing::new(Vec::new());
        while let Some(chunk) = response.chunk().await.map_err(|_| Error::Transport)? {
            if chunk.len() > MAX_BODY - body.len() {
                return Err(Error::TooLarge);
            }
            body.extend_from_slice(&chunk);
        }
        unpack(&body)
    }

    pub async fn account(&self) -> Result<Account, Error> {
        let data = self.get(Route::Account, None).await?;
        decode_account(&data, self.expected_account)
    }

    pub async fn history(
        &self,
        user_id: &str,
        offset: u32,
        count: u32,
    ) -> Result<Vec<Message>, Error> {
        let user = parse_id(user_id)?;
        if user == self.expected_account {
            return Err(Error::InvalidId);
        }
        let query = page(user, offset, count)?;
        // Verify the token is for the explicitly configured OA before retrieving
        // any conversation. The response is checked again for exact endpoints.
        self.account().await?;
        let data = self.get(Route::History, Some(query)).await?;
        decode_history(&data, self.expected_account, user, count)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_are_exact_and_canonical() {
        assert_eq!(parse_id("9007199254740993"), Ok(9007199254740993));
        for invalid in [
            "",
            "0",
            "01",
            "+1",
            "-1",
            "1e4",
            " 1",
            "9223372036854775808",
        ] {
            assert_eq!(parse_id(invalid), Err(Error::InvalidId));
        }
        assert_eq!(wire_id(&json!(9007199254740993_u64)), Ok(9007199254740993));
    }

    #[test]
    fn bounds_and_fixed_routes() {
        assert_eq!(
            Route::Account.url(),
            "https://openapi.zalo.me/v2.0/oa/getoa"
        );
        assert_eq!(
            Route::History.url(),
            "https://openapi.zalo.me/v2.0/oa/conversation"
        );
        assert!(page(7, 0, 10).is_ok());
        assert_eq!(page(7, 0, 11), Err(Error::InvalidPage));
        assert_eq!(page(7, 0, 0), Err(Error::InvalidPage));
        assert_eq!(page(7, 100_001, 1), Err(Error::InvalidPage));
    }

    #[test]
    fn history_query_preserves_large_ids() {
        let data = page(9007199254740993, 0, 10).unwrap();
        let request = Client::new()
            .get(Route::History.url())
            .query(&[("data", data.as_str())])
            .build()
            .unwrap();
        let value = request.url().query_pairs().next().unwrap();
        assert_eq!(value.0, "data");
        assert_eq!(value.1, data);
    }

    #[test]
    fn rejects_bad_or_oversized_envelopes() {
        assert_eq!(
            unpack(br#"{"error":-42,"data":{"secret":"do not log"}}"#),
            Err(Error::Api(-42))
        );
        assert_eq!(unpack(br#"{"data":[]}"#), Err(Error::Protocol));
        assert_eq!(unpack(br#"{"error":0}"#), Err(Error::Protocol));
        assert_eq!(unpack(&vec![b'x'; MAX_BODY + 1]), Err(Error::TooLarge));
    }

    #[test]
    fn account_binding() {
        assert_eq!(
            decode_account(&json!({"oaid":"7","name":"Demo"}), 7)
                .unwrap()
                .id,
            "7"
        );
        assert_eq!(
            decode_account(&json!({"oa_id":7,"name":"Demo"}), 8),
            Err(Error::AccountMismatch)
        );
        assert_eq!(
            decode_account(&json!({"oaid":"7","oa_id":8,"name":"Demo"}), 7),
            Err(Error::Protocol)
        );
    }

    #[test]
    fn rejects_wrong_conversation_and_redacts_media() {
        let row = json!({"from_id":"8","to_id":"7","src":1,"message_id":"m1","time":10,
                         "type":"photo","url":"https://example.invalid/private","message":"hidden"});
        let messages = decode_history(&json!([row.clone()]), 7, 8, 1).unwrap();
        assert_eq!(messages[0].text, None);
        assert!(
            !serde_json::to_string(&messages)
                .unwrap()
                .contains("example.invalid")
        );
        assert_eq!(
            decode_history(&json!([row.clone()]), 7, 9, 1),
            Err(Error::ConversationMismatch)
        );
        assert_eq!(
            decode_history(&json!([row.clone(), row]), 7, 8, 1),
            Err(Error::Protocol)
        );
    }
}
