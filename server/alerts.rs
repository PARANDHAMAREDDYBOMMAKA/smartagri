mod courier;
mod rules;
mod store;

use std::{sync::Arc, time::Duration};

use axum::{
    Json,
    body::Bytes,
    extract::State,
    http::{HeaderMap, StatusCode},
};
use serde::Deserialize;
use serde_json::{Value, json};
use sqlx::PgPool;
use tokio::task::JoinSet;
use uuid::Uuid;

use crate::{
    AppState,
    auth::session::Session,
    error::{AppError, Result, bad},
    notify::{EmailSender, WhatsAppSender},
    qstash::QStash,
    weather::WeatherService,
};
use courier::Courier;
use store::{AlertStore, Watch};

const CHECK_JOB: &str = "/jobs/check";
const DELIVER_JOB: &str = "/jobs/deliver";
const PARALLEL_CHECKS: usize = 6;

pub struct AlertService {
    store: AlertStore,
    weather: Arc<WeatherService>,
    courier: Courier,
}

impl AlertService {
    pub fn new(
        db: PgPool,
        weather: Arc<WeatherService>,
        email: Arc<EmailSender>,
        whatsapp: Arc<WhatsAppSender>,
        queue: Option<Arc<QStash>>,
    ) -> Self {
        let store = AlertStore::new(db);
        Self {
            courier: Courier {
                store: store.clone(),
                email,
                whatsapp,
                queue,
            },
            store,
            weather,
        }
    }

    async fn find_new(&self, watch: &Watch) -> Result<Vec<Uuid>> {
        let weather = self
            .weather
            .forecast(watch.latitude, watch.longitude)
            .await?;
        let mut alerts = rules::alerts_for(&weather);
        if watch.daily_summary {
            alerts.extend(rules::daily_summary(&weather, &watch.place));
        }
        self.store.save(watch.user_id, &alerts).await
    }

    async fn check(self: Arc<Self>, watch: Watch) -> Result<usize> {
        let deliveries = self.find_new(&watch).await?;
        let count = deliveries.len();
        self.courier.dispatch(deliveries).await;
        Ok(count)
    }

    async fn check_all(self: &Arc<Self>) -> Result<Value> {
        let watches = self.store.watches(None).await?;
        let farms = watches.len();
        let mut waiting = watches.into_iter();
        let mut running = JoinSet::new();
        for watch in waiting.by_ref().take(PARALLEL_CHECKS) {
            running.spawn(self.clone().check(watch));
        }
        let (mut messages, mut failed) = (0, 0);
        while let Some(result) = running.join_next().await {
            match result {
                Ok(Ok(count)) => messages += count,
                problem => {
                    failed += 1;
                    tracing::error!("farm check failed: {problem:?}");
                }
            }
            if let Some(watch) = waiting.next() {
                running.spawn(self.clone().check(watch));
            }
        }
        self.courier.dispatch(self.store.stuck().await?).await;
        Ok(json!({ "farms": farms, "messages": messages, "failed": failed }))
    }

    pub async fn schedule(&self) {
        if let Some(queue) = &self.courier.queue {
            match queue.schedule_hourly(CHECK_JOB).await {
                Ok(()) => tracing::info!("hourly weather check is scheduled"),
                Err(e) => tracing::error!("could not schedule the hourly check: {e:?}"),
            }
        }
    }

    fn check_signature(&self, path: &str, headers: &HeaderMap, body: &[u8]) -> Result<()> {
        let signature = headers
            .get("upstash-signature")
            .and_then(|v| v.to_str().ok());
        match (&self.courier.queue, signature) {
            (Some(queue), Some(signature)) if queue.verify(path, signature, body) => Ok(()),
            _ => Err(AppError::User(StatusCode::UNAUTHORIZED, "Not allowed.")),
        }
    }
}

pub async fn check_job(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: Bytes,
) -> Result<Json<Value>> {
    state.alerts.check_signature(CHECK_JOB, &headers, &body)?;
    Ok(Json(state.alerts.check_all().await?))
}

#[derive(Deserialize)]
struct Delivery {
    id: Uuid,
}

pub async fn deliver_job(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: Bytes,
) -> Result<Json<Value>> {
    state.alerts.check_signature(DELIVER_JOB, &headers, &body)?;
    let delivery: Delivery =
        serde_json::from_slice(&body).map_err(|_| bad("Unexpected message."))?;
    state.alerts.courier.deliver(delivery.id).await?;
    Ok(Json(json!({ "ok": true })))
}

pub async fn list(State(state): State<AppState>, session: Session) -> Result<Json<Value>> {
    Ok(Json(state.alerts.store.recent(session.user_id).await?))
}

pub async fn check_now(State(state): State<AppState>, session: Session) -> Result<Json<Value>> {
    let key = format!("check:{}", session.user_id);
    state
        .redis
        .limit(&key, 10, Duration::from_secs(600))
        .await?;
    let watch = state
        .alerts
        .store
        .watches(Some(session.user_id))
        .await?
        .pop()
        .ok_or(bad("Set your farm's location first."))?;
    let deliveries = state.alerts.find_new(&watch).await?;
    tokio::spawn(async move { state.alerts.courier.dispatch(deliveries).await });
    Ok(Json(json!({ "ok": true })))
}
