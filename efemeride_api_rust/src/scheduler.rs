use tokio_cron_scheduler::{Job, JobScheduler};
use chrono_tz::Tz;
use crate::state::AppState;

pub async fn start(state: AppState) -> Result<(), Box<dyn std::error::Error>> {
    let tz: Tz = "America/Argentina/Buenos_Aires".parse()?;
    let sched = JobScheduler::new().await?;
    sched.add(Job::new_async_tz("0 0 0 * * *", tz, move |_, _| {
        let s = state.clone();
        Box::pin(async move {
            if let Err(e) = crate::service::get_last(&s).await {
                tracing::error!("Falló el job diario: {e}");
            }
        })
    })?).await?;
    sched.start().await?;
    Ok(())
}