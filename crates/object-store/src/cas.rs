//! Content-addressed blob store (briefing §9).
//!
//! Blobs are stored on the filesystem under a fanned-out path keyed by their
//! BLAKE3 hash. Benefits: dedup, immutable versions, integrity checks, safe
//! caching. Large binaries never go inside SQLite.
//!
//! ```text
//! data/blobs/ab/cd/<blake3-hex>
//! ```

use pos_common::{BlobHash, CoreError, Result};
use std::path::{Path, PathBuf};

pub struct Cas {
    root: PathBuf,
}

impl Cas {
    pub fn new(root: impl AsRef<Path>) -> Result<Self> {
        let root = root.as_ref().to_path_buf();
        std::fs::create_dir_all(&root).map_err(|e| CoreError::Io(e.to_string()))?;
        Ok(Self { root })
    }

    /// Hash `bytes`, write them if not already present, return the address.
    pub fn put(&self, bytes: &[u8]) -> Result<BlobHash> {
        let hex = blake3::hash(bytes).to_hex().to_string();
        let hash = BlobHash::from_digest(&hex);
        let path = self.path_for(&hex);
        if !path.exists() {
            if let Some(parent) = path.parent() {
                std::fs::create_dir_all(parent).map_err(|e| CoreError::Io(e.to_string()))?;
            }
            // Write to a temp file then rename for atomicity.
            let tmp = path.with_extension("tmp");
            std::fs::write(&tmp, bytes).map_err(|e| CoreError::Io(e.to_string()))?;
            std::fs::rename(&tmp, &path).map_err(|e| CoreError::Io(e.to_string()))?;
        }
        Ok(hash)
    }

    /// Read a blob by address, verifying integrity.
    pub fn get(&self, hash: &BlobHash) -> Result<Vec<u8>> {
        let hex = hash.digest();
        let path = self.path_for(hex);
        let bytes = std::fs::read(&path)
            .map_err(|_| CoreError::NotFound(format!("blob {hash}")))?;
        let actual = blake3::hash(&bytes).to_hex().to_string();
        if actual != hex {
            return Err(CoreError::Storage(format!(
                "blob integrity check failed for {hash}"
            )));
        }
        Ok(bytes)
    }

    pub fn exists(&self, hash: &BlobHash) -> bool {
        self.path_for(hash.digest()).exists()
    }

    fn path_for(&self, hex: &str) -> PathBuf {
        let (a, b) = (&hex[0..2], &hex[2..4]);
        self.root.join(a).join(b).join(hex)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn put_is_content_addressed_and_deduplicates() {
        let dir = tempfile::tempdir().unwrap();
        let cas = Cas::new(dir.path()).unwrap();

        let h1 = cas.put(b"hello personalos").unwrap();
        let h2 = cas.put(b"hello personalos").unwrap();
        assert_eq!(h1, h2, "same content -> same address");

        let got = cas.get(&h1).unwrap();
        assert_eq!(got, b"hello personalos");

        let other = cas.put(b"different").unwrap();
        assert_ne!(h1, other);
    }
}
