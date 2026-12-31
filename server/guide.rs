mod advisor;
mod almanac;
mod calendar;
mod soil;
mod store;

use std::{sync::Arc, time::Duration};

use axum::{
    Json,
    extract::{Query, State},
};
use chrono::{NaiveDate, TimeDelta, Utc};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::PgPool;
use tokio::sync::Mutex;
use uuid::Uuid;

use crate::{
    AppState,
    assistant::prompt::weather_text,
    auth::session::Session,
    error::{Result, bad, unavailable},
    model::ModelClient,
    redis::Redis,
    research::Research,
    weather::{WeatherService, india_today, model::Weather},
};
use advisor::{Advisor, CropGuide, Price, Season, SoilAdvice, Step, Task};
use almanac::Almanac;
use calendar::Karthi;
use soil::{SoilMap, SoilReading};
use store::{Field, FieldStore};

const SOILS: [&str; 4] = ["black", "red", "alluvial", "sandy"];
const WATER_SOURCES: [&str; 4] = ["rain", "borewell", "canal", "tank"];
const FURTHEST_SOWING_DAYS: i64 = 400;
const LONGEST_READING: Duration = Duration::from_secs(40);
const HOURS: u64 = 3600;
const DAYS: u64 = 24 * HOURS;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DatedStep {
    #[serde(flatten)]
    step: Step,
    starts: NaiveDate,
    ends: NaiveDate,
    state: &'static str,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Progress {
    name: String,
    telugu_name: String,
    sown_on: NaiveDate,
    day: i64,
    days: i64,
    steps: Vec<DatedStep>,
}

impl Progress {
    fn new(guide: CropGuide, sown_on: NaiveDate, today: NaiveDate) -> Self {
        let day = (today - sown_on).num_days();
        let steps = guide
            .steps
            .into_iter()
            .map(|step| DatedStep {
                starts: sown_on + TimeDelta::days(step.start_day),
                ends: sown_on + TimeDelta::days(step.end_day),
                state: if day > step.end_day {
                    "done"
                } else if day >= step.start_day {
                    "now"
                } else {
                    "later"
                },
                step,
            })
            .collect();
        Self {
            name: guide.name,
            telugu_name: guide.telugu_name,
            days: guide.days_to_harvest,
            sown_on,
            day,
            steps,
        }
    }

    fn step(&self, state: &str) -> Option<&DatedStep> {
        self.steps.iter().find(|s| s.state == state)
    }

    fn describe(&self) -> String {
        let named = |step: Option<&DatedStep>| {
            step.map_or_else(
                || "none".into(),
                |s| {
                    format!(
                        "{} ({} to {}): {}",
                        s.step.title,
                        s.starts.format("%-d %B"),
                        s.ends.format("%-d %B"),
                        s.step.how
                    )
                },
            )
        };
        format!(
            "Crop: {}. Sowing date {}. Today is day {} of about {}.\nCurrent step: {}\nNext step: {}",
            self.name,
            self.sown_on.format("%-d %B %Y"),
            self.day,
            self.days,
            named(self.step("now")),
            named(self.step("later"))
        )
    }
}

impl Field {
    fn progress(&self, today: NaiveDate) -> Option<Progress> {
        let guide = self.crop_guide.as_ref()?.0.clone();
        Some(Progress::new(guide, self.sown_on?, today))
    }

    fn ground(&self) -> String {
        format!(
            "Soil colour or type, as the farmer sees it: {}. Water source: {}.",
            self.soil_type.as_deref().unwrap_or("not known"),
            match self.water_source.as_deref() {
                Some("rain") => "rain only, no irrigation",
                Some(source) => source,
                None => "not known",
            }
        )
    }

    fn season_key(&self, karthi: &Karthi) -> String {
        self.cache_key(&format!("season:{}:{}", karthi.from, karthi.number))
    }

    fn cache_key(&self, name: &str) -> String {
        format!(
            "{name}:v7:{:.1},{:.1}:{}:{}",
            self.latitude,
            self.longitude,
            self.soil_type.as_deref().unwrap_or("-"),
            self.water_source.as_deref().unwrap_or("-")
        )
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Today {
    place: String,
    soil_type: Option<String>,
    water_source: Option<String>,
    weather: Weather,
    warnings: Value,
    crop: Option<Progress>,
    karthi: Karthi,
    next_karthi: Karthi,
}

#[derive(Serialize, Deserialize)]
pub struct SoilReport {
    kind: String,
    reading: SoilReading,
    advice: Option<SoilAdvice>,
}

pub struct GuideService {
    fields: FieldStore,
    almanac: Almanac,
    research: Arc<Research>,
    soil: SoilMap,
    advisor: Advisor,
    weather: Arc<WeatherService>,
    cache: Arc<Redis>,
    writing: Mutex<()>,
}

impl GuideService {
    pub fn new(
        db: PgPool,
        http: reqwest::Client,
        cache: Arc<Redis>,
        weather: Arc<WeatherService>,
        model: Arc<ModelClient>,
        research: Arc<Research>,
    ) -> Self {
        Self {
            fields: FieldStore::new(db),
            almanac: Almanac::new(research.clone()),
            research,
            soil: SoilMap::new(http, cache.clone()),
            advisor: Advisor::new(model),
            weather,
            cache,
            writing: Mutex::new(()),
        }
    }

    async fn field(&self, user_id: Uuid) -> Result<Field> {
        self.fields
            .field(user_id)
            .await?
            .ok_or(bad("Set your farm's location first."))
    }

    async fn limit(&self, user_id: Uuid) -> Result<()> {
        let key = format!("guide:{user_id}");
        self.cache.limit(&key, 30, Duration::from_secs(DAYS)).await
    }

    async fn farm_text(
        &self,
        field: &Field,
        reading: Option<&SoilReading>,
        today: NaiveDate,
    ) -> String {
        let karthi = self.almanac.name(Karthi::on(today)).await;
        let next = self.almanac.name(karthi.next()).await;
        let mut lines = vec![
            format!("Date: {}.", today.format("%A %-d %B %Y")),
            format!("Karthi now: {}.", karthi.describe()),
            format!("Karthi next: {}.", next.describe()),
            format!("Farm: {}, India.", field.place),
            field.ground(),
        ];
        if let Some(reading) = reading {
            lines.push(format!("Soil map estimate: {}.", reading.describe()));
        }
        if let Some(crop) = field.progress(today) {
            lines.push(crop.describe());
        }
        lines.join("\n")
    }

    async fn today(&self, user_id: Uuid) -> Result<Today> {
        let today = india_today();
        let (field, warnings) =
            tokio::try_join!(self.field(user_id), self.fields.warnings(user_id, today))?;
        let weather = self
            .weather
            .forecast(field.latitude, field.longitude)
            .await?;
        let karthi = self.almanac.name(Karthi::on(today)).await;
        Ok(Today {
            crop: field.progress(today),
            next_karthi: self.almanac.name(karthi.next()).await,
            karthi,
            warnings,
            weather,
            place: field.place,
            soil_type: field.soil_type,
            water_source: field.water_source,
        })
    }

    async fn season(&self, user_id: Uuid) -> Result<Season> {
        let today = india_today();
        let mut field = self.field(user_id).await?;
        field.crop_guide = None;
        let karthi = Karthi::on(today);
        let key = field.season_key(&karthi);
        if let Some(season) = self.cache.get(&key).await {
            return Ok(season);
        }
        let _turn = self.writing.lock().await;
        if let Some(season) = self.cache.get(&key).await {
            return Ok(season);
        }
        self.limit(user_id).await?;
        let (reading, almanac) = tokio::join!(
            self.soil.at(field.latitude, field.longitude),
            self.almanac.entry(&karthi)
        );
        let almanac = almanac.and_then(|entry| entry.text()).ok_or(unavailable(
            "The farm almanac has no work listed for this karthi.",
        ))?;
        let farm = self.farm_text(&field, reading.as_ref(), today).await;
        let season = self.advisor.season(&farm, &almanac).await?;
        self.cache
            .put(&key, &season, Duration::from_secs(20 * DAYS))
            .await;
        Ok(season)
    }

    async fn tasks(&self, user_id: Uuid) -> Result<Vec<Task>> {
        let today = india_today();
        let field = self.field(user_id).await?;
        let Some(crop) = field.progress(today) else {
            return Ok(vec![]);
        };
        let crop = format!("{}:{}", crop.name, crop.sown_on);
        let quarter = Utc::now().timestamp() / (6 * HOURS as i64);
        let key = field.cache_key(&format!("tasks:{user_id}:{quarter}:{crop}"));
        if let Some(tasks) = self.cache.get(&key).await {
            return Ok(tasks);
        }
        let weather = self
            .weather
            .forecast(field.latitude, field.longitude)
            .await?;
        self.limit(user_id).await?;
        let farm = self.farm_text(&field, None, today).await;
        let tasks = self
            .advisor
            .tasks(&farm, &weather_text(&field.place, &weather))
            .await?;
        self.cache
            .put(&key, &tasks, Duration::from_secs(6 * HOURS))
            .await;
        Ok(tasks)
    }

    async fn soil_report(&self, user_id: Uuid) -> Result<SoilReport> {
        let mut field = self.field(user_id).await?;
        field.crop_guide = None;
        let key = field.cache_key("soil-report");
        if let Some(report) = self.cache.get(&key).await {
            return Ok(report);
        }
        let reading = self
            .soil
            .at(field.latitude, field.longitude)
            .await
            .ok_or(unavailable(
                "The soil map has no answer for this spot right now. Try again later.",
            ))?;
        self.limit(user_id).await?;
        let farm = self.farm_text(&field, None, india_today()).await;
        let advice = self.advisor.soil(&farm, &reading.describe()).await.ok();
        let complete = advice.is_some();
        let report = SoilReport {
            kind: reading.texture().into(),
            reading,
            advice,
        };
        if complete {
            self.cache
                .put(&key, &report, Duration::from_secs(90 * DAYS))
                .await;
        }
        Ok(report)
    }

    async fn start_crop(&self, user_id: Uuid, name: &str, sown_on: NaiveDate) -> Result<()> {
        let mut field = self.field(user_id).await?;
        field.crop_guide = None;
        let key = field.cache_key(&format!("crop:{}", name.to_lowercase()));
        let saved: Option<CropGuide> = self.cache.get(&key).await;
        let guide = match saved {
            Some(guide) => guide,
            None => {
                self.limit(user_id).await?;
                let reading = self.soil.at(field.latitude, field.longitude).await;
                let farm = self
                    .farm_text(&field, reading.as_ref(), india_today())
                    .await;
                let question = format!("how to grow {name}, field preparation, season, harvest");
                let reading_pages = self.research.find("crops", &question);
                let pages: Vec<String> = tokio::time::timeout(LONGEST_READING, reading_pages)
                    .await
                    .unwrap_or_default()
                    .into_iter()
                    .map(|page| page.text)
                    .collect();
                let guide = self
                    .advisor
                    .crop_guide(&farm, name, &pages.join("\n\n"))
                    .await?;
                if guide.is_crop {
                    self.cache
                        .put(&key, &guide, Duration::from_secs(60 * DAYS))
                        .await;
                }
                guide
            }
        };
        if !guide.is_crop {
            return Err(bad(
                "That does not look like a crop. Check the name and try again.",
            ));
        }
        self.fields
            .save_crop(user_id, Some((&guide, sown_on)))
            .await
    }

    async fn price(&self, user_id: Uuid, crop: &str) -> Result<Price> {
        let field = self.field(user_id).await?;
        let key = format!("price:{}:{}", field.place, crop.to_lowercase());
        if let Some(price) = self.cache.get(&key).await {
            return Ok(price);
        }
        self.limit(user_id).await?;
        let question = format!("{crop} price in {}", field.place);
        let mut answer: Option<Price> = None;
        for source in self.research.sources("prices").await? {
            let Some(page) = self.research.follow(&source, &question).await else {
                continue;
            };
            let price = self
                .advisor
                .price(crop, &field.place, &page.text, &page.source, &page.url)
                .await?;
            let found = price.found;
            answer = Some(price);
            if found {
                break;
            }
        }
        let price = answer.ok_or(unavailable(
            "The market websites could not be read. Try again later.",
        ))?;
        self.cache
            .put(&key, &price, Duration::from_secs(3 * HOURS))
            .await;
        Ok(price)
    }

    pub async fn describe(&self, user_id: Uuid) -> Result<String> {
        let field = self.field(user_id).await?;
        let today = india_today();
        let karthi = Karthi::on(today);
        let season_key = field.season_key(&karthi);
        let (reading, almanac, season) = tokio::join!(
            self.soil.at(field.latitude, field.longitude),
            self.almanac.entry(&karthi),
            self.cache.get::<Season>(&season_key)
        );
        let farm = self.farm_text(&field, reading.as_ref(), today).await;
        if let Some(season) = season {
            return Ok(format!(
                "{farm}\n\nFarm almanac work for this karthi, checked for this farm:\n{}",
                season.describe()
            ));
        }
        Ok(match almanac.and_then(|entry| entry.text()) {
            Some(work) => {
                format!("{farm}\n\nFarm almanac for this karthi, in Telugu:\n{work}")
            }
            None => farm,
        })
    }
}

fn check_sowing(sown_on: NaiveDate) -> Result<()> {
    if (sown_on - india_today()).num_days().abs() > FURTHEST_SOWING_DAYS {
        return Err(bad("Choose a sowing date within a year of today."));
    }
    Ok(())
}

pub async fn today(State(state): State<AppState>, session: Session) -> Result<Json<Today>> {
    Ok(Json(state.guide.today(session.user_id).await?))
}

pub async fn season(State(state): State<AppState>, session: Session) -> Result<Json<Season>> {
    Ok(Json(state.guide.season(session.user_id).await?))
}

pub async fn tasks(State(state): State<AppState>, session: Session) -> Result<Json<Vec<Task>>> {
    Ok(Json(state.guide.tasks(session.user_id).await?))
}

pub async fn soil(State(state): State<AppState>, session: Session) -> Result<Json<SoilReport>> {
    Ok(Json(state.guide.soil_report(session.user_id).await?))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Ground {
    soil_type: Option<String>,
    water_source: Option<String>,
}

pub async fn save_ground(
    State(state): State<AppState>,
    session: Session,
    Json(ground): Json<Ground>,
) -> Result<Json<Value>> {
    let known = |value: &Option<String>, options: &[&str]| {
        value.as_deref().is_none_or(|v| options.contains(&v))
    };
    if !known(&ground.soil_type, &SOILS) || !known(&ground.water_source, &WATER_SOURCES) {
        return Err(bad("Choose a soil and water source from the list."));
    }
    state
        .guide
        .fields
        .save_ground(
            session.user_id,
            ground.soil_type.as_deref(),
            ground.water_source.as_deref(),
        )
        .await?;
    Ok(Json(json!({ "ok": true })))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StartCrop {
    name: String,
    sown_on: NaiveDate,
}

pub async fn start_crop(
    State(state): State<AppState>,
    session: Session,
    Json(start): Json<StartCrop>,
) -> Result<Json<Value>> {
    check_sowing(start.sown_on)?;
    let name = start.name.trim();
    let valid = (2..=40).contains(&name.chars().count())
        && name
            .chars()
            .all(|c| c.is_alphabetic() || !c.is_ascii() || matches!(c, ' ' | '-' | '(' | ')'));
    if !valid {
        return Err(bad("Type the name of a crop, such as groundnut."));
    }
    state
        .guide
        .start_crop(session.user_id, name, start.sown_on)
        .await?;
    Ok(Json(json!({ "ok": true })))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SowingDate {
    sown_on: NaiveDate,
}

pub async fn move_sowing(
    State(state): State<AppState>,
    session: Session,
    Json(date): Json<SowingDate>,
) -> Result<Json<Value>> {
    check_sowing(date.sown_on)?;
    if !state
        .guide
        .fields
        .move_sowing(session.user_id, date.sown_on)
        .await?
    {
        return Err(bad("Choose a crop first."));
    }
    Ok(Json(json!({ "ok": true })))
}

pub async fn stop_crop(State(state): State<AppState>, session: Session) -> Result<Json<Value>> {
    state.guide.fields.save_crop(session.user_id, None).await?;
    Ok(Json(json!({ "ok": true })))
}

#[derive(Deserialize)]
pub struct CropName {
    crop: String,
}

pub async fn price(
    State(state): State<AppState>,
    session: Session,
    Query(query): Query<CropName>,
) -> Result<Json<Price>> {
    let crop = query.crop.trim();
    if !(2..=40).contains(&crop.chars().count()) {
        return Err(bad("Choose a crop first."));
    }
    Ok(Json(state.guide.price(session.user_id, crop).await?))
}
