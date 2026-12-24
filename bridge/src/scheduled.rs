//! Messages WhatsApp posts later, by itself. They leave now, sealed, and WhatsApp gives the key to everyone at the time.

use std::sync::Arc;

use axum::extract::State;
use axum::http::StatusCode;
use axum::routing::post;
use axum::{Json, Router};
use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use serde::Deserialize;
use serde_json::json;
use whatsapp_rust::waproto::protobuf::Message as _;
use whatsapp_rust::waproto::whatsapp as wa;
use whatsapp_rust::{MessageId, MessageRef, ScheduledAcknowledgement, ScheduledError};

use crate::api::{Answer, Refusal, Shared, answer, bytes, connected, done, failed, invalid, jid};
use crate::session::Session;

pub fn routes() -> Router<Arc<Session>> {
    Router::new().route("/v1/messages/scheduled", post(schedule)).route("/v1/messages/scheduled/cancel", post(cancel))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Later {
    recipient: String,
    #[serde(deserialize_with = "bytes")]
    message: Vec<u8>,
    /// Seconds since 1970.
    send_at: u64,
}

/// Without an answer of WhatsApp it is not a failure: the caller needs the ids to cancel what may have been scheduled.
async fn schedule(State(session): Shared, Json(asked): Json<Later>) -> Answer {
    let to = jid(&asked.recipient)?;
    if asked.message.is_empty() {
        return Err(invalid("Provide an encoded message."));
    }
    let message = wa::Message::decode_from_slice(&asked.message).map_err(|_| invalid("Provide an encoded message."))?;
    connected(&session)?;
    let mut prepared = session.client.scheduled().prepare(to, message, asked.send_at).map_err(refused)?;
    let id = prepared.message_ref().map_err(|x| invalid(&x.to_string()))?.id().to_string();
    let sent = prepared.publish().await.map_err(refused)?;
    let confirmed = settled(&sent.acknowledgement)?;
    answer(json!({
        "id": id,
        "keyId": prepared.reveal_key_id(),
        "key": STANDARD.encode(prepared.reveal_key().as_bytes()),
        "isConfirmed": confirmed,
    }))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Cancel {
    chat_jid: String,
    id: String,
    key_id: String,
}

async fn cancel(State(session): Shared, Json(asked): Json<Cancel>) -> Answer {
    let chat = jid(&asked.chat_jid)?;
    let id = MessageId::new(asked.id).map_err(|_| invalid("Provide a message ID."))?;
    let target = MessageRef::new(&chat, id, None, true).map_err(|x| invalid(&x.to_string()))?;
    if asked.key_id.is_empty() {
        return Err(invalid("Provide the ID of the key."));
    }
    connected(&session)?;
    let sent = session.client.scheduled().unschedule(&target, &asked.key_id).await.map_err(refused)?;
    if settled(&sent.acknowledgement)? {
        done()
    } else {
        Err(Refusal(StatusCode::GATEWAY_TIMEOUT, "WhatsApp did not confirm it.".into()))
    }
}

/// Whether WhatsApp confirmed it.
fn settled(answer: &ScheduledAcknowledgement) -> Result<bool, Refusal> {
    match answer {
        ScheduledAcknowledgement::Accepted => Ok(true),
        ScheduledAcknowledgement::Rejected { code, .. } => {
            log::warn!("WhatsApp refused a scheduled message ({code}).");
            Err(Refusal(StatusCode::SERVICE_UNAVAILABLE, "WhatsApp refused it.".into()))
        }
        _ => Ok(false),
    }
}

fn refused(error: ScheduledError) -> Refusal {
    let status = match error {
        ScheduledError::UnsupportedChat
        | ScheduledError::UnsupportedMessage
        | ScheduledError::OutsideWindow { .. }
        | ScheduledError::InvalidTimestamp => StatusCode::BAD_REQUEST,
        // WhatsApp gives this to some accounts only.
        ScheduledError::Disabled | ScheduledError::MediaDisabled => StatusCode::FORBIDDEN,
        other => return failed(other),
    };
    Refusal(status, error.to_string())
}
