use crate::error::AppError;
use crate::models::tax::{DividendDistribution, SecuritiesSale, TaxDocument};
use chrono::{DateTime, NaiveDate, Utc};
use rust_decimal::Decimal;
use sqlx::PgPool;
use uuid::Uuid;

pub struct TaxRepository {
    pool: PgPool,
}

impl TaxRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    // Tax Documents
    pub async fn create_tax_document(
        &self,
        user_id: Uuid,
        tax_year: i32,
        document_type: &str,
        document_data: serde_json::Value,
    ) -> Result<TaxDocument, AppError> {
        let doc = sqlx::query_as::<_, TaxDocument>(
            r#"
            INSERT INTO tax_documents (user_id, tax_year, document_type, document_data, status)
            VALUES ($1, $2, $3, $4, 'DRAFT')
            RETURNING *
            "#,
        )
        .bind(user_id)
        .bind(tax_year)
        .bind(document_type)
        .bind(document_data)
        .fetch_one(&self.pool)
        .await?;

        Ok(doc)
    }

    pub async fn get_tax_document(&self, id: Uuid) -> Result<TaxDocument, AppError> {
        let doc = sqlx::query_as::<_, TaxDocument>(
            r#"
            SELECT * FROM tax_documents WHERE id = $1
            "#,
        )
        .bind(id)
        .fetch_one(&self.pool)
        .await?;

        Ok(doc)
    }

    pub async fn get_user_tax_documents(
        &self,
        user_id: Uuid,
        tax_year: i32,
    ) -> Result<Vec<TaxDocument>, AppError> {
        let docs = sqlx::query_as::<_, TaxDocument>(
            r#"
            SELECT * FROM tax_documents 
            WHERE user_id = $1 AND tax_year = $2
            ORDER BY created_at DESC
            "#,
        )
        .bind(user_id)
        .bind(tax_year)
        .fetch_all(&self.pool)
        .await?;

        Ok(docs)
    }

    pub async fn update_tax_document_status(
        &self,
        id: Uuid,
        status: &str,
    ) -> Result<TaxDocument, AppError> {
        let doc = sqlx::query_as::<_, TaxDocument>(
            r#"
            UPDATE tax_documents 
            SET status = $1, updated_at = NOW()
            WHERE id = $2
            RETURNING *
            "#,
        )
        .bind(status)
        .bind(id)
        .fetch_one(&self.pool)
        .await?;

        Ok(doc)
    }

    pub async fn update_tax_document_generated(
        &self,
        id: Uuid,
        pdf_url: &str,
    ) -> Result<TaxDocument, AppError> {
        let doc = sqlx::query_as::<_, TaxDocument>(
            r#"
            UPDATE tax_documents 
            SET status = 'GENERATED', 
                pdf_url = $1, 
                generated_at = NOW(),
                updated_at = NOW()
            WHERE id = $2
            RETURNING *
            "#,
        )
        .bind(pdf_url)
        .bind(id)
        .fetch_one(&self.pool)
        .await?;

        Ok(doc)
    }

    pub async fn update_tax_document_filed(
        &self,
        id: Uuid,
        irs_filing_id: &str,
    ) -> Result<TaxDocument, AppError> {
        let doc = sqlx::query_as::<_, TaxDocument>(
            r#"
            UPDATE tax_documents 
            SET status = 'FILED', 
                irs_filing_id = $1, 
                filed_at = NOW(),
                updated_at = NOW()
            WHERE id = $2
            RETURNING *
            "#,
        )
        .bind(irs_filing_id)
        .bind(id)
        .fetch_one(&self.pool)
        .await?;

        Ok(doc)
    }

    pub async fn update_tax_document_delivered(
        &self,
        id: Uuid,
    ) -> Result<TaxDocument, AppError> {
        let doc = sqlx::query_as::<_, TaxDocument>(
            r#"
            UPDATE tax_documents 
            SET status = 'DELIVERED', 
                delivered_at = NOW(),
                updated_at = NOW()
            WHERE id = $1
            RETURNING *
            "#,
        )
        .bind(id)
        .fetch_one(&self.pool)
        .await?;

        Ok(doc)
    }

    pub async fn get_documents_by_status(
        &self,
        status: &str,
        tax_year: i32,
    ) -> Result<Vec<TaxDocument>, AppError> {
        let docs = sqlx::query_as::<_, TaxDocument>(
            r#"
            SELECT * FROM tax_documents 
            WHERE status = $1 AND tax_year = $2
            ORDER BY created_at
            "#,
        )
        .bind(status)
        .bind(tax_year)
        .fetch_all(&self.pool)
        .await?;

        Ok(docs)
    }

    // Dividend Distributions
    pub async fn create_dividend_distribution(
        &self,
        user_id: Uuid,
        asset_id: Uuid,
        distribution_date: NaiveDate,
        amount: Decimal,
        distribution_type: &str,
        tax_year: i32,
    ) -> Result<DividendDistribution, AppError> {
        let dist = sqlx::query_as::<_, DividendDistribution>(
            r#"
            INSERT INTO dividend_distributions 
            (user_id, asset_id, distribution_date, amount, distribution_type, tax_year)
            VALUES ($1, $2, $3, $4, $5, $6)
            RETURNING *
            "#,
        )
        .bind(user_id)
        .bind(asset_id)
        .bind(distribution_date)
        .bind(amount)
        .bind(distribution_type)
        .bind(tax_year)
        .fetch_one(&self.pool)
        .await?;

        Ok(dist)
    }

    pub async fn get_user_dividends(
        &self,
        user_id: Uuid,
        tax_year: i32,
    ) -> Result<Vec<DividendDistribution>, AppError> {
        let dists = sqlx::query_as::<_, DividendDistribution>(
            r#"
            SELECT * FROM dividend_distributions 
            WHERE user_id = $1 AND tax_year = $2
            ORDER BY distribution_date
            "#,
        )
        .bind(user_id)
        .bind(tax_year)
        .fetch_all(&self.pool)
        .await?;

        Ok(dists)
    }

    // Securities Sales
    pub async fn create_securities_sale(
        &self,
        user_id: Uuid,
        asset_id: Uuid,
        sale_date: NaiveDate,
        quantity: Decimal,
        sale_price: Decimal,
        cost_basis: Decimal,
        gain_loss: Decimal,
        holding_period: &str,
        tax_year: i32,
    ) -> Result<SecuritiesSale, AppError> {
        let sale = sqlx::query_as::<_, SecuritiesSale>(
            r#"
            INSERT INTO securities_sales 
            (user_id, asset_id, sale_date, quantity, sale_price, cost_basis, 
             gain_loss, holding_period, tax_year)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
            RETURNING *
            "#,
        )
        .bind(user_id)
        .bind(asset_id)
        .bind(sale_date)
        .bind(quantity)
        .bind(sale_price)
        .bind(cost_basis)
        .bind(gain_loss)
        .bind(holding_period)
        .bind(tax_year)
        .fetch_one(&self.pool)
        .await?;

        Ok(sale)
    }

    pub async fn get_user_sales(
        &self,
        user_id: Uuid,
        tax_year: i32,
    ) -> Result<Vec<SecuritiesSale>, AppError> {
        let sales = sqlx::query_as::<_, SecuritiesSale>(
            r#"
            SELECT * FROM securities_sales 
            WHERE user_id = $1 AND tax_year = $2
            ORDER BY sale_date
            "#,
        )
        .bind(user_id)
        .bind(tax_year)
        .fetch_all(&self.pool)
        .await?;

        Ok(sales)
    }

    pub async fn get_all_users_with_tax_activity(
        &self,
        tax_year: i32,
    ) -> Result<Vec<Uuid>, AppError> {
        let user_ids = sqlx::query_scalar::<_, Uuid>(
            r#"
            SELECT DISTINCT user_id FROM (
                SELECT user_id FROM dividend_distributions WHERE tax_year = $1
                UNION
                SELECT user_id FROM securities_sales WHERE tax_year = $1
            ) AS users
            "#,
        )
        .bind(tax_year)
        .fetch_all(&self.pool)
        .await?;

        Ok(user_ids)
    }
}
