use crate::{Error, Result};
use std::{
    fs::{self, File},
    io::Read,
    os::unix::fs::{MetadataExt, PermissionsExt},
    path::Path,
};
use zeroize::Zeroizing;

/// Trusted operator directory required. Accept exactly 32 raw random bytes.
/// No environment value, command-line secret, symlink or group-readable key.
pub fn load_key_file(path: &Path) -> Result<Zeroizing<[u8; 32]>> {
    if !path.is_absolute() {
        return Err(Error::InvalidPermissions);
    }
    let parent = path.parent().ok_or(Error::InvalidPermissions)?;
    let dir = fs::symlink_metadata(parent).map_err(|_| Error::InvalidPermissions)?;
    let before = fs::symlink_metadata(path).map_err(|_| Error::InvalidPermissions)?;
    if !dir.is_dir()
        || dir.permissions().mode() & 0o077 != 0
        || !before.is_file()
        || before.permissions().mode() & 0o077 != 0
        || before.uid() != dir.uid()
        || before.nlink() != 1
        || before.len() != 32
    {
        return Err(Error::InvalidPermissions);
    }
    let mut file = File::open(path).map_err(|_| Error::InvalidPermissions)?;
    let after = file.metadata().map_err(|_| Error::InvalidPermissions)?;
    if before.dev() != after.dev()
        || before.ino() != after.ino()
        || !after.is_file()
        || after.permissions().mode() & 0o077 != 0
        || after.nlink() != 1
        || after.uid() != dir.uid()
        || after.len() != 32
    {
        return Err(Error::InvalidPermissions);
    }
    let mut key = Zeroizing::new([0_u8; 32]);
    file.read_exact(&mut *key)
        .map_err(|_| Error::InvalidInput)?;
    let mut extra = Zeroizing::new([0_u8; 1]);
    if file.read(&mut *extra).map_err(|_| Error::InvalidInput)? != 0
        || key.iter().all(|byte| *byte == 0)
    {
        return Err(Error::InvalidInput);
    }
    Ok(key)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_invalid_key_files() {
        let dir = tempfile::tempdir().unwrap();
        fs::set_permissions(dir.path(), fs::Permissions::from_mode(0o700)).unwrap();
        let path = dir.path().join("key");
        fs::write(&path, [9_u8; 32]).unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o600)).unwrap();
        assert_eq!(*load_key_file(&path).unwrap(), [9_u8; 32]);
        fs::set_permissions(&path, fs::Permissions::from_mode(0o644)).unwrap();
        assert!(load_key_file(&path).is_err());
        fs::set_permissions(&path, fs::Permissions::from_mode(0o600)).unwrap();
        fs::write(&path, [0_u8; 32]).unwrap();
        assert!(load_key_file(&path).is_err());
        fs::write(&path, [9_u8; 31]).unwrap();
        assert!(load_key_file(&path).is_err());
        fs::write(&path, [9_u8; 32]).unwrap();
        let link = dir.path().join("link");
        std::os::unix::fs::symlink(&path, &link).unwrap();
        assert!(load_key_file(&link).is_err());
        fs::hard_link(&path, dir.path().join("hardlink")).unwrap();
        assert!(load_key_file(&path).is_err());
    }
}
