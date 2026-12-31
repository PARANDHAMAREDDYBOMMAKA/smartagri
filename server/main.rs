mod alerts;
mod assistant;
mod auth;
mod config;
mod emails;
mod error;
mod guide;
mod locations;
mod model;
mod notify;
mod qstash;
mod redis;
mod research;
mod router;
mod settings;
mod weather;

use std::{str::FromStr, sync::Arc, time::Duration};

use sqlx::{
    PgPool,
    postgres::{PgConnectOptions, PgPoolOptions},
};

use alerts::AlertService;
use assistant::AssistantService;
use auth::{codes::CodeStore, session::SessionStore, users::UserStore};
use config::Config;
use guide::GuideService;
use locations::PlaceService;
use model::ModelClient;
use notify::{EmailSender, WhatsAppSender};
use qstash::QStash;
use redis::Redis;
use research::Research;
use settings::store::SettingsStore;
use weather::WeatherService;

pub struct App {
    pub config: Config,
    pub redis: Arc<Redis>,
    pub users: UserStore,
    pub codes: CodeStore,
    pub sessions: SessionStore,
    pub settings: SettingsStore,
    pub places: Arc<PlaceService>,
    pub weather: Arc<WeatherService>,
    pub alerts: Arc<AlertService>,
    pub assistant: AssistantService,
    pub guide: Arc<GuideService>,
    pub email: Arc<EmailSender>,
    pub whatsapp: Arc<WhatsAppSender>,
}

pub type AppState = Arc<App>;

impl App {
    fn new(mut config: Config, db: PgPool, http: reqwest::Client) -> reqwest::Result<Self> {
        let redis = Arc::new(Redis::new(config.redis.take(), http.clone()));
        let email = Arc::new(EmailSender::new(config.email.take(), http.clone()));
        let whatsapp = Arc::new(WhatsAppSender::new(http.clone()));
        let weather = Arc::new(WeatherService::new(
            std::mem::take(&mut config.weather),
            http.clone(),
            redis.clone(),
        ));
        let queue = config.qstash.take().map(|config| {
            Arc::new(QStash {
                config,
                http: http.clone(),
            })
        });
        let places = Arc::new(PlaceService::new(db.clone(), http.clone(), redis.clone()));
        let model = Arc::new(ModelClient::new(config.model.take(), http.clone()));
        let research = Arc::new(Research::new(db.clone(), redis.clone(), model.clone())?);
        let guide = Arc::new(GuideService::new(
            db.clone(),
            http,
            redis.clone(),
            weather.clone(),
            model.clone(),
            research.clone(),
        ));
        Ok(Self {
            users: UserStore::new(db.clone()),
            codes: CodeStore::new(db.clone()),
            sessions: SessionStore::new(db.clone()),
            settings: SettingsStore::new(db.clone()),
            assistant: AssistantService::new(
                db.clone(),
                model,
                weather.clone(),
                places.clone(),
                guide.clone(),
                research,
            ),
            guide,
            places,
            alerts: Arc::new(AlertService::new(
                db,
                weather.clone(),
                email.clone(),
                whatsapp.clone(),
                queue,
            )),
            config,
            redis,
            weather,
            email,
            whatsapp,
        })
    }
}

async fn connect(url: &str) -> Result<PgPool, Box<dyn std::error::Error>> {
    let direct = PgPoolOptions::new()
        .max_connections(1)
        .connect_with(PgConnectOptions::from_str(
            &url.replacen("-pooler.", ".", 1),
        )?)
        .await?;
    sqlx::migrate!("./migrations")
        .set_ignore_missing(true)
        .run(&direct)
        .await?;
    direct.close().await;
    Ok(PgPoolOptions::new()
        .max_connections(8)
        .acquire_timeout(Duration::from_secs(15))
        .idle_timeout(Duration::from_secs(60))
        .connect_with(PgConnectOptions::from_str(url)?)
        .await?)
}

async fn stop_signal() {
    let interrupt = async { tokio::signal::ctrl_c().await.ok() };
    #[cfg(unix)]
    {
        use tokio::signal::unix::{SignalKind, signal};
        let mut terminate = signal(SignalKind::terminate()).expect("signal handler");
        tokio::select! { _ = interrupt => {}, _ = terminate.recv() => {} }
    }
    #[cfg(not(unix))]
    interrupt.await;
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "info,tower_http=warn".into()),
        )
        .init();

    let config = Config::load()?;
    let on = |enabled| if enabled { "on" } else { "off" };
    tracing::info!(
        "redis {}, qstash {}, email {}",
        on(config.redis.is_some()),
        on(config.qstash.is_some()),
        on(config.email.is_some())
    );
    let http = reqwest::Client::builder()
        .user_agent("smart-agri-app/1.0")
        .connect_timeout(Duration::from_secs(5))
        .build()?;
    let db = connect(&config.database_url).await?;
    let port = config.port;
    let state = Arc::new(App::new(config, db, http)?);

    let listener = tokio::net::TcpListener::bind(("0.0.0.0", port)).await?;
    tracing::info!("listening on http://localhost:{port}");
    let alerts = state.alerts.clone();
    tokio::spawn(async move { alerts.schedule().await });
    axum::serve(listener, router::build(state))
        .with_graceful_shutdown(stop_signal())
        .await?;
    Ok(())
}
