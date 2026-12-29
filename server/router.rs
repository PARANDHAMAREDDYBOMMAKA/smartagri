use std::time::Duration;

use axum::{
    Router,
    http::{HeaderName, HeaderValue, Method, StatusCode, header},
    routing::{get, post, put},
};
use tower_http::{
    compression::CompressionLayer,
    cors::CorsLayer,
    limit::RequestBodyLimitLayer,
    services::{ServeDir, ServeFile},
    set_header::SetResponseHeaderLayer,
    timeout::TimeoutLayer,
    trace::TraceLayer,
};

use crate::{
    AppState, alerts, assistant, auth, config::Config, error::AppError, locations, settings,
    weather,
};

const SECURITY_HEADERS: [(&str, &str); 6] = [
    ("x-content-type-options", "nosniff"),
    ("x-frame-options", "DENY"),
    ("referrer-policy", "same-origin"),
    (
        "permissions-policy",
        "geolocation=(self), camera=(), microphone=()",
    ),
    (
        "content-security-policy",
        "default-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' data:; \
         font-src 'self' data:; object-src 'none'; base-uri 'none'; frame-ancestors 'none'",
    ),
    ("strict-transport-security", "max-age=31536000"),
];

fn api() -> Router<AppState> {
    Router::new()
        .route("/health", get(|| async { "ok" }))
        .merge(auth::routes())
        .route("/farm", put(settings::save_farm))
        .route("/channels", put(settings::save_channels))
        .route(
            "/channels/whatsapp",
            put(settings::connect_whatsapp).delete(settings::disconnect_whatsapp),
        )
        .route("/locations/search", get(locations::search))
        .route("/locations/reverse", get(locations::reverse))
        .route("/weather", get(weather::get))
        .route("/alerts", get(alerts::list))
        .route("/alerts/check", post(alerts::check_now))
        .route(
            "/assistant/messages",
            get(assistant::list)
                .post(assistant::ask)
                .delete(assistant::clear),
        )
        .route("/jobs/check", post(alerts::check_job))
        .route("/jobs/deliver", post(alerts::deliver_job))
        .fallback(|| async { AppError::User(StatusCode::NOT_FOUND, "Not found.") })
        .layer(SetResponseHeaderLayer::overriding(
            header::CACHE_CONTROL,
            HeaderValue::from_static("no-store"),
        ))
}

fn cors(config: &Config) -> CorsLayer {
    let origins: Vec<HeaderValue> = config
        .web_origins
        .iter()
        .filter_map(|o| o.parse().ok())
        .collect();
    CorsLayer::new()
        .allow_origin(origins)
        .allow_credentials(true)
        .allow_methods([Method::GET, Method::POST, Method::PUT, Method::DELETE])
        .allow_headers([header::CONTENT_TYPE])
}

pub fn build(state: AppState) -> Router {
    let web_dir = &state.config.web_dir;
    let site = ServeDir::new(web_dir).fallback(ServeFile::new(format!("{web_dir}/index.html")));
    let mut app = Router::new().nest("/api", api()).fallback_service(site);
    for (name, value) in SECURITY_HEADERS {
        app = app.layer(SetResponseHeaderLayer::overriding(
            HeaderName::from_static(name),
            HeaderValue::from_static(value),
        ));
    }
    app.layer(CompressionLayer::new())
        .layer(cors(&state.config))
        .layer(RequestBodyLimitLayer::new(32 * 1024))
        .layer(TimeoutLayer::with_status_code(
            StatusCode::GATEWAY_TIMEOUT,
            Duration::from_secs(90),
        ))
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}
