use crate::error::AppError;
use crate::models::document::AssetDocument;
use sqlx::PgPool;
use uuid::Uuid;

/// Repository for asset document operations
#[derive(Clone)]
pub struct DocumentRepository {
    pool: PgPool,
}

impl DocumentRepository {
    /// Create a new document repository
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    /// Create a new asset document record
    pub async fn create(
        &self,
        asset_id: Uuid,
        filename: &str,
        file_type: &str,
        file_size: i64,
        ipfs_cid: &str,
        encryption_key_hash: &str,
    ) -> Result<AssetDocument, AppError> {
        let document = sqlx::query_as::<_, AssetDocument>(
            r#"
            INSERT INTO asset_documents (asset_id, filename, file_type, file_size, ipfs_cid, encryption_key_hash)
            VALUES ($1, $2, $3, $4, $5, $6)
            RETURNING id, asset_id, filename, file_type, file_size, ipfs_cid, encryption_key_hash, uploaded_at
            "#,
        )
        .bind(asset_id)
        .bind(filename)
        .bind(file_type)
        .bind(file_size)
        .bind(ipfs_cid)
        .bind(encryption_key_hash)
        .fetch_one(&self.pool)
        .await?;

        Ok(document)
    }

    /// Find all documents for an asset
    pub async fn find_by_asset_id(&self, asset_id: Uuid) -> Result<Vec<AssetDocument>, AppError> {
        let documents = sqlx::query_as::<_, AssetDocument>(
            r#"
            SELECT id, asset_id, filename, file_type, file_size, ipfs_cid, encryption_key_hash, uploaded_at
            FROM asset_documents
            WHERE asset_id = $1
            ORDER BY uploaded_at DESC
            "#,
        )
        .bind(asset_id)
        .fetch_all(&self.pool)
        .await?;

        Ok(documents)
    }

    /// Find a document by ID
    pub async fn find_by_id(&self, id: Uuid) -> Result<Option<AssetDocument>, AppError> {
        let document = sqlx::query_as::<_, AssetDocument>(
            r#"
            SELECT id, asset_id, filename, file_type, file_size, ipfs_cid, encryption_key_hash, uploaded_at
            FROM asset_documents
            WHERE id = $1
            "#,
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await?;

        Ok(document)
    }

    /// Delete a document by ID
    pub async fn delete(&self, id: Uuid) -> Result<bool, AppError> {
        let result = sqlx::query(
            r#"
            DELETE FROM asset_documents
            WHERE id = $1
            "#,
        )
        .bind(id)
        .execute(&self.pool)
        .await?;

        Ok(result.rows_affected() > 0)
    }

    /// Count documents for an asset
    pub async fn count_by_asset_id(&self, asset_id: Uuid) -> Result<i64, AppError> {
        let count: (i64,) = sqlx::query_as(
            r#"
            SELECT COUNT(*) as count
            FROM asset_documents
            WHERE asset_id = $1
            "#,
        )
        .bind(asset_id)
        .fetch_one(&self.pool)
        .await?;

        Ok(count.0)
    }
}
