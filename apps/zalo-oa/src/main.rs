#![forbid(unsafe_code)]

use std::{fs::File, io::Read, path::PathBuf};
use zalo_provider_oa::{MAX_PAGE, OaClient, parse_id};
use zeroize::Zeroizing;

const MAX_TOKEN: u64 = 8192;

fn token_from_file(path: PathBuf) -> Result<Zeroizing<String>, &'static str> {
    let file = File::open(path).map_err(|_| "cannot open token file")?;
    let metadata = file.metadata().map_err(|_| "cannot inspect token file")?;
    if !metadata.is_file() || metadata.len() > MAX_TOKEN {
        return Err("invalid token file");
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if metadata.permissions().mode() & 0o077 != 0 {
            return Err("token file must not be accessible to group or others");
        }
    }
    #[cfg(not(unix))]
    {
        return Err("this token file loader currently requires Unix permissions");
    }
    #[cfg(unix)]
    {
        let mut raw = Zeroizing::new(String::new());
        file.take(MAX_TOKEN + 1)
            .read_to_string(&mut raw)
            .map_err(|_| "cannot read token file")?;
        if raw.len() as u64 > MAX_TOKEN {
            return Err("token file too large");
        }
        Ok(Zeroizing::new(
            raw.trim_end_matches(['\r', '\n']).to_owned(),
        ))
    }
}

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
    let token = token_from_file(PathBuf::from(env_required("ZALO_OA_TOKEN_FILE")?))?;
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
