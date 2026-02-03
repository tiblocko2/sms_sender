use std::{sync::Arc, time::Duration};
use crate::container::Container;

pub struct SendCodeService {
    container: Arc<Container>,
}

impl SendCodeService {
    pub fn new(container: Arc<Container>) -> Self {
        Self { container }
    }

    pub async fn run(&self) {
        loop {
            if let Some((phone, code)) = self.container.queue.pop_any() {
                if let Err(err) = self.container.sms.send(&phone, &code).await {
                    tracing::error!("SMS send failed: {:?}", err);
                }
            } else {
                // чтобы не жечь CPU
                tokio::time::sleep(Duration::from_millis(200)).await;
            }
        }
    }
}