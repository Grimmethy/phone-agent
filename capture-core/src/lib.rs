//! Capture core: one capture record is kept in local storage first.
//! This crate holds the record type and its local store only.

pub mod store;

pub use store::{Store, StoreError};

use serde::{Deserialize, Serialize};

/// One capture: what was captured, when, and from which app.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CaptureRecord {
    /// Plain file name used as the record key. Must not contain path parts.
    pub id: String,
    /// Capture time in milliseconds since the Unix epoch.
    pub time_ms: u64,
    /// Name of the app the capture came from.
    pub app: String,
    /// Link captured with the record, if any.
    pub link: Option<String>,
    /// Path to the voice clip, if any.
    pub voice_path: Option<String>,
    /// Typed text, if any.
    pub typed_text: Option<String>,
    /// Path to the screenshot, if any.
    pub screenshot_path: Option<String>,
    /// User tags.
    pub tags: Vec<String>,
}
