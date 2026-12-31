mod india_post;
mod photon;
mod pincode;
mod villages;

use std::{sync::Arc, time::Duration};

use axum::{
    Json,
    extract::{Query, State},
};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    AppState,
    auth::session::Session,
    error::{Result, bad},
    redis::Redis,
};
use india_post::IndiaPost;
use photon::Photon;
use villages::VillageStore;

const MONTH: Duration = Duration::from_secs(30 * 86_400);
const MOST_VILLAGES: usize = 12;

#[derive(Serialize, Deserialize)]
pub struct Place {
    pub place: String,
    pub latitude: f64,
    pub longitude: f64,
}

fn label<const N: usize>(parts: [Option<String>; N]) -> Option<String> {
    let mut kept: Vec<String> = vec![];
    for part in parts.into_iter().flatten() {
        if !kept.contains(&part) {
            kept.push(part);
        }
    }
    (!kept.is_empty()).then(|| kept.join(", "))
}

pub fn check_point(latitude: f64, longitude: f64) -> Result<()> {
    if (-90.0..=90.0).contains(&latitude) && (-180.0..=180.0).contains(&longitude) {
        Ok(())
    } else {
        Err(bad("That location is not valid. Choose the place again."))
    }
}

pub struct PlaceService {
    villages: VillageStore,
    elsewhere: Photon,
    post: IndiaPost,
    cache: Arc<Redis>,
}

impl PlaceService {
    pub fn new(db: PgPool, http: reqwest::Client, cache: Arc<Redis>) -> Self {
        Self {
            villages: VillageStore::new(db),
            elsewhere: Photon::new(http.clone()),
            post: IndiaPost::new(http),
            cache,
        }
    }

    async fn limit(&self, user_id: Uuid) -> Result<()> {
        let key = format!("places:{user_id}");
        self.cache.limit(&key, 150, Duration::from_secs(600)).await
    }

    async fn by_pincode(&self, pincode: &str) -> Result<Vec<Place>> {
        let key = format!("pincode:{pincode}");
        if let Some(places) = self.cache.get(&key).await {
            return Ok(places);
        }
        let mut offices = self.post.offices(pincode).await;
        offices.truncate(MOST_VILLAGES);
        let Some(state) = offices.first().map(|office| office.state.clone()) else {
            return Ok(vec![]);
        };
        let names: Vec<String> = offices.iter().map(pincode::plain_name).collect();
        let candidates = self.villages.like_offices(&names, &state).await?;
        let places = pincode::locate(&offices, &candidates);
        if !places.is_empty() {
            self.cache.put(&key, &places, MONTH).await;
        }
        Ok(places)
    }

    async fn by_name(&self, name: &str) -> Result<Vec<Place>> {
        let known = self.villages.named(name).await?;
        if known.is_empty() {
            return self.elsewhere.suggest(name).await;
        }
        Ok(known
            .into_iter()
            .filter_map(villages::Village::into_place)
            .collect())
    }

    pub async fn search(&self, user_id: Uuid, text: &str) -> Result<Vec<Place>> {
        let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
        if !(3..=100).contains(&text.chars().count()) {
            return Err(bad("Enter at least 3 letters, or a 6-digit pincode."));
        }
        self.limit(user_id).await?;
        if !text.chars().all(|c| c.is_ascii_digit()) {
            return self.by_name(&text).await;
        }
        if text.len() != 6 || text.starts_with('0') {
            return Err(bad("A pincode has 6 digits. Check it and try again."));
        }
        self.by_pincode(&text).await
    }

    pub async fn nearby(&self, user_id: Uuid, latitude: f64, longitude: f64) -> Result<Vec<Place>> {
        check_point(latitude, longitude)?;
        self.limit(user_id).await?;
        let mut places: Vec<Place> = self
            .villages
            .near(latitude, longitude)
            .await?
            .into_iter()
            .filter_map(villages::Village::into_place)
            .collect();
        if places.is_empty() {
            places = self
                .elsewhere
                .near(latitude, longitude)
                .await
                .unwrap_or_default();
        }
        if places.is_empty() {
            places.push(Place {
                place: format!("{latitude:.3}, {longitude:.3}"),
                latitude,
                longitude,
            });
        }
        for place in &mut places {
            (place.latitude, place.longitude) = (latitude, longitude);
        }
        Ok(places)
    }
}

#[derive(Deserialize)]
pub struct Search {
    q: String,
}

pub async fn search(
    State(state): State<AppState>,
    session: Session,
    Query(input): Query<Search>,
) -> Result<Json<Vec<Place>>> {
    Ok(Json(state.places.search(session.user_id, &input.q).await?))
}

#[derive(Deserialize)]
pub struct Point {
    latitude: f64,
    longitude: f64,
}

pub async fn nearby(
    State(state): State<AppState>,
    session: Session,
    Query(point): Query<Point>,
) -> Result<Json<Vec<Place>>> {
    let places = state
        .places
        .nearby(session.user_id, point.latitude, point.longitude)
        .await?;
    Ok(Json(places))
}

pub async fn reverse(
    State(state): State<AppState>,
    session: Session,
    Query(point): Query<Point>,
) -> Result<Json<Place>> {
    let mut places = state
        .places
        .nearby(session.user_id, point.latitude, point.longitude)
        .await?;
    Ok(Json(places.swap_remove(0)))
}
