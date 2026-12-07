#![forbid(unsafe_code)]

use rmcp::{
    ServiceExt, handler::server::wrapper::Parameters, schemars, tool, tool_router, transport::stdio,
};
use serde::Deserialize;
use serde_json::json;
use zalo_policy::{Action, Policy};

#[derive(Clone)]
struct OfflineServer {
    policy: Policy,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
struct ReadParams {
    conversation_id: String,
    limit: u32,
}

#[tool_router(server_handler)]
impl OfflineServer {
    #[tool(description = "Return the actual integration state. No live Zalo account is connected.")]
    fn zalo_status(&self) -> String {
        json!({"mode":"offline_fixture","connected":false,"writes_enabled":false}).to_string()
    }

    #[tool(description = "List explicitly allowed synthetic conversations. No live Zalo data.")]
    fn zalo_list_conversations(&self) -> String {
        let visible = self.policy.authorize(Action::Read, "fixture-demo");
        let conversations = if visible {
            json!([{"id":"fixture-demo","name":"Synthetic demo conversation"}])
        } else {
            json!([])
        };
        json!({"source":"synthetic_fixture","conversations":conversations}).to_string()
    }

    #[tool(
        description = "Read synthetic messages only, subject to an exact conversation allowlist."
    )]
    fn zalo_read_messages(&self, Parameters(params): Parameters<ReadParams>) -> String {
        if !Policy::permits_limit(params.limit) {
            return json!({"ok":false,"error":"invalid_limit"}).to_string();
        }
        if !self.policy.authorize(Action::Read, &params.conversation_id) {
            return json!({"ok":false,"error":"access_denied"}).to_string();
        }
        let messages = [
            json!({"id":"demo-1","text":"Synthetic message for local testing."}),
            json!({"id":"demo-2","text":"No connection to a real Zalo account."}),
        ];
        let messages: Vec<_> = messages.into_iter().take(params.limit as usize).collect();
        json!({"ok":true,"source":"synthetic_fixture","messages":messages}).to_string()
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let allowed = match args.as_slice() {
        [] => vec![],
        [flag] if flag == "--demo" => vec!["fixture-demo".into()],
        _ => {
            eprintln!("Usage: zalo-mcp [--demo]");
            std::process::exit(2);
        }
    };
    let server = OfflineServer {
        policy: Policy::new(allowed),
    };
    let service = server.serve(stdio()).await?;
    service.waiting().await?;
    Ok(())
}
