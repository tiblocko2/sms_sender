use std::sync::Arc;
use dashmap::DashMap;

use crate::app::adapters::{rabbitmq::RabbitMqAdapter, postgres::PostgresAdapter};

pub struct GetEventQuery {
    rabbit: Arc<RabbitMqAdapter>,
    postgres: Arc<PostgresAdapter>,
    queue: Arc<DashMap<String, String>>,
}

impl GetEventQuery {
    pub fn new(
        rabbit: Arc<RabbitMqAdapter>,
        postgres: Arc<PostgresAdapter>,
        queue: Arc<DashMap<String, String>>,
    ) -> Self {
        Self { rabbit, postgres, queue }
    }

    pub async fn run(&self) {
        let postgres = self.postgres.clone();
        let queue = self.queue.clone();

        self.rabbit
            .consume(move |phone| {
                let postgres = postgres.clone();
                let queue = queue.clone();

                tokio::spawn(async move {
                    if let Some(code) = postgres.get_code_by_phone(&phone).await {
                        queue.insert(phone, code);
                    }
                });
            })
            .await;
    }
}