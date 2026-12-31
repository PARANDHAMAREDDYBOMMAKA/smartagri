use std::{sync::Arc, time::Duration};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::redis::Redis;

const SEASON: Duration = Duration::from_secs(90 * 86_400);
const NEARBY_DEGREES: [(f64, f64); 4] = [(0.0, 0.0), (0.015, 0.0), (0.0, 0.015), (-0.015, -0.015)];

#[derive(Serialize, Deserialize)]
pub struct SoilReading {
    pub clay: f64,
    pub sand: f64,
    pub ph: f64,
    pub carbon: f64,
}

impl SoilReading {
    pub fn texture(&self) -> &'static str {
        let (clay, sand) = (self.clay, self.sand);
        let silt = 100.0 - clay - sand;
        if clay >= 40.0 {
            if sand > 45.0 { "sandy clay" } else { "clay" }
        } else if clay >= 27.0 {
            if sand > 45.0 {
                "sandy clay loam"
            } else if sand > 20.0 {
                "clay loam"
            } else {
                "silty clay loam"
            }
        } else if sand - clay > 70.0 {
            "sand"
        } else if clay >= 20.0 && silt < 28.0 && sand > 45.0 {
            "sandy clay loam"
        } else if sand > 52.0 || (clay < 7.0 && silt < 50.0) {
            "sandy loam"
        } else if silt >= 50.0 {
            "silt loam"
        } else {
            "loam"
        }
    }

    pub fn describe(&self) -> String {
        format!(
            "{}, clay {:.0}%, sand {:.0}%, pH {:.1}, organic carbon {:.2}%",
            self.texture(),
            self.clay,
            self.sand,
            self.ph,
            self.carbon
        )
    }
}

fn read(reply: &Value) -> Option<SoilReading> {
    let layers = reply.pointer("/properties/layers")?.as_array()?;
    let value = |name: &str| {
        let layer = layers.iter().find(|layer| layer["name"] == name)?;
        let mean = layer.pointer("/depths/0/values/mean")?.as_f64()?;
        Some(mean / layer.pointer("/unit_measure/d_factor")?.as_f64()?)
    };
    Some(SoilReading {
        clay: value("clay")?,
        sand: value("sand")?,
        ph: value("phh2o")?,
        carbon: value("soc")? / 10.0,
    })
}

pub struct SoilMap {
    http: reqwest::Client,
    cache: Arc<Redis>,
}

impl SoilMap {
    pub fn new(http: reqwest::Client, cache: Arc<Redis>) -> Self {
        Self { http, cache }
    }

    async fn request(&self, latitude: f64, longitude: f64) -> reqwest::Result<Value> {
        self.http
            .get("https://rest.isric.org/soilgrids/v2.0/properties/query")
            .query(&[("lat", latitude), ("lon", longitude)])
            .query(&[
                ("property", "clay"),
                ("property", "sand"),
                ("property", "phh2o"),
                ("property", "soc"),
                ("depth", "5-15cm"),
                ("value", "mean"),
            ])
            .timeout(Duration::from_secs(12))
            .send()
            .await?
            .error_for_status()?
            .json()
            .await
    }

    pub async fn at(&self, latitude: f64, longitude: f64) -> Option<SoilReading> {
        let key = format!("soil:{latitude:.2},{longitude:.2}");
        if let Some(soil) = self.cache.get(&key).await {
            return Some(soil);
        }
        for (north, east) in NEARBY_DEGREES {
            let reply = self
                .request(latitude + north, longitude + east)
                .await
                .inspect_err(|e| tracing::warn!("soil map failed: status {:?}", e.status()))
                .ok()?;
            if let Some(soil) = read(&reply) {
                self.cache.put(&key, &soil, SEASON).await;
                return Some(soil);
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn units_are_converted() {
        let layer = |name: &str, factor: i32, mean: Option<i32>| {
            json!({ "name": name, "unit_measure": { "d_factor": factor },
                "depths": [{ "values": { "mean": mean } }] })
        };
        let reply = |clay| {
            json!({ "properties": { "layers": [
                layer("clay", 10, clay), layer("sand", 10, Some(380)),
                layer("phh2o", 10, Some(71)), layer("soc", 10, Some(62))
            ] } })
        };
        let soil = read(&reply(Some(349))).unwrap();
        assert_eq!(
            soil.describe(),
            "clay loam, clay 35%, sand 38%, pH 7.1, organic carbon 0.62%"
        );
        assert!(read(&reply(None)).is_none());
    }
}
