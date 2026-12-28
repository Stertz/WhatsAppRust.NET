//! WhatsApp Channels (Newsletters): discovery, metadata, messages, reactions, polls and admin controls.

use std::sync::Arc;

use axum::body::Bytes;
use axum::extract::{Query, State};
use axum::routing::{get, post, put};
use axum::{Json, Router};
use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use serde::Deserialize;
use serde_json::{Value, json};
use whatsapp_rust::Jid;
use whatsapp_rust::features::{
    NewsletterAdminProfile, NewsletterMessage, NewsletterMetadata, NewsletterRole, NewsletterState,
    NewsletterVerification,
};
use whatsapp_rust::wacore::poll;
use whatsapp_rust::wacore::types::byte_roles::PollOptionHash;
use whatsapp_rust::wacore_binary::JidExt as _;
use whatsapp_rust::waproto::protobuf::Message as _;
use whatsapp_rust::waproto::whatsapp as wa;

use crate::api::{Answer, One, Refusal, Shared, answer, bytes, connected, done, failed, invalid, jid};
use crate::events;
use crate::session::Session;

pub fn routes() -> Router<Arc<Session>> {
    Router::new()
        .route("/v1/newsletters", get(list).post(create).put(update).delete(remove))
        .route("/v1/newsletters/info", get(info))
        .route("/v1/newsletters/invite", get(by_invite))
        .route("/v1/newsletters/join", post(join))
        .route("/v1/newsletters/leave", post(leave))
        .route("/v1/newsletters/photo", put(set_photo).delete(remove_photo))
        .route("/v1/newsletters/messages", get(messages).put(edit_message).delete(revoke_message))
        .route("/v1/newsletters/followers", get(followers))
        .route("/v1/newsletters/admin", get(admin_info))
        .route("/v1/newsletters/addons", get(my_addons))
        .route("/v1/newsletters/capabilities", get(capabilities))
        .route("/v1/newsletters/capabilities/all", get(all_capabilities))
        .route("/v1/newsletters/owner", post(change_owner))
        .route("/v1/newsletters/demote", post(demote_admin))
        .route("/v1/newsletters/mute/admin", put(set_admin_mute))
        .route("/v1/newsletters/mute/follower", put(set_follower_mute))
        .route("/v1/newsletters/live", post(subscribe_live))
        .route("/v1/newsletters/polls", post(send_poll))
        .route("/v1/newsletters/polls/vote", post(vote_poll))
        .route("/v1/newsletters/reactions", post(send_reaction))
}

fn channel(text: &str) -> Result<Jid, Refusal> {
    let jid = jid(text)?;
    if jid.is_newsletter() { Ok(jid) } else { Err(invalid("Provide a newsletter.")) }
}

fn metadata_json(m: &NewsletterMetadata) -> Value {
    let verification = match &m.verification {
        NewsletterVerification::Verified => "verified".to_owned(),
        NewsletterVerification::Unverified => "unverified".to_owned(),
        NewsletterVerification::Other(s) => s.clone(),
        _ => "unknown".to_owned(),
    };
    let state = match &m.state {
        NewsletterState::Active => "active".to_owned(),
        NewsletterState::Suspended => "suspended".to_owned(),
        NewsletterState::Geosuspended => "geosuspended".to_owned(),
        NewsletterState::Other(s) => s.clone(),
        _ => "unknown".to_owned(),
    };
    let role = m.role.as_ref().map(|r| match r {
        NewsletterRole::Owner => "owner",
        NewsletterRole::Admin => "admin",
        NewsletterRole::Subscriber => "subscriber",
        NewsletterRole::Guest => "guest",
        _ => "unknown",
    });
    json!({
        "jid": m.jid.to_string(),
        "name": m.name,
        "description": m.description,
        "subscriberCount": m.subscriber_count,
        "verification": verification,
        "state": state,
        "pictureUrl": m.picture_url,
        "previewUrl": m.preview_url,
        "inviteCode": m.invite_code,
        "role": role,
        "creationTime": m.creation_time,
        "muted": m.muted,
        "followerActivityMuted": m.follower_activity_muted,
    })
}

fn admin_profile_json(p: &NewsletterAdminProfile) -> Value {
    json!({
        "id": p.id,
        "name": p.name,
        "pictureId": p.picture_id,
        "pictureDirectPath": p.picture_direct_path,
    })
}

fn message_json(m: &NewsletterMessage) -> Value {
    json!({
        "messageId": m.message_id.as_ref().map(ToString::to_string),
        "serverId": m.server_id,
        "timestamp": m.timestamp,
        "messageType": m.message_type_raw.as_deref().unwrap_or(m.message_type.as_str()),
        "isSender": m.is_sender,
        "message": m.message.as_ref().map(|x| events::protobuf("WAWebProtobufsE2E.Message", &x.encode_to_vec())),
        "reactions": m.reactions.iter().map(|r| json!({ "code": r.code, "count": r.count })).collect::<Vec<_>>(),
        "votes": m.votes.iter().map(|v| json!({
            "optionHash": STANDARD.encode(v.option_hash.as_bytes()),
            "count": v.count,
        })).collect::<Vec<_>>(),
        "forwardsCount": m.forwards_count,
        "viewsCount": m.views_count,
        "responsesCount": m.responses_count,
        "originalTimestamp": m.original_timestamp,
        "lastEditTimestampMs": m.last_edit_timestamp_ms,
        "adminProfile": m.admin_profile.as_ref().map(admin_profile_json),
    })
}

async fn list(State(session): Shared) -> Answer {
    connected(&session)?;
    let found = session.client.newsletter().list_subscribed().await.map_err(failed)?;
    answer(found.iter().map(metadata_json).collect::<Vec<_>>())
}

#[derive(Deserialize)]
struct Create {
    name: String,
    description: Option<String>,
}

async fn create(State(session): Shared, Json(asked): Json<Create>) -> Answer {
    let name = asked.name.trim();
    if name.is_empty() {
        return Err(invalid("Provide a newsletter name."));
    }
    connected(&session)?;
    let created = session.client.newsletter().create(name, asked.description.as_deref()).await.map_err(failed)?;
    answer(metadata_json(&created))
}

#[derive(Deserialize)]
struct Update {
    name: Option<String>,
    description: Option<String>,
}

async fn update(State(session): Shared, Query(target): Query<One>, Json(asked): Json<Update>) -> Answer {
    let jid = channel(&target.jid)?;
    if asked.name.is_none() && asked.description.is_none() {
        return Err(invalid("Provide a name or description to update."));
    }
    connected(&session)?;
    let updated = session
        .client
        .newsletter()
        .update(&jid, asked.name.as_deref(), asked.description.as_deref())
        .await
        .map_err(failed)?;
    answer(metadata_json(&updated))
}

async fn remove(State(session): Shared, Query(target): Query<One>) -> Answer {
    let jid = channel(&target.jid)?;
    connected(&session)?;
    session.client.newsletter().delete(&jid).await.map_err(failed)?;
    done()
}

async fn info(State(session): Shared, Query(target): Query<One>) -> Answer {
    let jid = channel(&target.jid)?;
    connected(&session)?;
    let found = session.client.newsletter().get_metadata(&jid).await.map_err(failed)?;
    answer(metadata_json(&found))
}

#[derive(Deserialize)]
struct Invite {
    code: String,
}

async fn by_invite(State(session): Shared, Query(asked): Query<Invite>) -> Answer {
    let code = asked.code.trim();
    if code.is_empty() {
        return Err(invalid("Provide an invite code."));
    }
    connected(&session)?;
    let found = session.client.newsletter().get_metadata_by_invite(code).await.map_err(failed)?;
    answer(metadata_json(&found))
}

async fn join(State(session): Shared, Json(asked): Json<One>) -> Answer {
    let jid = channel(&asked.jid)?;
    connected(&session)?;
    let joined = session.client.newsletter().join(&jid).await.map_err(failed)?;
    answer(metadata_json(&joined))
}

async fn leave(State(session): Shared, Json(asked): Json<One>) -> Answer {
    let jid = channel(&asked.jid)?;
    connected(&session)?;
    session.client.newsletter().leave(&jid).await.map_err(failed)?;
    done()
}

async fn set_photo(State(session): Shared, Query(target): Query<One>, body: Bytes) -> Answer {
    let jid = channel(&target.jid)?;
    if body.is_empty() {
        return Err(invalid("Provide a JPEG image."));
    }
    connected(&session)?;
    let updated = session.client.newsletter().set_picture(&jid, &body).await.map_err(failed)?;
    answer(metadata_json(&updated))
}

async fn remove_photo(State(session): Shared, Query(target): Query<One>) -> Answer {
    let jid = channel(&target.jid)?;
    connected(&session)?;
    let updated = session.client.newsletter().remove_picture(&jid).await.map_err(failed)?;
    answer(metadata_json(&updated))
}

#[derive(Deserialize)]
struct MessagesQuery {
    jid: String,
    #[serde(default = "default_count")]
    count: u32,
    before: Option<u64>,
}

fn default_count() -> u32 {
    20
}

async fn messages(State(session): Shared, Query(asked): Query<MessagesQuery>) -> Answer {
    let jid = channel(&asked.jid)?;
    if asked.count == 0 {
        return Err(invalid("Provide a positive count."));
    }
    connected(&session)?;
    let found = session.client.newsletter().get_messages(jid, asked.count, asked.before).await.map_err(failed)?;
    answer(found.iter().map(message_json).collect::<Vec<_>>())
}

#[derive(Deserialize)]
struct CountQuery {
    jid: String,
    #[serde(default = "default_count")]
    count: u32,
}

async fn followers(State(session): Shared, Query(asked): Query<CountQuery>) -> Answer {
    let jid = channel(&asked.jid)?;
    if asked.count == 0 {
        return Err(invalid("Provide a positive count."));
    }
    connected(&session)?;
    let found = session.client.newsletter().get_followers(&jid, asked.count).await.map_err(failed)?;
    answer(
        found
            .iter()
            .map(|f| {
                let role = f.role.as_ref().map(|r| match r {
                    NewsletterRole::Owner => "owner",
                    NewsletterRole::Admin => "admin",
                    NewsletterRole::Subscriber => "subscriber",
                    NewsletterRole::Guest => "guest",
                    _ => "unknown",
                });
                json!({
                    "jid": f.jid.to_string(),
                    "phoneNumber": f.phone_jid.as_ref().map(ToString::to_string),
                    "displayName": f.display_name,
                    "username": f.username,
                    "role": role,
                    "followTime": f.follow_time,
                    "adminProfile": f.admin_profile.as_ref().map(admin_profile_json),
                })
            })
            .collect::<Vec<_>>(),
    )
}

async fn admin_info(State(session): Shared, Query(target): Query<One>) -> Answer {
    let jid = channel(&target.jid)?;
    connected(&session)?;
    let found = session.client.newsletter().get_admin_info(&jid).await.map_err(failed)?;
    answer(json!({
        "adminCount": found.admin_count,
        "adminProfile": found.admin_profile.as_ref().map(admin_profile_json),
        "adminProfilesEnabled": found.admin_profiles_enabled,
    }))
}

#[derive(Deserialize)]
struct LimitQuery {
    jid: String,
    #[serde(default = "default_count")]
    limit: u32,
}

async fn my_addons(State(session): Shared, Query(asked): Query<LimitQuery>) -> Answer {
    let jid = channel(&asked.jid)?;
    if asked.limit == 0 {
        return Err(invalid("Provide a positive limit."));
    }
    connected(&session)?;
    let found = session.client.newsletter().get_my_addons(&jid, asked.limit).await.map_err(failed)?;
    answer(
        found
            .iter()
            .map(|a| {
                json!({
                    "serverId": a.server_id,
                    "reaction": a.reaction.as_ref().map(|r| json!({ "code": r.code, "timestamp": r.timestamp })),
                    "pollVote": a.poll_vote.as_ref().map(|v| json!({
                        "optionHashes": v.option_hashes.iter().map(|h| STANDARD.encode(h.as_bytes())).collect::<Vec<_>>(),
                        "timestamp": v.timestamp,
                    })),
                })
            })
            .collect::<Vec<_>>(),
    )
}

async fn capabilities(State(session): Shared, Query(asked): Query<One>) -> Answer {
    let newsletter = channel(&asked.jid)?;
    connected(&session)?;
    let mut caps: Vec<String> =
        session.client.newsletter().get_admin_capabilities(&newsletter).await.map_err(failed)?.into_iter().collect();
    caps.sort();
    answer(caps)
}

async fn all_capabilities(State(session): Shared) -> Answer {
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

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ChannelUser {
    newsletter_jid: String,
    user_jid: String,
}

async fn change_owner(State(session): Shared, Json(asked): Json<ChannelUser>) -> Answer {
    let newsletter = channel(&asked.newsletter_jid)?;
    let user = jid(&asked.user_jid)?;
    connected(&session)?;
    session.client.newsletter().change_owner(&newsletter, &user).await.map_err(failed)?;
    done()
}

async fn demote_admin(State(session): Shared, Json(asked): Json<ChannelUser>) -> Answer {
    let newsletter = channel(&asked.newsletter_jid)?;
    let user = jid(&asked.user_jid)?;
    connected(&session)?;
    session.client.newsletter().demote_admin(&newsletter, &user).await.map_err(failed)?;
    done()
}

#[derive(Deserialize)]
struct MuteChannel {
    jid: String,
    muted: bool,
}

async fn set_admin_mute(State(session): Shared, Json(asked): Json<MuteChannel>) -> Answer {
    let newsletter = channel(&asked.jid)?;
    connected(&session)?;
    session.client.newsletter().set_admin_mute(&newsletter, asked.muted).await.map_err(failed)?;
    done()
}

async fn set_follower_mute(State(session): Shared, Json(asked): Json<MuteChannel>) -> Answer {
    let newsletter = channel(&asked.jid)?;
    connected(&session)?;
    session.client.newsletter().set_follower_mute(&newsletter, asked.muted).await.map_err(failed)?;
    done()
}

async fn subscribe_live(State(session): Shared, Json(asked): Json<One>) -> Answer {
    let newsletter = channel(&asked.jid)?;
    connected(&session)?;
    let duration = session.client.newsletter().subscribe_live_updates(newsletter).await.map_err(failed)?;
    answer(json!({ "durationSeconds": duration }))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ChannelPoll {
    jid: String,
    question: String,
    options: Vec<String>,
    #[serde(default)]
    selectable_count: u32,
}

async fn send_poll(State(session): Shared, Json(asked): Json<ChannelPoll>) -> Answer {
    let newsletter = channel(&asked.jid)?;
    if asked.question.trim().is_empty() || asked.options.len() < 2 || asked.selectable_count > 1 {
        return Err(invalid("Provide a poll question, at least 2 options, and selectableCount 0 or 1."));
    }
    connected(&session)?;
    let sent = session
        .client
        .newsletter()
        .send_poll(&newsletter, &asked.question, &asked.options, asked.selectable_count)
        .await
        .map_err(failed)?;
    answer(json!({ "id": sent.message_id.as_str() }))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ChannelPollVote {
    jid: String,
    server_id: u64,
    options: Vec<String>,
}

async fn vote_poll(State(session): Shared, Json(asked): Json<ChannelPollVote>) -> Answer {
    let newsletter = channel(&asked.jid)?;
    if asked.server_id == 0 {
        return Err(invalid("Provide the message server ID."));
    }
    let hashes: Vec<PollOptionHash> = asked.options.iter().map(|name| poll::compute_option_hash(name)).collect();
    connected(&session)?;
    let stanza =
        session.client.newsletter().send_poll_vote_raw(&newsletter, asked.server_id, &hashes).await.map_err(failed)?;
    answer(stanza.to_string())
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ChannelReaction {
    jid: String,
    server_id: u64,
    reaction: String,
}

async fn send_reaction(State(session): Shared, Json(asked): Json<ChannelReaction>) -> Answer {
    let newsletter = channel(&asked.jid)?;
    if asked.server_id == 0 {
        return Err(invalid("Provide the message server ID."));
    }
    connected(&session)?;
    let stanza = session
        .client
        .newsletter()
        .send_reaction_raw(&newsletter, asked.server_id, &asked.reaction)
        .await
        .map_err(failed)?;
    answer(stanza.to_string())
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct EditChannelMessage {
    jid: String,
    message_id: String,
    #[serde(deserialize_with = "bytes")]
    message: Vec<u8>,
}

async fn edit_message(State(session): Shared, Json(asked): Json<EditChannelMessage>) -> Answer {
    let newsletter = channel(&asked.jid)?;
    if asked.message_id.is_empty() || asked.message.is_empty() {
        return Err(invalid("Provide the message ID and encoded message."));
    }
    let body = wa::Message::decode_from_slice(&asked.message).map_err(|_| invalid("Provide an encoded message."))?;
    connected(&session)?;
    session.client.newsletter().edit_message_raw(&newsletter, asked.message_id, body).await.map_err(failed)?;
    done()
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RevokeChannelMessage {
    jid: String,
    message_id: String,
}

async fn revoke_message(State(session): Shared, Query(asked): Query<RevokeChannelMessage>) -> Answer {
    let newsletter = channel(&asked.jid)?;
    if asked.message_id.is_empty() {
        return Err(invalid("Provide the message ID."));
    }
    connected(&session)?;
    session.client.newsletter().revoke_message_raw(&newsletter, asked.message_id).await.map_err(failed)?;
    done()
}
