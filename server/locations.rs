mod india_post;
mod nominatim;
mod photon;

use std::{sync::Arc, time::Duration};

use axum::{
    Json,
    extract::{Query, State},
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{
    AppState,
    auth::session::Session,
    error::{Result, bad},
    redis::Redis,
};
use india_post::{IndiaPost, PostOffice};
use nominatim::Nominatim;
use photon::Photon;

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

fn villages(offices: Vec<PostOffice>, latitude: f64, longitude: f64) -> Vec<Place> {
    let mut places: Vec<Place> = vec![];
    for office in offices {
        let name = office.name.split('(').next().unwrap_or_default().trim();
        let parts = [
            Some(name.to_owned()),
            Some(office.district),
            Some(office.state),
        ];
        if let Some(place) = label(parts)
            && places.len() < MOST_VILLAGES
            && places.iter().all(|p| p.place != place)
        {
            places.push(Place {
                place,
                latitude,
                longitude,
            });
        }
    }
    places
}

pub struct PlaceService {
    names: Photon,
    map: Nominatim,
    post: IndiaPost,
    cache: Arc<Redis>,
}

impl PlaceService {
    pub fn new(http: reqwest::Client, cache: Arc<Redis>) -> Self {
        Self {
            names: Photon::new(http.clone()),
            map: Nominatim::new(http.clone()),
            post: IndiaPost::new(http),
            cache,
        }
    }

    async fn limit(&self, user_id: Uuid) -> Result<()> {
        let key = format!("places:{user_id}");
        self.cache.limit(&key, 150, Duration::from_secs(600)).await
    }

    async fn by_pincode(&self, pincode: &str) -> Result<Vec<Place>> {
        let (offices, center) = tokio::join!(self.post.offices(pincode), self.map.pincode(pincode));
        let center = match (center, offices.first()) {
            (Some(center), _) => center,
            (None, None) => return Ok(vec![]),
            (None, Some(office)) => {
                let district = format!("{}, {}", office.district, office.state);
                match self.names.suggest(&district).await?.into_iter().next() {
                    Some(center) => center,
                    None => return Ok(vec![]),
                }
            }
        };
        let places = villages(offices, center.latitude, center.longitude);
        Ok(if places.is_empty() {
            vec![center]
        } else {
            places
        })
    }

    pub async fn search(&self, user_id: Uuid, text: &str) -> Result<Vec<Place>> {
        let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
        if !(3..=100).contains(&text.chars().count()) {
            return Err(bad("Enter at least 3 letters, or a 6-digit pincode."));
        }
        let is_pincode = text.chars().all(|c| c.is_ascii_digit());
        if is_pincode && (text.len() != 6 || text.starts_with('0')) {
            return Err(bad("A pincode has 6 digits. Check it and try again."));
        }
        let key = format!("suggestions:{}", text.to_lowercase());
        if let Some(places) = self.cache.get(&key).await {
            return Ok(places);
        }
        self.limit(user_id).await?;
        let places = if is_pincode {
            self.by_pincode(&text).await?
        } else {
            self.names.suggest(&text).await?
        };
        if !places.is_empty() {
            self.cache.put(&key, &places, MONTH).await;
        }
        Ok(places)
    }

    pub async fn at(&self, user_id: Uuid, latitude: f64, longitude: f64) -> Result<Place> {
        check_point(latitude, longitude)?;
        let (lat, lon) = (format!("{latitude:.3}"), format!("{longitude:.3}"));
        let key = format!("place-at:{lat},{lon}");
        if let Some(place) = self.cache.get(&key).await {
            return Ok(place);
        }
        self.limit(user_id).await?;
        let named = self.map.at(&lat, &lon).await;
        let found = named.is_some();
        let place = Place {
            place: named.map_or_else(|| format!("{lat}, {lon}"), |p| p.place),
            latitude: lat.parse().unwrap_or(latitude),
            longitude: lon.parse().unwrap_or(longitude),
        };
        if found {
            self.cache.put(&key, &place, MONTH).await;
        }
        Ok(place)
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

pub async fn reverse(
    State(state): State<AppState>,
    session: Session,
    Query(point): Query<Point>,
) -> Result<Json<Place>> {
    let place = state
        .places
        .at(session.user_id, point.latitude, point.longitude)
        .await?;
    Ok(Json(place))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn office(name: &str) -> PostOffice {
        PostOffice {
            name: name.into(),
            district: "Guntur".into(),
            state: "Andhra Pradesh".into(),
        }
    }

    #[test]
    fn villages_are_named_once() {
        let offices = ["Tenali", "Tenali (Bazar)", "Guntur"].map(office).into();
        let names: Vec<String> = villages(offices, 16.2, 80.6)
            .into_iter()
            .map(|p| p.place)
            .collect();
        assert_eq!(
            names,
            ["Tenali, Guntur, Andhra Pradesh", "Guntur, Andhra Pradesh"]
        );
    }
}
