//! The account itself, its contacts and, on WhatsApp Business, its labels, quick replies and the catalogs.

use std::sync::Arc;

use axum::extract::{Query, State};
use axum::routing::{delete, get, post, put};
use axum::{Json, Router};
use serde::Deserialize;
use serde_json::{Value, json};
use whatsapp_rust::features::{CatalogOptions, PollVoteCiphertext, Price, Product, PushNameOutcome};
use whatsapp_rust::voip::CallLinkMedia;
use whatsapp_rust::{MessageId, PollError};

use crate::api::{
    Answer, One, Read, Refusal, Shared, answer, bytes, connected, creator_or_self, done, failed, invalid, jid,
};
use crate::events;
use crate::session::Session;

pub fn routes() -> Router<Arc<Session>> {
    Router::new()
        .route("/v1/profile", get(profile))
        .route("/v1/profile/name", put(rename))
        .route("/v1/profile/about", put(about))
        .route("/v1/profile/photo", delete(remove_photo))
        .route("/v1/profile/disappearing", put(disappearing))
        .route("/v1/account/restriction", get(restriction))
        .route("/v1/account/new-chats", get(new_chats))
        .route("/v1/contacts", put(save_contact).delete(remove_contact))
        .route("/v1/users/presence/unsubscribe", post(unfollow))
        .route("/v1/messages/played", post(played))
        .route("/v1/polls/open-vote", post(open_vote))
        .route("/v1/calls/link", post(call_link))
        .route("/v1/business/profile", get(business))
        .route("/v1/business/catalog", get(catalog))
        .route("/v1/labels", get(labels).put(save_label).delete(delete_label))
        .route("/v1/labels/use", put(use_label))
        .route("/v1/quick-replies", put(save_reply).delete(delete_reply))
}

/// The ids and the name of the account, known without asking WhatsApp.
async fn profile(State(session): Shared) -> Answer {
    let own = |jid: Option<whatsapp_rust::Jid>| jid.map(|x| x.to_non_ad().to_string());
    let name = Some(session.client.push_name()).filter(|x| !x.is_empty());
    answer(json!({ "phoneNumber": own(session.client.pn()), "lid": own(session.client.lid()), "name": name }))
}

#[derive(Deserialize)]
struct Text {
    text: String,
}

async fn rename(State(session): Shared, Json(asked): Json<Text>) -> Answer {
    let name = asked.text.trim();
    if name.is_empty() {
        return Err(invalid("Provide a name."));
    }
    connected(&session)?;
    if let PushNameOutcome::SyncPending { source } =
        session.client.profile().set_push_name(name).await.map_err(failed)?
    {
        log::warn!("The new name did not reach the other devices: {source}");
    }
    done()
}

async fn about(State(session): Shared, Json(asked): Json<Text>) -> Answer {
    connected(&session)?;
    session.client.profile().set_status_text(&asked.text).await.map_err(failed)?;
    done()
}

async fn remove_photo(State(session): Shared) -> Answer {
    connected(&session)?;
    session.client.profile().remove_profile_picture().await.map_err(failed)?;
    done()
}

#[derive(Deserialize)]
struct Seconds {
    seconds: u32,
}

/// For the chats started from now on.
async fn disappearing(State(session): Shared, Json(asked): Json<Seconds>) -> Answer {
    connected(&session)?;
    session.client.set_default_disappearing_mode(asked.seconds).await.map_err(failed)?;
    done()
}

/// Whether WhatsApp keeps the account from starting chats for a while.
async fn restriction(State(session): Shared) -> Answer {
    connected(&session)?;
    let found = session.client.mex().fetch_reachout_timelock().await.map_err(failed)?;
    answer(json!({
        "isActive": found.is_active,
        "kind": found.enforcement_type,
        "endsAt": events::ends_at(&found),
    }))
}

/// How many chats the account can still start, in the accounts WhatsApp limits.
async fn new_chats(State(session): Shared) -> Answer {
    connected(&session)?;
    let found = session.client.mex().fetch_new_chat_message_capping_info().await.map_err(failed)?;
    answer(json!({
        "status": found.capping_status.as_ref().map(|x| x.as_str()),
        "limit": found.total_quota,
        "used": found.used_quota,
        "startedAt": found.cycle_start_timestamp.and_then(events::seconds),
        "endsAt": found.cycle_end_timestamp.and_then(events::seconds),
    }))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Contact {
    jid: String,
    full_name: String,
    first_name: Option<String>,
    on_phone: bool,
}

async fn save_contact(State(session): Shared, Json(asked): Json<Contact>) -> Answer {
    let person = phone(&asked.jid)?;
    if asked.full_name.trim().is_empty() {
        return Err(invalid("Provide a name."));
    }
    connected(&session)?;
    let actions = session.client.chat_actions();
    actions.save_contact(&person, Some(asked.full_name), asked.first_name, asked.on_phone).await.map_err(failed)?;
    done()
}

async fn remove_contact(State(session): Shared, Query(asked): Query<One>) -> Answer {
    let person = phone(&asked.jid)?;
    connected(&session)?;
    session.client.chat_actions().remove_contact(&person).await.map_err(failed)?;
    done()
}

/// The address book is of phone numbers.
fn phone(text: &str) -> Result<whatsapp_rust::Jid, Refusal> {
    let person = jid(text)?.to_non_ad();
    if person.is_pn() { Ok(person) } else { Err(invalid("Provide a phone number.")) }
}

async fn unfollow(State(session): Shared, Json(asked): Json<One>) -> Answer {
    let person = jid(&asked.jid)?;
    connected(&session)?;
    session.client.presence().unsubscribe(&person).await.map_err(failed)?;
    done()
}

async fn played(State(session): Shared, Json(asked): Json<Read>) -> Answer {
    let (chat, sender) = asked.checked()?;
    connected(&session)?;
    let ids: Vec<&str> = asked.ids.iter().map(String::as_str).collect();
    session.client.mark_as_played(&chat, sender.as_ref(), &ids).await.map_err(failed)?;
    done()
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ClosedVote {
    poll_id: String,
    /// None for a poll of the account.
    creator_jid: Option<String>,
    voter_jid: String,
    #[serde(deserialize_with = "bytes")]
    secret: Vec<u8>,
    #[serde(deserialize_with = "bytes")]
    payload: Vec<u8>,
    #[serde(deserialize_with = "bytes")]
    iv: Vec<u8>,
}

/// The hashes of the options chosen. It needs no connection.
async fn open_vote(State(session): Shared, Json(asked): Json<ClosedVote>) -> Answer {
    let creator = asked.creator_jid.as_deref().map(jid).transpose()?;
    let (creator, voter) = (creator_or_self(&session, creator)?, jid(&asked.voter_jid)?);
    let vote = PollVoteCiphertext { enc_payload: &asked.payload, enc_iv: &asked.iv };
    let polls = session.client.polls();
    let chosen = polls
        .decrypt_vote_raw(vote, &asked.secret, &asked.poll_id, &creator, &voter)
        .await
        .map_err(|_: PollError| invalid("The vote does not open with this secret."))?;
    answer(chosen.iter().map(|x| encoded(x)).collect::<Vec<_>>())
}

fn encoded(bytes: &[u8]) -> String {
    use base64::Engine;
    base64::engine::general_purpose::STANDARD.encode(bytes)
}

#[derive(Deserialize)]
struct Link {
    video: bool,
}

async fn call_link(State(session): Shared, Json(asked): Json<Link>) -> Answer {
    connected(&session)?;
    let media = if asked.video { CallLinkMedia::Video } else { CallLinkMedia::Audio };
    answer(session.client.voip().create_call_link(media).await.map_err(failed)?.url())
}

async fn business(State(session): Shared, Query(asked): Query<One>) -> Answer {
    let person = jid(&asked.jid)?;
    connected(&session)?;
    let found = session.client.get_business_profile(&person).await.map_err(failed)?;
    let found = found.ok_or_else(|| Refusal(axum::http::StatusCode::NOT_FOUND, "It is not a business.".into()))?;
    answer(json!({
        "description": found.description,
        "email": found.email,
        "websites": found.website,
        "categories": found.categories.iter().map(|x| &x.name).collect::<Vec<_>>(),
        "address": found.address,
        "timeZone": found.business_hours.timezone,
        "hours": found.business_hours.business_config.iter().flatten().map(|x| json!({
            "day": x.day_of_week.as_str(),
            "mode": x.mode.as_str(),
            "opensAtMinute": x.open_time,
            "closesAtMinute": x.close_time,
        })).collect::<Vec<_>>(),
    }))
}

#[derive(Deserialize)]
struct Page {
    jid: String,
    after: Option<String>,
}

async fn catalog(State(session): Shared, Query(asked): Query<Page>) -> Answer {
    let person = jid(&asked.jid)?;
    connected(&session)?;
    let mut options = CatalogOptions::default();
    if let Some(after) = asked.after {
        options = options.with_after(after);
    }
    let found = session.client.business().get_catalog(&person, &options).await.map_err(failed)?;
    answer(json!({ "products": found.products.iter().map(product).collect::<Vec<_>>(), "after": found.after_cursor }))
}

fn product(x: &Product) -> Value {
    // WhatsApp counts prices in thousandths.
    let price = |x: &Price| json!({ "thousandths": x.amount_1000, "currency": x.currency });
    let image =
        |x: &whatsapp_rust::features::ProductImage| x.original_image_url.clone().or(x.request_image_url.clone());
    json!({
        "id": x.id,
        "code": x.retailer_id,
        "name": x.name,
        "description": x.description,
        "url": x.url,
        "price": x.price.as_ref().map(price),
        "salePrice": x.sale_price.as_ref().map(|x| price(&x.price)),
        "isHidden": x.is_hidden.unwrap_or(false),
        "images": x.images.iter().filter_map(image).collect::<Vec<_>>(),
    })
}

async fn labels(State(session): Shared) -> Answer {
    let found = session.client.labels().view().await.map_err(failed)?;
    answer(
        found
            .labels
            .iter()
            .map(|label| {
                let of = found.memberships.iter().filter(|x| x.label_id == label.id);
                json!({
                    "id": label.id,
                    "name": label.name,
                    "color": label.color,
                    "chats": of.map(|x| x.chat_jid.to_string()).collect::<Vec<_>>(),
                })
            })
            .collect::<Vec<_>>(),
    )
}

#[derive(Deserialize)]
struct Label {
    id: String,
    name: String,
    color: i32,
}

async fn save_label(State(session): Shared, Json(asked): Json<Label>) -> Answer {
    if asked.id.is_empty() || asked.name.trim().is_empty() {
        return Err(invalid("Provide the ID and the name of the label."));
    }
    connected(&session)?;
    session.client.labels().create_label(&asked.id, asked.name.trim(), asked.color).await.map_err(failed)?;
    done()
}

#[derive(Deserialize)]
struct Named {
    id: String,
}

async fn delete_label(State(session): Shared, Query(asked): Query<Named>) -> Answer {
    connected(&session)?;
    session.client.labels().delete_label(&asked.id).await.map_err(failed)?;
    done()
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Labeled {
    id: String,
    chat_jid: String,
    message_id: Option<String>,
    on: bool,
}

async fn use_label(State(session): Shared, Json(asked): Json<Labeled>) -> Answer {
    let chat = jid(&asked.chat_jid)?;
    let message =
        asked.message_id.map(MessageId::new).transpose().map_err(|_| invalid("Provide the ID of the message."))?;
    connected(&session)?;
    let labels = session.client.labels();
    match (&message, asked.on) {
        (None, true) => labels.add_chat_label(&asked.id, &chat).await,
        (None, false) => labels.remove_chat_label(&asked.id, &chat).await,
        (Some(message), true) => labels.add_message_label(&asked.id, &chat, message).await,
        (Some(message), false) => labels.remove_message_label(&asked.id, &chat, message).await,
    }
    .map_err(failed)?;
    done()
}

#[derive(Deserialize)]
struct Reply {
    id: String,
    shortcut: String,
    message: String,
    #[serde(default)]
    keywords: Vec<String>,
}

async fn save_reply(State(session): Shared, Json(asked): Json<Reply>) -> Answer {
    if asked.id.is_empty() || asked.shortcut.is_empty() || asked.message.is_empty() {
        return Err(invalid("Provide the ID, the shortcut and the message."));
    }
    connected(&session)?;
    let replies = session.client.quick_replies();
    replies.set_quick_reply(&asked.id, &asked.shortcut, &asked.message, asked.keywords, 0).await.map_err(failed)?;
    done()
}

async fn delete_reply(State(session): Shared, Query(asked): Query<Named>) -> Answer {
    connected(&session)?;
    session.client.quick_replies().delete_quick_reply(&asked.id).await.map_err(failed)?;
    done()
}
