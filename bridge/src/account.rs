//! The account itself, its contacts and, on WhatsApp Business, its labels, quick replies and the catalogs.

use std::sync::Arc;
use std::time::Duration;

use axum::extract::{Query, State};
use axum::routing::{delete, get, post, put};
use axum::{Json, Router};
use serde::Deserialize;
use serde_json::{Value, json};
use whatsapp_rust::features::{
    CatalogOptions, ClearChatOptions, MediaDeletion, PollVoteCiphertext, Price, Product, PushNameOutcome,
    StarredMessages, TextStatusExpiry, UsernameLookup,
};
use whatsapp_rust::voip::CallLinkMedia;
use whatsapp_rust::wacore_binary::JidExt as _;
use whatsapp_rust::{MessageId, MessageSecret, PollError};

use crate::api::{
    Answer, One, Read, Refusal, Shared, answer, bytes, connected, creator_or_self, done, failed, invalid, jid, jids,
};
use crate::events;
use crate::session::Session;

pub fn routes() -> Router<Arc<Session>> {
    Router::new()
        .route("/v1/profile", get(profile))
        .route("/v1/profile/name", put(rename))
        .route("/v1/profile/about", put(about))
        .route("/v1/profile/photo", delete(remove_photo))
        .route("/v1/profile/text-status", put(set_text_status).delete(clear_text_status))
        .route("/v1/profile/disappearing", put(disappearing))
        .route("/v1/account/restriction", get(restriction))
        .route("/v1/account/new-chats", get(new_chats))
        .route("/v1/settings/link-previews", get(link_previews).put(set_link_previews))
        .route("/v1/settings/keep-archived", put(set_keep_archived))
        .route("/v1/favorites", put(set_favorites))
        .route("/v1/chats/clear", post(clear_chat))
        .route("/v1/chats/delete", post(delete_chat))
        .route("/v1/chats/lock", put(lock_chat))
        .route("/v1/status-updates/mute", put(mute_status))
        .route("/v1/contacts", put(save_contact).delete(remove_contact))
        .route("/v1/users/username", post(find_by_username))
        .route("/v1/users/presence/unsubscribe", post(unfollow))
        .route("/v1/messages/played", post(played))
        .route("/v1/polls/open-vote", post(open_vote))
        .route("/v1/polls/aggregate-votes", post(aggregate_votes))
        .route("/v1/calls/link", post(call_link))
        .route("/v1/business/profile", get(business))
        .route("/v1/business/catalog", get(catalog))
        .route("/v1/labels", get(labels).put(save_label).delete(delete_label))
        .route("/v1/labels/use", put(use_label))
        .route("/v1/quick-replies", put(save_reply).delete(delete_reply))
        .route("/v1/newsletters/capabilities", get(newsletter_capabilities))
        .route("/v1/newsletters/capabilities/all", get(all_newsletter_capabilities))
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
    let secret = MessageSecret::try_from(asked.secret.as_slice())
        .map_err(|_| invalid("The vote does not open with this secret."))?;
    let vote = PollVoteCiphertext { enc_payload: &asked.payload, enc_iv: &asked.iv };
    let polls = session.client.polls();
    let chosen = polls
        .decrypt_vote_raw(vote, &secret, &asked.poll_id, &creator, &voter)
        .await
        .map_err(|_: PollError| invalid("The vote does not open with this secret."))?;
    answer(chosen.iter().map(|x| encoded(x)).collect::<Vec<_>>())
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct EncryptedVote {
    voter_jid: String,
    #[serde(deserialize_with = "bytes")]
    payload: Vec<u8>,
    #[serde(deserialize_with = "bytes")]
    iv: Vec<u8>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct AggregateVotes {
    poll_id: String,
    creator_jid: Option<String>,
    #[serde(deserialize_with = "bytes")]
    secret: Vec<u8>,
    options: Vec<String>,
    votes: Vec<EncryptedVote>,
}

/// Opens and groups every vote of a poll by option, keeping the latest vote per person. Needs no connection.
async fn aggregate_votes(State(session): Shared, Json(asked): Json<AggregateVotes>) -> Answer {
    let creator = asked.creator_jid.as_deref().map(jid).transpose()?;
    let creator = creator_or_self(&session, creator)?;
    if asked.poll_id.is_empty() || asked.options.is_empty() {
        return Err(invalid("Provide the poll and its options."));
    }
    let secret = MessageSecret::try_from(asked.secret.as_slice())
        .map_err(|_| invalid("Provide the 32 bytes of the poll secret."))?;
    let voters: Vec<whatsapp_rust::Jid> = asked.votes.iter().map(|x| jid(&x.voter_jid)).collect::<Result<_, _>>()?;
    let votes: Vec<_> = voters
        .iter()
        .zip(&asked.votes)
        .map(|(voter, vote)| (voter, PollVoteCiphertext { enc_payload: &vote.payload, enc_iv: &vote.iv }))
        .collect();
    let results = session
        .client
        .polls()
        .aggregate_votes(&asked.options, &votes, &secret, &asked.poll_id, &creator)
        .await
        .map_err(|_: PollError| invalid("The votes do not open with this secret."))?;
    answer(results.into_iter().map(|x| json!({ "name": x.name, "voters": x.voters })).collect::<Vec<_>>())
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

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct TextStatus {
    text: Option<String>,
    emoji: Option<String>,
    expires_in_seconds: Option<u64>,
}

async fn set_text_status(State(session): Shared, Json(asked): Json<TextStatus>) -> Answer {
    let text = asked.text.as_deref().map(str::trim).unwrap_or("");
    let emoji = asked.emoji.as_deref().map(str::trim).filter(|x| !x.is_empty());
    if text.is_empty() && emoji.is_none() {
        return Err(invalid("Provide text or an emoji."));
    }
    let expiry = match asked.expires_in_seconds {
        None => TextStatusExpiry::Never,
        Some(0) => return Err(invalid("Expiry must be at least one second.")),
        Some(seconds) => TextStatusExpiry::After(Duration::from_secs(seconds)),
    };
    connected(&session)?;
    session.client.profile().set_text_status(text, emoji, expiry).await.map_err(failed)?;
    done()
}

async fn clear_text_status(State(session): Shared) -> Answer {
    connected(&session)?;
    session.client.profile().clear_text_status().await.map_err(failed)?;
    done()
}

async fn link_previews(State(session): Shared) -> Answer {
    answer(json!({ "disabled": session.client.app_state_settings().link_previews_disabled() }))
}

#[derive(Deserialize)]
struct LinkPreviews {
    disabled: bool,
}

async fn set_link_previews(State(session): Shared, Json(asked): Json<LinkPreviews>) -> Answer {
    connected(&session)?;
    session.client.app_state_settings().set_link_previews_disabled(asked.disabled).await.map_err(failed)?;
    done()
}

#[derive(Deserialize)]
struct KeepArchived {
    keep: bool,
}

async fn set_keep_archived(State(session): Shared, Json(asked): Json<KeepArchived>) -> Answer {
    connected(&session)?;
    session.client.app_state_settings().set_keep_chats_archived(asked.keep).await.map_err(failed)?;
    done()
}

#[derive(Deserialize)]
struct Favorites {
    chats: Vec<String>,
}

async fn set_favorites(State(session): Shared, Json(asked): Json<Favorites>) -> Answer {
    let chats = jids(&asked.chats)?;
    if chats.iter().any(|x| x.device != 0 || x.agent != 0 || !(x.is_pn() || x.is_lid() || x.is_group())) {
        return Err(invalid("Favorites require bare user or group JIDs."));
    }
    connected(&session)?;
    session.client.chat_actions().set_favorites(&chats).await.map_err(failed)?;
    done()
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ClearChat {
    jid: String,
    #[serde(default)]
    delete_starred: bool,
    #[serde(default)]
    delete_media: bool,
}

async fn clear_chat(State(session): Shared, Json(asked): Json<ClearChat>) -> Answer {
    let chat = jid(&asked.jid)?;
    let options = ClearChatOptions::default()
        .with_starred_messages(if asked.delete_starred { StarredMessages::Delete } else { StarredMessages::Keep })
        .with_media(if asked.delete_media { MediaDeletion::Delete } else { MediaDeletion::Keep });
    connected(&session)?;
    session.client.chat_actions().clear_chat_with_options(&chat, options, None).await.map_err(failed)?;
    done()
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct DeleteChat {
    jid: String,
    #[serde(default = "yes")]
    delete_media: bool,
}

fn yes() -> bool {
    true
}

async fn delete_chat(State(session): Shared, Json(asked): Json<DeleteChat>) -> Answer {
    let chat = jid(&asked.jid)?;
    connected(&session)?;
    session.client.chat_actions().delete_chat(&chat, asked.delete_media, None).await.map_err(failed)?;
    done()
}

#[derive(Deserialize)]
struct LockChat {
    jid: String,
    locked: bool,
}

async fn lock_chat(State(session): Shared, Json(asked): Json<LockChat>) -> Answer {
    let chat = jid(&asked.jid)?;
    connected(&session)?;
    let actions = session.client.chat_actions();
    if asked.locked { actions.lock_chat(&chat).await } else { actions.unlock_chat(&chat).await }.map_err(failed)?;
    done()
}

#[derive(Deserialize)]
struct MuteStatus {
    jid: String,
    muted: bool,
}

async fn mute_status(State(session): Shared, Json(asked): Json<MuteStatus>) -> Answer {
    let person = jid(&asked.jid)?;
    connected(&session)?;
    session.client.chat_actions().set_user_status_mute(&person, asked.muted).await.map_err(failed)?;
    done()
}

#[derive(Deserialize)]
struct UsernameQuery {
    username: String,
    key: Option<String>,
}

async fn find_by_username(State(session): Shared, Json(asked): Json<UsernameQuery>) -> Answer {
    let bare = asked.username.trim().trim_start_matches('@');
    if bare.is_empty() {
        return Err(invalid("Provide a username."));
    }
    connected(&session)?;
    let found = session.client.contacts().find_by_username(bare, asked.key.as_deref()).await.map_err(failed)?;
    match found {
        UsernameLookup::NotFound => answer(json!({ "status": "notFound" })),
        UsernameLookup::KeyRequired { username } => answer(json!({
            "status": "keyRequired",
            "username": username.as_deref(),
        })),
        UsernameLookup::Found(user) => answer(json!({
            "status": "found",
            "jid": user.jid.to_string(),
            "phoneNumber": user.pn_jid.as_ref().map(ToString::to_string),
            "username": user.username.as_deref(),
            "isBusiness": user.is_business,
            "businessName": user.verified_name.and_then(|x| x.name),
        })),
        _ => answer(json!({ "status": "notFound" })),
    }
}

async fn newsletter_capabilities(State(session): Shared, Query(asked): Query<One>) -> Answer {
    let newsletter = jid(&asked.jid)?;
    if !newsletter.is_newsletter() {
        return Err(invalid("Provide a newsletter."));
    }
    connected(&session)?;
    let mut caps: Vec<String> =
        session.client.newsletter().get_admin_capabilities(&newsletter).await.map_err(failed)?.into_iter().collect();
    caps.sort();
    answer(caps)
}

async fn all_newsletter_capabilities(State(session): Shared) -> Answer {
    connected(&session)?;
    let found = session.client.newsletter().list_admin_capabilities().await.map_err(failed)?;
    let mut entries = serde_json::Map::new();
    for (jid, caps) in found {
        let mut caps: Vec<String> = caps.into_iter().collect();
        caps.sort();
        entries.insert(jid.to_string(), json!(caps));
    }
    answer(entries)
}
