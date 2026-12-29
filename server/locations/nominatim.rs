use std::time::Duration;

use serde::{Deserialize, de::DeserializeOwned};
use tokio::{
    sync::Mutex,
    time::{Instant, sleep_until},
};

use super::{Place, label};

const GAP: Duration = Duration::from_millis(1100);

#[derive(Deserialize)]
struct Found {
    lat: String,
    lon: String,
    #[serde(default)]
    name: String,
    address: Address,
}

#[derive(Deserialize)]
struct Address {
    village: Option<String>,
    suburb: Option<String>,
    town: Option<String>,
    city: Option<String>,
    county: Option<String>,
    state_district: Option<String>,
    state: Option<String>,
}

impl Found {
    fn into_place(self) -> Option<Place> {
        let a = self.address;
        let nearest = Some(self.name)
            .filter(|n| n.chars().any(|c| !c.is_ascii_digit()))
            .or(a.village)
            .or(a.suburb)
            .or(a.town)
            .or(a.city);
        Some(Place {
            place: label([nearest, a.county, a.state_district, a.state])?,
            latitude: self.lat.parse().ok()?,
            longitude: self.lon.parse().ok()?,
        })
    }
}

pub struct Nominatim {
    http: reqwest::Client,
    next: Mutex<Instant>,
}

impl Nominatim {
    pub fn new(http: reqwest::Client) -> Self {
        Self {
            http,
            next: Mutex::new(Instant::now()),
        }
    }

    async fn wait_for_turn(&self) {
        let mut next = self.next.lock().await;
        sleep_until(*next).await;
        *next = Instant::now() + GAP;
    }

    async fn request<T: DeserializeOwned>(&self, path: &str, query: &[(&str, &str)]) -> Option<T> {
        self.wait_for_turn().await;
        let reply = async {
            self.http
                .get(format!("https://nominatim.openstreetmap.org/{path}"))
                .query(&[
                    ("format", "jsonv2"),
                    ("addressdetails", "1"),
                    ("accept-language", "en"),
                ])
                .query(query)
                .timeout(Duration::from_secs(10))
                .send()
                .await?
                .error_for_status()?
                .json()
                .await
        };
        reply
            .await
            .inspect_err(|e: &reqwest::Error| {
                tracing::warn!("map lookup failed: status {:?}", e.status());
            })
            .ok()
    }

    pub async fn pincode(&self, pincode: &str) -> Option<Place> {
        let query = [
            ("postalcode", pincode),
            ("countrycodes", "in"),
            ("limit", "1"),
        ];
        let found: Vec<Found> = self.request("search", &query).await?;
        found.into_iter().find_map(Found::into_place)
    }

    pub async fn at(&self, latitude: &str, longitude: &str) -> Option<Place> {
        let query = [("lat", latitude), ("lon", longitude), ("zoom", "14")];
        self.request::<Found>("reverse", &query).await?.into_place()
    }
}
