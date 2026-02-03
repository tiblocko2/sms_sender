use std::sync::Arc;
use dashmap::DashMap;
use sqlx::PgPool;

use crate::app::adapters::{postgres::PostgresAdapter, rabbitmq::RabbitMqAdapter};
use crate::app::{
    query::get_event::GetEventQuery,
    command::send_code::SendCodeCommand,
};

pub struct Container {
    pub event_queue: Arc<DashMap<String, String>>, // phone -> code
    pub get_event_query: GetEventQuery,
    pub send_code_command: SendCodeCommand,
}

impl Container {
    pub async fn build() -> anyhow::Result<Self> {
        let database_url = std::env::var("DATABASE_URL")?;
        let rabbit_url = std::env::var("RABBITMQ_URL")?;
        let queue_name = std::env::var("RABBITMQ_QUEUE")?;

        let pool = Arc::new(PgPool::connect(&database_url).await?);

        let postgres = Arc::new(PostgresAdapter::new(pool));
        let rabbit = Arc::new(RabbitMqAdapter::new(&rabbit_url, &queue_name).await);

        let event_queue = Arc::new(DashMap::new());

        Ok(Self {
            get_event_query: GetEventQuery::new(
                rabbit.clone(),
                postgres.clone(),
                event_queue.clone(),
            ),
            send_code_command: SendCodeCommand::new(
                event_queue.clone(),
            ),
            event_queue,
        })
    }
}