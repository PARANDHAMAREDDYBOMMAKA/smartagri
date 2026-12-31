use std::time::Duration;

use serde::Deserialize;

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct Reply {
    post_office: Option<Vec<PostOffice>>,
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct PostOffice {
    pub name: String,
    pub state: String,
    #[serde(default)]
    pub block: Option<String>,
}

pub struct IndiaPost {
    http: reqwest::Client,
}

impl IndiaPost {
    pub fn new(http: reqwest::Client) -> Self {
        Self { http }
    }

    async fn request(&self, pincode: &str) -> reqwest::Result<Vec<Reply>> {
        self.http
            .get(format!("https://api.postalpincode.in/pincode/{pincode}"))
            .timeout(Duration::from_secs(8))
            .send()
            .await?
            .error_for_status()?
            .json()
            .await
    }

    pub async fn offices(&self, pincode: &str) -> Vec<PostOffice> {
        match self.request(pincode).await {
            Ok(replies) => replies
                .into_iter()
                .filter_map(|r| r.post_office)
                .flatten()
                .collect(),
            Err(e) => {
                tracing::warn!("pincode lookup failed: {}", e.without_url());
                vec![]
            }
        }
    }
}
