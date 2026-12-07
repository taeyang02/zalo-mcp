use std::{fs::File, io::Read, path::PathBuf};
use zeroize::Zeroizing;

const MAX_TOKEN: u64 = 8192;

pub fn load_token_file(path: PathBuf) -> Result<Zeroizing<String>, &'static str> {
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

