pub mod app;
pub mod container;
pub mod event_queue;


use dotenvy::dotenv;
use tokio::task;
use std::sync::Arc;
use container::Container;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenv().ok();

    // Создаём контейнер со всеми зависимостями
    let container = Arc::new(Container::build().await?);

    // Поток 1 — слушаем очередь и наполняем EventQueue
    {
        let container = container.clone();
        task::spawn(async move {
            container.get_event_query.run().await;
        });
    }

    // Поток 2 — отправляем SMS из EventQueue
    {
        let container = container.clone();
        task::spawn(async move {
            container.send_code_command.run().await;
        });
    }

    // Живём вечно
    loop {
        tokio::time::sleep(std::time::Duration::from_secs(60)).await;
    }
}