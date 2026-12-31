use std::time::Duration;

use serde::Deserialize;

use super::{Place, label};
use crate::error::{Result, unavailable};

const INDIA: &str = "68.1,6.5,97.4,35.7";
const MOST: usize = 6;
const LAYERS: [(&str, &str); 3] = [
    ("layer", "city"),
    ("layer", "district"),
    ("layer", "locality"),
];

#[derive(Deserialize)]
struct Reply {
    features: Vec<Feature>,
}

#[derive(Deserialize)]
struct Feature {
    properties: Properties,
    geometry: Geometry,
}

#[derive(Deserialize)]
struct Geometry {
    coordinates: (f64, f64),
}

#[derive(Deserialize)]
struct Properties {
    name: Option<String>,
    county: Option<String>,
    district: Option<String>,
    state: Option<String>,
    countrycode: Option<String>,
    osm_key: Option<String>,
    osm_value: Option<String>,
}

impl Feature {
    fn rank(&self) -> u8 {
        match self.properties.osm_value.as_deref() {
            Some("city") => 0,
            Some("town") => 1,
            _ => 2,
        }
    }

    fn into_place(self) -> Option<Place> {
        let p = self.properties;
        if p.countrycode.as_deref() != Some("IN") || p.osm_key.as_deref() != Some("place") {
            return None;
        }
        let (longitude, latitude) = self.geometry.coordinates;
        Some(Place {
            place: label([Some(p.name?), p.county.or(p.district), p.state])?,
            latitude,
            longitude,
        })
    }
}

pub struct Photon {
    http: reqwest::Client,
}

impl Photon {
    pub fn new(http: reqwest::Client) -> Self {
        Self { http }
    }

    async fn request(&self, path: &str, query: &[(&str, &str)]) -> reqwest::Result<Reply> {
        self.http
            .get(format!("https://photon.komoot.io/{path}"))
            .query(query)
            .query(&LAYERS)
            .query(&[("lang", "en")])
            .timeout(Duration::from_secs(8))
            .send()
            .await?
            .error_for_status()?
            .json()
            .await
    }

    async fn places(&self, path: &str, query: &[(&str, &str)]) -> Result<Vec<Place>> {
        let mut found = self
            .request(path, query)
            .await
            .map_err(|e| {
                tracing::warn!("place service failed: {}", e.without_url());
                unavailable("That place is not in our list. Try the nearest town, or use your current location.")
            })?
            .features;
        found.sort_by_key(Feature::rank);
        let mut places: Vec<Place> = vec![];
        for place in found.into_iter().filter_map(Feature::into_place) {
            if places.len() < MOST && places.iter().all(|p| p.place != place.place) {
                places.push(place);
            }
        }
        Ok(places)
    }

    pub async fn suggest(&self, text: &str) -> Result<Vec<Place>> {
        self.places("api/", &[("q", text), ("bbox", INDIA), ("limit", "15")])
            .await
    }

    pub async fn near(&self, latitude: f64, longitude: f64) -> Result<Vec<Place>> {
        let (lat, lon) = (latitude.to_string(), longitude.to_string());
        self.places("reverse", &[("lat", &lat), ("lon", &lon), ("radius", "8")])
            .await
    }
}
