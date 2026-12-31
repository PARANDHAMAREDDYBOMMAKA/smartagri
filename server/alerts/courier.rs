use std::sync::Arc;

use serde_json::json;
use uuid::Uuid;

use super::{
    DELIVER_JOB,
    store::{AlertStore, Message},
};
use crate::{
    emails::{Email, Notice},
    error::Result,
    notify::{EmailSender, WhatsAppSender},
    qstash::QStash,
};

const MAX_ATTEMPTS: i32 = 5;

pub struct Courier {
    pub store: AlertStore,
    pub email: Arc<EmailSender>,
    pub whatsapp: Arc<WhatsAppSender>,
    pub queue: Option<Arc<QStash>>,
}

impl Courier {
    pub async fn dispatch(&self, deliveries: Vec<Uuid>) {
        for id in deliveries {
            if let Some(queue) = &self.queue {
                match queue.publish(DELIVER_JOB, &json!({ "id": id })).await {
                    Ok(()) => continue,
                    Err(e) => tracing::warn!("qstash publish failed, sending directly: {e:?}"),
                }
            }
            if let Err(e) = self.deliver(id).await {
                tracing::warn!("delivery failed: {e:?}");
            }
        }
    }

    pub async fn deliver(&self, id: Uuid) -> Result<()> {
        let Some(message) = self.store.claim(id).await? else {
            return Ok(());
        };
        match self.send(&message).await {
            Ok(true) => self.store.set_status(id, "sent").await,
            Ok(false) => self.store.set_status(id, "failed").await,
            Err(e) if message.attempts >= MAX_ATTEMPTS => {
                tracing::error!("giving up on delivery {id}: {e:?}");
                self.store.set_status(id, "failed").await
            }
            Err(e) => {
                self.store.set_status(id, "pending").await?;
                Err(e)
            }
        }
    }

    async fn send(&self, m: &Message) -> Result<bool> {
        match (m.channel.as_str(), &m.whatsapp_phone, &m.whatsapp_key) {
            ("email", ..) if m.email_enabled => {
                let email = Email::notice(&Notice {
                    name: &m.name,
                    place: m.place.as_deref().and_then(|p| p.split(',').next()),
                    kind: &m.kind,
                    severity: &m.severity,
                    date: m.for_date,
                    title: &m.title,
                    body: &m.body,
                });
                self.email.send(&m.email, &email).await?;
            }
            ("whatsapp", Some(phone), Some(key)) => {
                let text = format!("*{}*\n{}", m.title, m.body);
                self.whatsapp.send(phone, key, &text).await?;
            }
            _ => return Ok(false),
        }
        Ok(true)
    }
}
