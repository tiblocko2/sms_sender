use futures_util::StreamExt;
use lapin::{options::*, types::FieldTable, Channel, Connection, ConnectionProperties};
use std::sync::Arc;

#[derive(Clone)]
pub struct RabbitMqAdapter {
    channel: Arc<Channel>,
    queue: String,
}

impl RabbitMqAdapter {
    pub async fn new(url: &str, queue: &str) -> Self {
        let conn = Connection::connect(
            url,
            ConnectionProperties::default(),
        )
        .await
        .expect("RabbitMQ connection failed");

        let channel = conn.create_channel().await.unwrap();

        channel
            .queue_declare(queue, QueueDeclareOptions::default(), FieldTable::default())
            .await
            .unwrap();

        Self {
            channel: Arc::new(channel),
            queue: queue.into(),
        }
    }

    /// Слушаем события "отправь SMS по номеру"
    pub async fn consume<F>(&self, mut handler: F)
    where
        F: FnMut(String) + Send + 'static,
    {
        let mut consumer = self
            .channel
            .basic_consume(
                &self.queue,
                "sms_service",
                BasicConsumeOptions::default(),
                FieldTable::default(),
            )
            .await
            .unwrap();

        while let Some(msg) = consumer.next().await {
            let msg = msg.unwrap();
            let phone = String::from_utf8(msg.data.clone()).unwrap();

            handler(phone);

            msg.ack(BasicAckOptions::default()).await.unwrap();
        }
    }
}