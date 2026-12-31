use std::env;

pub struct Redis {
    pub url: String,
    pub token: String,
}

pub struct QStash {
    pub url: String,
    pub token: String,
    pub signing_keys: Vec<String>,
    pub public_url: String,
}

pub struct Email {
    pub api_key: String,
    pub from: String,
    pub site: Option<String>,
}

pub struct Edge {
    pub url: String,
    pub secret: String,
}

#[derive(Default)]
pub struct Weather {
    pub url: String,
    pub relay: Option<Edge>,
}

pub struct Config {
    pub database_url: String,
    pub production: bool,
    pub port: u16,
    pub web_origins: Vec<String>,
    pub web_dir: String,
    pub edge_secret: Option<String>,
    pub redis: Option<Redis>,
    pub qstash: Option<QStash>,
    pub email: Option<Email>,
    pub model: Option<Edge>,
    pub weather: Weather,
}

fn var(name: &str) -> Option<String> {
    env::var(name)
        .ok()
        .map(|v| v.trim().to_owned())
        .filter(|v| !v.is_empty())
}

impl Config {
    pub fn load() -> Result<Self, String> {
        let production = var("APP_ENV").as_deref() == Some("production");
        let web_origin = var("WEB_ORIGIN").map(|o| o.trim_end_matches('/').to_owned());

        let redis = match (
            var("UPSTASH_REDIS_REST_URL"),
            var("UPSTASH_REDIS_REST_TOKEN"),
        ) {
            (Some(url), Some(token)) => Some(Redis {
                url: url.trim_end_matches('/').to_owned(),
                token,
            }),
            _ => None,
        };
        let email = match (var("BREVO_API_KEY"), var("EMAIL_FROM")) {
            (Some(api_key), Some(from)) => Some(Email {
                api_key,
                from,
                site: web_origin.clone(),
            }),
            _ => None,
        };

        let signing_keys: Vec<String> = ["QSTASH_CURRENT_SIGNING_KEY", "QSTASH_NEXT_SIGNING_KEY"]
            .into_iter()
            .filter_map(var)
            .collect();
        let qstash = match (var("QSTASH_TOKEN"), &web_origin) {
            (Some(token), Some(origin))
                if origin.starts_with("https://") && !signing_keys.is_empty() =>
            {
                Some(QStash {
                    url: var("QSTASH_URL")
                        .unwrap_or_else(|| "https://qstash.upstash.io".into())
                        .trim_end_matches('/')
                        .to_owned(),
                    token,
                    signing_keys,
                    public_url: origin.clone(),
                })
            }
            _ => None,
        };

        let edge_secret = var("EDGE_SECRET");
        let model_url =
            var("AI_URL").or_else(|| web_origin.as_ref().map(|origin| format!("{origin}/ai")));
        let model = match (model_url, &edge_secret) {
            (Some(url), Some(secret)) => Some(Edge {
                url,
                secret: secret.clone(),
            }),
            _ => None,
        };
        let relay_url = var("WEATHER_RELAY_URL").or_else(|| {
            web_origin
                .as_ref()
                .map(|origin| format!("{origin}/weather"))
        });
        let weather = Weather {
            url: var("WEATHER_URL")
                .unwrap_or_else(|| "https://api.open-meteo.com/v1/forecast".into()),
            relay: relay_url
                .zip(edge_secret.clone())
                .map(|(url, secret)| Edge { url, secret }),
        };
        if production {
            let mut missing = vec![];
            if edge_secret.is_none() {
                missing.push("EDGE_SECRET");
            }
            if web_origin.is_none() {
                missing.push("WEB_ORIGIN");
            }
            if email.is_none() {
                missing.push("BREVO_API_KEY and EMAIL_FROM");
            }
            if redis.is_none() {
                missing.push("UPSTASH_REDIS_REST_URL and UPSTASH_REDIS_REST_TOKEN");
            }
            if qstash.is_none() {
                missing
                    .push("QSTASH_TOKEN, QSTASH_CURRENT_SIGNING_KEY and QSTASH_NEXT_SIGNING_KEY");
            }
            if !missing.is_empty() {
                return Err(format!("Missing in production: {}", missing.join("; ")));
            }
        }

        let web_origins = match web_origin {
            Some(origin) if production => vec![origin],
            other => other
                .into_iter()
                .chain([
                    "http://localhost:8081".to_owned(),
                    "http://localhost:8080".to_owned(),
                    "http://localhost:8787".to_owned(),
                ])
                .collect(),
        };

        Ok(Self {
            database_url: var("DATABASE_URL").ok_or("DATABASE_URL is missing from .env")?,
            production,
            port: var("PORT").and_then(|p| p.parse().ok()).unwrap_or(8080),
            web_origins,
            web_dir: var("WEB_DIR").unwrap_or_else(|| "../dist".into()),
            edge_secret,
            redis,
            qstash,
            email,
            model,
            weather,
        })
    }
}
