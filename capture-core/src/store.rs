use std::fs::{self, File};
use std::io::Write;
use std::path::{Component, Path, PathBuf};

use crate::CaptureRecord;

/// Errors from the local store. Error text carries the kind and the id only,
/// never record fields, voice contents or screenshot contents.
#[derive(Debug)]
pub enum StoreError {
    /// The id is not a plain file name.
    InvalidId,
    /// Reading or writing the record file failed.
    Io { id: String, source: std::io::Error },
    /// The record could not be encoded.
    Encode { id: String, source: serde_json::Error },
    /// The record file could not be decoded.
    Decode { id: String, source: serde_json::Error },
}

impl std::fmt::Display for StoreError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            StoreError::InvalidId => write!(f, "invalid capture id"),
            StoreError::Io { id, source } => {
                write!(f, "capture {id}: file error ({:?})", source.kind())
            }
            StoreError::Encode { id, .. } => write!(f, "capture {id}: encode error"),
            StoreError::Decode { id, .. } => write!(f, "capture {id}: decode error"),
        }
    }
}

impl std::error::Error for StoreError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            StoreError::InvalidId => None,
            StoreError::Io { source, .. } => Some(source),
            StoreError::Encode { source, .. } => Some(source),
            StoreError::Decode { source, .. } => Some(source),
        }
    }
}

/// Local store of capture records under a caller-supplied root folder.
/// Records are written to `<root>/pending/<id>.json`.
#[derive(Debug, Clone)]
pub struct Store {
    root: PathBuf,
}

impl Store {
    /// Create a store rooted at the folder the caller supplies.
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Store { root: root.into() }
    }

    /// Write one record atomically: temp file, fsync, rename, then fsync the folder.
    pub fn persist(&self, rec: &CaptureRecord) -> Result<(), StoreError> {
        check_id(&rec.id)?;
        let id = rec.id.clone();
        let dir = self.root.join("pending");
        fs::create_dir_all(&dir).map_err(|e| io_err(&id, e))?;

        let bytes = serde_json::to_vec(rec).map_err(|e| StoreError::Encode {
            id: id.clone(),
            source: e,
        })?;

        let tmp = dir.join(format!(".{}.json.tmp", id));
        let fin = dir.join(format!("{}.json", id));

        let written = write_synced(&tmp, &bytes).and_then(|_| fs::rename(&tmp, &fin));
        if let Err(e) = written {
            let _ = fs::remove_file(&tmp);
            return Err(io_err(&id, e));
        }

        File::open(&dir)
            .and_then(|d| d.sync_all())
            .map_err(|e| io_err(&id, e))?;
        Ok(())
    }

    /// Read one record back by id.
    pub fn load(&self, id: &str) -> Result<CaptureRecord, StoreError> {
        check_id(id)?;
        let path = self.root.join("pending").join(format!("{}.json", id));
        let bytes = fs::read(&path).map_err(|e| io_err(id, e))?;
        serde_json::from_slice(&bytes).map_err(|e| StoreError::Decode {
            id: id.to_string(),
            source: e,
        })
    }
}

fn io_err(id: &str, source: std::io::Error) -> StoreError {
    StoreError::Io {
        id: id.to_string(),
        source,
    }
}

fn write_synced(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let mut f = File::create(path)?;
    f.write_all(bytes)?;
    f.sync_all()
}

/// Refuse any id that is not a single plain file name.
fn check_id(id: &str) -> Result<(), StoreError> {
    if id.is_empty() || id == "." || id == ".." {
        return Err(StoreError::InvalidId);
    }
    if id.contains('/') || id.contains('\\') || id.contains('\0') {
        return Err(StoreError::InvalidId);
    }
    let mut parts = Path::new(id).components();
    match (parts.next(), parts.next()) {
        (Some(Component::Normal(name)), None) if name == id => Ok(()),
        _ => Err(StoreError::InvalidId),
    }
}
