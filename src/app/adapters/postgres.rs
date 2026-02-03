use sqlx::PgPool;
use std::sync::Arc;

#[derive(Clone)]
pub struct PostgresAdapter {
    pool: Arc<PgPool>,
}

impl PostgresAdapter {
    pub fn new(pool: Arc<PgPool>) -> Self {
        Self { pool }
    }

    /// Берём OTP-код по номеру телефона
    pub async fn get_code_by_phone(&self, phone: &str) -> Option<String> {
        let row = sqlx::query!(
            r#"
            SELECT code
            FROM otp_entries
            WHERE phone = $1
            "#,
            phone
        )
        .fetch_optional(&*self.pool)
        .await
        .ok()?;

        row.map(|r| r.code)
    }
}