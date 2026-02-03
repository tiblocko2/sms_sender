use anyhow::Result;

pub struct SmsSender {
    api_id: String,
}

impl SmsSender {
    pub fn new(api_id: String) -> Self {
        Self { api_id }
    }

    pub async fn send(&self, phone: &str, code: &str) -> Result<()> {
        let url = format!(
            "https://sms.ru/sms/send?api_id={}&to={}&msg={}&json=1",
            self.api_id, phone, code
        );

        tracing::info!("SEND SMS: {}", url);

        // позже: reqwest::get(url).await?
        Ok(())
    }
}