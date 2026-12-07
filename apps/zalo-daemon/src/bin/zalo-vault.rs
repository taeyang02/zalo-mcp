#![forbid(unsafe_code)]

use std::path::{Path, PathBuf};
use zalo_provider_oa::load_token_file;
use zalo_storage::{Vault, load_key_file};

fn required(name: &str) -> Result<String, String> {
    std::env::var(name).map_err(|_| format!("missing configuration: {name}"))
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args == ["--help"] || args.is_empty() {
        eprintln!("Usage: zalo-vault import | clear");
        eprintln!("Set ZALO_VAULT_DIR, ZALO_VAULT_KEY_FILE, ZALO_ACCOUNT_ID.");
        eprintln!("Import also requires ZALO_OA_TOKEN_FILE (owner-only file). No export.");
        return Ok(());
    }
    if args != ["import"] && args != ["clear"] {
        return Err("unsupported command".into());
    }
    let account = required("ZALO_ACCOUNT_ID")?;
    let dir = required("ZALO_VAULT_DIR")?;
    let key_path = required("ZALO_VAULT_KEY_FILE")?;
    let key = load_key_file(Path::new(&key_path))?;
    let vault = Vault::open(Path::new(&dir), &key, &account)?;
    if args == ["import"] {
        let token = load_token_file(PathBuf::from(required("ZALO_OA_TOKEN_FILE")?))?;
        vault.set_token(&token)?;
        println!("vault import complete");
    } else {
        vault.clear()?;
        println!("vault clear complete");
    }
    Ok(())
}

fn main() {
    if let Err(error) = run() {
        eprintln!("zalo-vault: {error}");
        std::process::exit(1);
    }
}
