use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

/// Asset document model representing uploaded documents for an asset
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct AssetDocument {
    pub id: Uuid,
    pub asset_id: Uuid,
    pub filename: String,
    pub file_type: String,
    pub file_size: i64,
    pub ipfs_cid: String,
    pub encryption_key_hash: String,
    pub uploaded_at: DateTime<Utc>,
}

/// Allowed document file types
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AllowedFileType {
    Pdf,
    Docx,
    Jpg,
    Png,
}

impl AllowedFileType {
    /// Get all allowed file extensions
    pub fn allowed_extensions() -> Vec<&'static str> {
        vec!["pdf", "docx", "jpg", "jpeg", "png"]
    }

    /// Get all allowed MIME types
    pub fn allowed_mime_types() -> Vec<&'static str> {
        vec![
            "application/pdf",
            "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
            "image/jpeg",
            "image/png",
        ]
    }

    /// Check if a file extension is allowed
    pub fn is_extension_allowed(extension: &str) -> bool {
        Self::allowed_extensions()
            .iter()
            .any(|&ext| ext.eq_ignore_ascii_case(extension))
    }

    /// Check if a MIME type is allowed
    pub fn is_mime_type_allowed(mime_type: &str) -> bool {
        Self::allowed_mime_types()
            .iter()
            .any(|&mt| mt.eq_ignore_ascii_case(mime_type))
    }

    /// Parse file type from extension
    pub fn from_extension(extension: &str) -> Option<Self> {
        match extension.to_lowercase().as_str() {
            "pdf" => Some(Self::Pdf),
            "docx" => Some(Self::Docx),
            "jpg" | "jpeg" => Some(Self::Jpg),
            "png" => Some(Self::Png),
            _ => None,
        }
    }

    /// Get the canonical file type string
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Pdf => "PDF",
            Self::Docx => "DOCX",
            Self::Jpg => "JPG",
            Self::Png => "PNG",
        }
    }
}

/// Document upload request
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UploadDocumentRequest {
    pub filename: String,
    pub file_type: String,
    pub file_size: i64,
    pub file_data: Vec<u8>,
}

/// Document upload response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DocumentResponse {
    pub id: String,
    pub asset_id: String,
    pub filename: String,
    pub file_type: String,
    pub file_size: i64,
    pub ipfs_cid: String,
    pub uploaded_at: String,
}

impl From<AssetDocument> for DocumentResponse {
    fn from(doc: AssetDocument) -> Self {
        Self {
            id: doc.id.to_string(),
            asset_id: doc.asset_id.to_string(),
            filename: doc.filename,
            file_type: doc.file_type,
            file_size: doc.file_size,
            ipfs_cid: doc.ipfs_cid,
            uploaded_at: doc.uploaded_at.to_rfc3339(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_allowed_extensions() {
        let extensions = AllowedFileType::allowed_extensions();
        assert!(extensions.contains(&"pdf"));
        assert!(extensions.contains(&"docx"));
        assert!(extensions.contains(&"jpg"));
        assert!(extensions.contains(&"jpeg"));
        assert!(extensions.contains(&"png"));
    }

    #[test]
    fn test_is_extension_allowed() {
        assert!(AllowedFileType::is_extension_allowed("pdf"));
        assert!(AllowedFileType::is_extension_allowed("PDF"));
        assert!(AllowedFileType::is_extension_allowed("docx"));
        assert!(AllowedFileType::is_extension_allowed("jpg"));
        assert!(AllowedFileType::is_extension_allowed("jpeg"));
        assert!(AllowedFileType::is_extension_allowed("png"));
        assert!(!AllowedFileType::is_extension_allowed("txt"));
        assert!(!AllowedFileType::is_extension_allowed("exe"));
    }

    #[test]
    fn test_is_mime_type_allowed() {
        assert!(AllowedFileType::is_mime_type_allowed("application/pdf"));
        assert!(AllowedFileType::is_mime_type_allowed(
            "application/vnd.openxmlformats-officedocument.wordprocessingml.document"
        ));
        assert!(AllowedFileType::is_mime_type_allowed("image/jpeg"));
        assert!(AllowedFileType::is_mime_type_allowed("image/png"));
        assert!(!AllowedFileType::is_mime_type_allowed("text/plain"));
        assert!(!AllowedFileType::is_mime_type_allowed("application/octet-stream"));
    }

    #[test]
    fn test_from_extension() {
        assert_eq!(
            AllowedFileType::from_extension("pdf"),
            Some(AllowedFileType::Pdf)
        );
        assert_eq!(
            AllowedFileType::from_extension("PDF"),
            Some(AllowedFileType::Pdf)
        );
        assert_eq!(
            AllowedFileType::from_extension("docx"),
            Some(AllowedFileType::Docx)
        );
        assert_eq!(
            AllowedFileType::from_extension("jpg"),
            Some(AllowedFileType::Jpg)
        );
        assert_eq!(
            AllowedFileType::from_extension("jpeg"),
            Some(AllowedFileType::Jpg)
        );
        assert_eq!(
            AllowedFileType::from_extension("png"),
            Some(AllowedFileType::Png)
        );
        assert_eq!(AllowedFileType::from_extension("txt"), None);
    }

    #[test]
    fn test_as_str() {
        assert_eq!(AllowedFileType::Pdf.as_str(), "PDF");
        assert_eq!(AllowedFileType::Docx.as_str(), "DOCX");
        assert_eq!(AllowedFileType::Jpg.as_str(), "JPG");
        assert_eq!(AllowedFileType::Png.as_str(), "PNG");
    }
}
