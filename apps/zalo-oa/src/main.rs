#![forbid(unsafe_code)]

use std::path::PathBuf;
use zalo_provider_oa::{MAX_PAGE, OaClient, load_token_file, parse_id};

fn env_required(name: &str) -> Result<String, String> {
    std::env::var(name).map_err(|_| format!("missing configuration: {name}"))
}

async fn run() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() || args == ["--help"] {
        eprintln!("Usage: zalo-oa account | history USER_ID [OFFSET COUNT]");
        eprintln!(
            "Requires ZALO_OA_ID and ZALO_OA_TOKEN_FILE. History also requires ZALO_OA_ALLOWED_USER_IDS."
        );
        return Ok(());
    }
    let history = match args.as_slice() {
        [command] if command == "account" => None,
        [command, id] if command == "history" => Some((id.as_str(), 0, MAX_PAGE)),
        [command, id, offset, count] if command == "history" => {
            Some((id.as_str(), offset.parse::<u32>()?, count.parse::<u32>()?))
        }
        _ => return Err("invalid arguments; use --help".into()),
    };

    // ACL validation happens before credential load or any network request.
    if let Some((user, offset, count)) = history {
        parse_id(user)?;
        if !(1..=MAX_PAGE).contains(&count) || offset > 100_000 {
            return Err("invalid page bounds".into());
        }
        let allowed = env_required("ZALO_OA_ALLOWED_USER_IDS")?;
        let ids: Vec<&str> = allowed.split(',').collect();
        for id in &ids {
            parse_id(id)?;
        }
        if !ids.contains(&user) {
            return Err("conversation denied".into());
        }
    }
    let expected = env_required("ZALO_OA_ID")?;
    let token = load_token_file(PathBuf::from(env_required("ZALO_OA_TOKEN_FILE")?))?;
    let client = OaClient::new(token, &expected)?;
    let output = match history {
        Some((user, offset, count)) => {
            serde_json::to_value(client.history(user, offset, count).await?)?
        }
        None => serde_json::to_value(client.account().await?)?,
    };
    println!("{}", serde_json::to_string(&output)?);
    Ok(())
}

#[tokio::main]
async fn main() {
    if let Err(error) = run().await {
        eprintln!("zalo-oa: {error}");
        std::process::exit(1);
    }
}
