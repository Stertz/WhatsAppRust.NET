//! Comments, events, link previews, encrypted edits, keep-in-chat, batch media reupload, diagnostics, session control,
//! passkey pairing, spam reports, sticker packs and privacy disallowed lists.

use std::sync::Arc;
use std::time::Duration;

use axum::extract::{Query, State};
use axum::routing::{get, post, put};
use axum::{Json, Router};
use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use serde::Deserialize;
use serde_json::{Value, json};
use whatsapp_rust::features::{EventCreationParams, EventResponseType, MediaRetryResult, MediaReuploadRequest};
use whatsapp_rust::passkey::{Assertion, PasskeyAssertionJson};
use whatsapp_rust::wacore::iq::privacy::{
    DisallowedListAction, DisallowedListUpdate, DisallowedListUserEntry, PrivacyCategory,
};
use whatsapp_rust::wacore::iq::spam_report::SpamFlow;
use whatsapp_rust::wacore::types::byte_roles::CredentialId;
use whatsapp_rust::wacore::types::spam_report::SpamReportRequest;
use whatsapp_rust::waproto::protobuf::Message as _;
use whatsapp_rust::waproto::whatsapp as wa;
use whatsapp_rust::{
    LinkPreviewOptions, MediaKey, MemoryReport, MessageId, MessageRef, MessageSecret, Reachability, ResourceReport,
};

use crate::api::{
    Answer, Refusal, Settings, Shared, answer, bytes, change, connected, creator_or_self, done, failed, invalid, jid,
};
use crate::session::Session;

pub fn routes() -> Router<Arc<Session>> {
    Router::new()
        .route("/v1/comments/text", post(comment_text))
        .route("/v1/comments/raw", post(comment_raw))
        .route("/v1/events/create", post(create_event))
        .route("/v1/events/respond", post(respond_event))
        .route("/v1/receipts/media-retry/many", post(ask_media_many))
        .route("/v1/pair/cancel", post(cancel_pair_code))
        .route("/v1/pair/passkey/confirm", post(passkey_confirm))
        .route("/v1/pair/passkey/respond", post(passkey_respond))
        .route("/v1/messages/edit-encrypted", post(edit_encrypted))
        .route("/v1/messages/keep", post(keep_message))
        .route("/v1/messages/text-with-preview", post(send_text_with_preview))
        .route("/v1/link-preview/generate", post(generate_link_preview))
        .route("/v1/stickers/pack", get(sticker_pack))
        .route("/v1/history/full-sync", post(full_history_sync))
        .route("/v1/app-state/remove", post(remove_settings))
        .route("/v1/privacy/disallowed", put(set_privacy_disallowed))
        .route("/v1/reports/spam", post(spam_report))
        .route("/v1/diagnostics/memory", get(memory_report))
        .route("/v1/diagnostics/resources", get(resource_report))
        .route("/v1/diagnostics/health", get(health))
        .route("/v1/diagnostics/stats", get(stats))
        .route("/v1/session/reachability", get(reachability))
        .route("/v1/session/pause", post(pause))
        .route("/v1/session/resume", post(resume))
        .route("/v1/session/reconnect", post(reconnect))
        .route("/v1/session/options", put(set_options))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct MessageKeyInput {
    chat_jid: String,
    id: String,
    #[serde(default)]
    is_from_me: bool,
    participant_jid: Option<String>,
}

fn to_message_key(input: &MessageKeyInput) -> Result<(whatsapp_rust::Jid, wa::MessageKey), Refusal> {
    let chat = jid(&input.chat_jid)?;
    if input.id.is_empty() {
        return Err(invalid("Provide a message ID."));
    }
    let participant = input.participant_jid.as_deref().map(jid).transpose()?;
    let mut key = wa::MessageKey::default();
    key.remote_jid = Some(chat.to_string());
    key.id = Some(input.id.clone());
    key.from_me = Some(input.is_from_me);
    key.participant = participant.map(|x| x.to_string());
    Ok((chat, key))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct CommentText {
    #[serde(flatten)]
    parent: MessageKeyInput,
    text: String,
}

async fn comment_text(State(session): Shared, Json(asked): Json<CommentText>) -> Answer {
    let (chat, key) = to_message_key(&asked.parent)?;
    if asked.text.is_empty() {
        return Err(invalid("Provide comment text."));
    }
    connected(&session)?;
    let sent = session.client.comments().send_text_raw(chat, key, &asked.text).await.map_err(failed)?;
    answer(json!({ "id": sent.message_id.as_str() }))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct CommentRaw {
    #[serde(flatten)]
    parent: MessageKeyInput,
    #[serde(deserialize_with = "bytes")]
    message: Vec<u8>,
}

async fn comment_raw(State(session): Shared, Json(asked): Json<CommentRaw>) -> Answer {
    let (chat, key) = to_message_key(&asked.parent)?;
    if asked.message.is_empty() {
        return Err(invalid("Provide an encoded message."));
    }
    let body = wa::Message::decode_from_slice(&asked.message).map_err(|_| invalid("Provide an encoded message."))?;
    connected(&session)?;
    let sent = session.client.comments().send_message_raw(chat, key, body).await.map_err(failed)?;
    answer(json!({ "id": sent.message_id.as_str() }))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct CreateEvent {
    chat_jid: String,
    name: String,
    description: Option<String>,
    start_time: Option<i64>,
    end_time: Option<i64>,
    join_link: Option<String>,
    is_scheduled_call: Option<bool>,
    extra_guests_allowed: Option<bool>,
}

async fn create_event(State(session): Shared, Json(asked): Json<CreateEvent>) -> Answer {
    let chat = jid(&asked.chat_jid)?;
    if asked.name.trim().is_empty() {
        return Err(invalid("Provide an event name."));
    }
    let params = EventCreationParams::builder()
        .name(asked.name)
        .maybe_description(asked.description)
        .maybe_start_time(asked.start_time)
        .maybe_end_time(asked.end_time)
        .maybe_join_link(asked.join_link)
        .maybe_is_scheduled_call(asked.is_scheduled_call)
        .maybe_extra_guests_allowed(asked.extra_guests_allowed)
        .build();
    connected(&session)?;
    let created = session.client.events().create(chat, params).await.map_err(failed)?;
    answer(json!({
        "id": created.send_result().message_id.as_str(),
        "creator": created.creator().to_string(),
        "secret": STANDARD.encode(created.secret().as_bytes()),
    }))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RespondEvent {
    chat_jid: String,
    event_id: String,
    creator_jid: Option<String>,
    #[serde(deserialize_with = "bytes")]
    secret: Vec<u8>,
    response: String,
    extra_guest_count: Option<i32>,
}

async fn respond_event(State(session): Shared, Json(asked): Json<RespondEvent>) -> Answer {
    let chat = jid(&asked.chat_jid)?;
    if asked.event_id.is_empty() {
        return Err(invalid("Provide the event message ID."));
    }
    let creator = asked.creator_jid.as_deref().map(jid).transpose()?;
    let secret = MessageSecret::try_from(asked.secret.as_slice())
        .map_err(|_| invalid("Provide the 32 bytes of the event secret."))?;
    let response = match asked.response.as_str() {
        "going" => EventResponseType::GOING,
        "notGoing" => EventResponseType::NOT_GOING,
        "maybe" => EventResponseType::MAYBE,
        _ => return Err(invalid("Provide response: going, notGoing, or maybe.")),
    };
    connected(&session)?;
    let creator = creator_or_self(&session, creator)?;
    let sent = session
        .client
        .events()
        .respond_raw(chat, &asked.event_id, &creator, &secret, response, asked.extra_guest_count)
        .await
        .map_err(failed)?;
    answer(json!({ "id": sent.message_id.as_str() }))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct MediaRetryItem {
    chat_jid: String,
    sender_jid: Option<String>,
    is_from_me: bool,
    id: String,
    #[serde(deserialize_with = "bytes")]
    media_key: Vec<u8>,
}

#[derive(Deserialize)]
struct MediaRetryMany {
    requests: Vec<MediaRetryItem>,
}

async fn ask_media_many(State(session): Shared, Json(asked): Json<MediaRetryMany>) -> Answer {
    if asked.requests.is_empty() {
        return Err(invalid("Provide at least one media retry request."));
    }
    let mut parsed = Vec::with_capacity(asked.requests.len());
    for item in &asked.requests {
        let chat = jid(&item.chat_jid)?;
        let sender = item.sender_jid.as_deref().map(jid).transpose()?;
        let id = MessageId::new(&item.id).map_err(|_| invalid("Provide a message ID."))?;
        let key = MediaKey::try_from(item.media_key.as_slice())
            .map_err(|_| invalid("Provide the 32 bytes of the media key."))?;
        MessageRef::new(&chat, id.clone(), sender.as_ref(), item.is_from_me).map_err(|e| invalid(&e.to_string()))?;
        parsed.push((chat, sender, item.is_from_me, id, key));
    }
    connected(&session)?;
    let mut refs = Vec::with_capacity(parsed.len());
    for (chat, sender, is_from_me, id, key) in &parsed {
        let target =
            MessageRef::new(chat, id.clone(), sender.as_ref(), *is_from_me).map_err(|e| invalid(&e.to_string()))?;
        refs.push(MediaReuploadRequest { target, media_key: key });
    }
    let results = session.client.media_reupload().request_many(&refs).await;
    answer(
        asked
            .requests
            .iter()
            .zip(results)
            .map(|(item, res)| match res {
                Ok(MediaRetryResult::Success { direct_path, .. }) => {
                    json!({ "chatJid": item.chat_jid, "id": item.id, "directPath": direct_path, "error": null })
                }
                Ok(other) => {
                    json!({ "chatJid": item.chat_jid, "id": item.id, "directPath": null, "error": format!("{other:?}") })
                }
                Err(error) => {
                    json!({ "chatJid": item.chat_jid, "id": item.id, "directPath": null, "error": error.to_string() })
                }
            })
            .collect::<Vec<_>>(),
    )
}

async fn cancel_pair_code(State(session): Shared) -> Answer {
    session.client.cancel_pair_code().await;
    done()
}

async fn passkey_confirm(State(session): Shared) -> Answer {
    connected(&session)?;
    session.client.send_passkey_confirmation().await.map_err(failed)?;
    done()
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct PasskeyResponse {
    assertion_json: String,
    #[serde(deserialize_with = "bytes")]
    credential_id: Vec<u8>,
}

async fn passkey_respond(State(session): Shared, Json(asked): Json<PasskeyResponse>) -> Answer {
    if asked.assertion_json.is_empty() || asked.credential_id.is_empty() {
        return Err(invalid("Provide assertionJson and credentialId."));
    }
    connected(&session)?;
    let assertion = Assertion::new(
        PasskeyAssertionJson::from_vec(asked.assertion_json.into_bytes()),
        CredentialId::from_vec(asked.credential_id),
    );
    session.client.send_passkey_response(assertion).await.map_err(failed)?;
    done()
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct EditEncrypted {
    recipient: String,
    original_id: String,
    #[serde(deserialize_with = "bytes")]
    secret: Vec<u8>,
    #[serde(deserialize_with = "bytes")]
    message: Vec<u8>,
}

async fn edit_encrypted(State(session): Shared, Json(asked): Json<EditEncrypted>) -> Answer {
    let to = jid(&asked.recipient)?;
    if asked.original_id.is_empty() || asked.message.is_empty() {
        return Err(invalid("Provide originalId and encoded message."));
    }
    let secret = MessageSecret::try_from(asked.secret.as_slice())
        .map_err(|_| invalid("Provide the 32 bytes of the message secret."))?;
    let content = wa::Message::decode_from_slice(&asked.message).map_err(|_| invalid("Provide an encoded message."))?;
    connected(&session)?;
    let sent =
        session.client.edit_message_encrypted_raw(to, asked.original_id, &secret, content).await.map_err(failed)?;
    answer(json!({ "id": sent.message_id.as_str() }))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct KeepMessage {
    #[serde(flatten)]
    target: MessageKeyInput,
    keep: bool,
}

async fn keep_message(State(session): Shared, Json(asked): Json<KeepMessage>) -> Answer {
    let (chat, key) = to_message_key(&asked.target)?;
    connected(&session)?;
    let sent = session.client.keep_message_raw(chat, key, asked.keep).await.map_err(failed)?;
    answer(json!({ "id": sent.message_id.as_str() }))
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "camelCase")]
struct PreviewOpts {
    timeout_seconds: Option<u64>,
    include_hq_thumbnail: Option<bool>,
    minimal_fallback: Option<bool>,
}

fn build_preview_options(opts: &PreviewOpts) -> LinkPreviewOptions {
    let mut out = LinkPreviewOptions::default();
    if let Some(secs) = opts.timeout_seconds {
        out.timeout = Some(Duration::from_secs(secs));
    }
    if let Some(hq) = opts.include_hq_thumbnail {
        out.include_hq_thumbnail = hq;
    }
    if let Some(fallback) = opts.minimal_fallback {
        out.minimal_fallback = fallback;
    }
    out
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct TextWithPreview {
    recipient: String,
    text: String,
    #[serde(flatten)]
    options: PreviewOpts,
}

async fn send_text_with_preview(State(session): Shared, Json(asked): Json<TextWithPreview>) -> Answer {
    let to = jid(&asked.recipient)?;
    if asked.text.is_empty() {
        return Err(invalid("Provide text to send."));
    }
    connected(&session)?;
    let sent = session
        .client
        .send_text_with_link_preview(to, asked.text, build_preview_options(&asked.options))
        .await
        .map_err(failed)?;
    answer(json!({ "id": sent.message_id.as_str() }))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct GeneratePreview {
    url: String,
    #[serde(flatten)]
    options: PreviewOpts,
}

async fn generate_link_preview(State(session): Shared, Json(asked): Json<GeneratePreview>) -> Answer {
    if asked.url.trim().is_empty() {
        return Err(invalid("Provide a URL."));
    }
    connected(&session)?;
    let preview = session
        .client
        .generate_link_preview(&asked.url, build_preview_options(&asked.options))
        .await
        .map_err(failed)?;
    answer(json!({
        "url": preview.url,
        "title": preview.title,
        "description": preview.description,
        "matchedText": preview.matched_text,
        "jpegThumbnail": preview.jpeg_thumbnail.as_ref().map(|x| STANDARD.encode(x.as_slice())),
        "hqThumbnail": preview.hq_thumbnail.as_ref().map(|hq| json!({
            "directPath": hq.direct_path,
            "mediaKey": hq.media_key.as_ref().map(|k| STANDARD.encode(k.as_bytes())),
            "fileSha256": hq.thumb_hash.as_ref().map(|h| STANDARD.encode(h.as_bytes())),
            "fileEncSha256": hq.enc_thumb_hash.as_ref().map(|h| STANDARD.encode(h.as_bytes())),
            "width": hq.width,
            "height": hq.height,
        })),
    }))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct StickerPackQuery {
    pack_id: String,
    #[serde(default = "default_locale")]
    locale: String,
}

fn default_locale() -> String {
    "en".to_owned()
}

async fn sticker_pack(State(session): Shared, Query(asked): Query<StickerPackQuery>) -> Answer {
    if asked.pack_id.trim().is_empty() {
        return Err(invalid("Provide a sticker pack ID."));
    }
    connected(&session)?;
    let pack = session.client.fetch_sticker_pack(&asked.pack_id, &asked.locale).await.map_err(failed)?;
    answer(json!({
        "id": pack.sticker_pack_id,
        "name": pack.name,
        "publisher": pack.publisher,
        "description": pack.description,
        "fileSize": pack.file_size,
        "imageDataHash": pack.image_data_hash,
        "animated": pack.animated != 0,
        "lottie": pack.lottie != 0,
        "trayImageId": pack.tray_image_id,
        "stickers": pack.stickers.iter().map(|s| json!({
            "directPath": s.direct_path,
            "url": s.url,
            "mediaKey": s.media_key.as_ref().map(|k| STANDARD.encode(k.as_bytes())),
            "fileSha256": s.file_hash.as_ref().map(|h| STANDARD.encode(h.as_bytes())),
            "fileEncSha256": s.enc_file_hash.as_ref().map(|h| STANDARD.encode(h.as_bytes())),
            "fileSize": s.file_size,
            "mimetype": s.mimetype,
            "width": s.width,
            "height": s.height,
            "emojis": s.emojis,
            "accessibilityText": s.accessibility_text,
        })).collect::<Vec<_>>(),
    }))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct FullHistorySync {
    from_timestamp: Option<u64>,
    duration_days: Option<u32>,
    request_id: Option<String>,
}

async fn full_history_sync(State(session): Shared, Json(asked): Json<FullHistorySync>) -> Answer {
    let request_id =
        asked.request_id.map(MessageId::new).transpose().map_err(|_| invalid("Provide a valid request ID."))?;
    connected(&session)?;
    let id = match request_id {
        Some(id) => {
            session
                .client
                .request_full_history_sync_with_id(asked.from_timestamp, asked.duration_days, &id)
                .await
                .map_err(failed)?;
            id.to_string()
        }
        None => session
            .client
            .request_full_history_sync(asked.from_timestamp, asked.duration_days)
            .await
            .map_err(failed)?
            .to_string(),
    };
    answer(json!({ "requestId": id }))
}

async fn remove_settings(State(session): Shared, Json(request): Json<Settings>) -> Answer {
    let changes: Option<Vec<_>> = request.mutations.iter().map(|x| change(&request.r#type, x)).collect();
    let changes = changes.filter(|x| !x.is_empty()).ok_or_else(|| invalid("Provide settings WhatsApp knows."))?;
    connected(&session)?;
    for (mutation, (schema, value)) in request.mutations.iter().zip(&changes) {
        let index: Vec<&str> = mutation.index[1..].iter().map(String::as_str).collect();
        session.client.remove_app_state_action(schema, &index, value).await.map_err(failed)?;
    }
    done()
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct DisallowedEntry {
    jid: String,
    phone_number: Option<String>,
    action: String,
}

#[derive(Deserialize)]
struct DisallowedList {
    category: String,
    dhash: String,
    users: Vec<DisallowedEntry>,
}

async fn set_privacy_disallowed(State(session): Shared, Json(asked): Json<DisallowedList>) -> Answer {
    let category = PrivacyCategory::from(asked.category.as_str());
    if matches!(category, PrivacyCategory::Other(_)) || !category.supports_disallowed_list() {
        return Err(invalid("Provide a privacy category that supports disallowed lists."));
    }
    let mut users = Vec::with_capacity(asked.users.len());
    for entry in &asked.users {
        let user = jid(&entry.jid)?;
        let pn_jid = entry.phone_number.as_deref().map(jid).transpose()?;
        let action = match entry.action.as_str() {
            "add" => DisallowedListAction::Add,
            "remove" => DisallowedListAction::Remove,
            _ => return Err(invalid("Provide action: add or remove.")),
        };
        users.push(DisallowedListUserEntry { action, jid: user, pn_jid });
    }
    connected(&session)?;
    let update = DisallowedListUpdate { dhash: asked.dhash, users };
    let res = session.client.set_privacy_disallowed_list(category, update).await.map_err(failed)?;
    answer(json!({ "dhash": res.dhash }))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SpamReport {
    message_id: String,
    message_timestamp: u64,
    from_jid: Option<String>,
    participant_jid: Option<String>,
    group_jid: Option<String>,
    group_subject: Option<String>,
    #[serde(default)]
    spam_flow: String,
    raw_message: Option<String>,
    media_type: Option<String>,
    local_message_type: Option<String>,
}

async fn spam_report(State(session): Shared, Json(asked): Json<SpamReport>) -> Answer {
    if asked.message_id.is_empty() {
        return Err(invalid("Provide a message ID."));
    }
    let from_jid = asked.from_jid.as_deref().map(jid).transpose()?;
    let participant_jid = asked.participant_jid.as_deref().map(jid).transpose()?;
    let group_jid = asked.group_jid.as_deref().map(jid).transpose()?;
    let spam_flow = match asked.spam_flow.as_str() {
        "" | "MessageMenu" => SpamFlow::MessageMenu,
        "GroupSpamBannerReport" => SpamFlow::GroupSpamBannerReport,
        "GroupInfoReport" => SpamFlow::GroupInfoReport,
        "ContactInfo" => SpamFlow::ContactInfo,
        "StatusReport" => SpamFlow::StatusReport,
        _ => return Err(invalid("Provide a valid spamFlow.")),
    };
    let raw_message = asked
        .raw_message
        .as_deref()
        .map(|s| STANDARD.decode(s).map_err(|_| invalid("Provide base64 rawMessage.")))
        .transpose()?;
    connected(&session)?;
    let req = SpamReportRequest {
        message_id: asked.message_id,
        message_timestamp: asked.message_timestamp,
        from_jid,
        participant_jid,
        group_jid,
        group_subject: asked.group_subject,
        spam_flow,
        raw_message,
        media_type: asked.media_type,
        local_message_type: asked.local_message_type,
    };
    let res = session.client.send_spam_report(req).await.map_err(failed)?;
    answer(json!({ "reportId": res.report_id }))
}

fn build_memory_report(report: &MemoryReport) -> Value {
    let count = |v: usize| u64::try_from(v).unwrap_or(u64::MAX);
    let unbounded: serde_json::Map<String, Value> =
        report.unbounded_counts().into_iter().map(|(k, v)| (k.to_owned(), json!(v))).collect();
    let entry = |entries: u64, bytes: u64| json!({ "entries": entries, "bytes": bytes });
    let mut collections = serde_json::Map::new();
    for (name, stats) in [
        ("group_cache", report.group_cache),
        ("device_registry_cache", report.device_registry_cache),
        ("recent_messages", report.recent_messages),
        ("sender_key_device_cache", report.sender_key_device_cache),
        ("group_devices_memo", report.group_devices_memo),
        ("dm_devices_memo", report.dm_devices_memo),
        ("lid_pn_lid_entries", report.lid_pn_lid_entries),
        ("lid_pn_pn_entries", report.lid_pn_pn_entries),
        ("lid_pn_contact_hash_entries", report.lid_pn_contact_hash_entries),
        ("lid_pn_persisted_entries", report.lid_pn_persisted_entries),
        ("signal_sessions", report.signal_sessions),
        ("signal_identities", report.signal_identities),
        ("signal_sender_keys", report.signal_sender_keys),
        ("history_sync_tasks", report.history_sync_tasks),
        ("dispatched_message_contents", report.dispatched_message_contents),
        ("inbound_commit_batch", report.inbound_commit_batch),
        ("offline_receipt_buffer", report.offline_receipt_buffer),
        ("core_event_handlers", report.core_event_handlers),
        ("status_privacy", report.status_privacy),
        ("inbound_chat_budgets", report.inbound_chat_budgets),
        ("mobile_session", report.mobile_session),
        ("mobile_session_binding", report.mobile_session_binding),
        ("blocklist_cache", report.blocklist_cache),
        ("link_preview_cache", report.link_preview_cache),
    ] {
        collections.insert(name.to_owned(), entry(stats.entries, stats.bytes));
    }
    for (name, entries, bytes) in [
        ("presence_subscriptions", count(report.presence_subscriptions), report.presence_subscription_bytes),
        (
            "app_state_unrequested_recoveries",
            count(report.app_state_unrequested_recoveries_queued),
            report.app_state_unrequested_recoveries_queued_bytes,
        ),
    ] {
        collections.insert(name.to_owned(), entry(entries, bytes));
    }
    let subsystems: Vec<Value> = report
        .subsystems
        .iter()
        .map(|s| {
            json!({
                "subsystem": s.subsystem,
                "collection": s.collection,
                "entries": s.stats.entries,
                "bytes": s.stats.bytes,
            })
        })
        .collect();
    let byte_counters = json!({
        "inbound_chat_charged_bytes": report.inbound_chat_charged_bytes,
        "inbound_ack_charged_bytes": report.inbound_ack_charged_bytes,
        "history_sync_payload_bytes_peak": report.history_sync_payload_bytes_peak,
    });
    let counts = json!({
        "message_retry_counts": report.message_retry_counts,
        "undecryptable_dispatched": report.undecryptable_dispatched,
        "dispatched_messages": report.dispatched_messages,
        "pdo_pending_requests": report.pdo_pending_requests,
        "pdo_requested": report.pdo_requested,
        "pdo_on_demand_history_pending": count(report.pdo_on_demand_history_pending),
        "link_preview_pending": count(report.link_preview_pending),
        "history_sync_tasks_peak": report.history_sync_tasks_peak,
        "session_locks": report.session_locks,
        "chat_lanes": report.chat_lanes,
        "pending_call_offers": report.pending_call_offers,
        "chat_lane_backlog": report.chat_lane_backlog,
        "group_distribution_locks": report.group_distribution_locks,
        "group_distribution_lock_evictions": report.group_distribution_lock_evictions,
        "group_distribution_lock_eviction_blocks": report.group_distribution_lock_eviction_blocks,
        "resend_rate_limiter_chats": report.resend_rate_limiter_chats,
        "session_recreate_history": report.session_recreate_history,
        "skdm_warm_memo": report.skdm_warm_memo,
        "scheduled_cancel_records": count(report.scheduled_cancel_records),
        "transport_ack_queue": count(report.transport_ack_queue),
        "history_payload_ids": report.history_payload_ids,
    });
    json!({
        "totalEstimatedBytes": report.total_estimated_bytes(),
        "unboundedCounts": unbounded,
        "collections": collections,
        "subsystems": subsystems,
        "byteCounters": byte_counters,
        "counts": counts,
        "summary": report.to_string(),
    })
}

fn build_resource_report(report: &ResourceReport) -> Value {
    let storage = json!({
        "memoryBytes": report.storage.memory_bytes,
        "totalBytes": report.storage.total_bytes(),
        "pages": report.storage.pages,
        "freePages": report.storage.free_pages,
        "walBytes": report.storage.wal_bytes,
        "ioReadBytes": report.storage.io_read_bytes,
        "ioWriteBytes": report.storage.io_write_bytes,
    });
    let transport = report.transport.map(|t| {
        json!({
            "readBufferBytes": t.read_buffer_bytes,
            "writeBufferBytes": t.write_buffer_bytes,
            "tlsStateBytes": t.tls_state_bytes,
            "totalBytes": t.total_bytes(),
        })
    });
    let http = report.http.map(|h| {
        json!({
            "poolConnections": h.pool_connections,
            "poolBufferBytes": h.pool_buffer_bytes,
            "inflightBytes": h.inflight_bytes,
            "totalBytes": h.total_bytes(),
        })
    });
    json!({
        "totalEstimatedBytes": report.total_estimated_bytes(),
        "client": build_memory_report(&report.client),
        "storage": storage,
        "transport": transport,
        "http": http,
        "summary": report.to_string(),
    })
}

fn reachability_name(state: Reachability) -> &'static str {
    match state {
        Reachability::Reachable => "reachable",
        Reachability::Reconnecting => "reconnecting",
        Reachability::Paused => "paused",
        Reachability::Unsupervised => "unsupervised",
        Reachability::Finished => "finished",
        _ => "unknown",
    }
}

fn build_stats(session: &Session) -> Value {
    let s = session.client.stats();
    json!({
        "bytesSent": s.bytes_sent,
        "bytesReceived": s.bytes_received,
        "framesSent": s.frames_sent,
        "framesReceived": s.frames_received,
        "messagesSent": s.messages_sent,
        "messagesReceived": s.messages_received,
        "eventsDropped": s.events_dropped,
        "devicesUnkeyedTotal": s.devices_unkeyed_total(),
        "reconnects": s.reconnects,
        "reconnectErrors": s.reconnect_errors,
        "resendsThrottled": s.resends_throttled,
        "messagesSuppressedDuplicate": s.messages_suppressed_duplicate,
        "lastDataReceivedMs": s.last_data_received_ms,
    })
}

fn build_health(session: &Session, resources: &ResourceReport) -> Value {
    json!({
        "isPaired": session.is_linked(),
        "isConnected": session.client.is_socket_connected(),
        "isLoggedIn": session.client.is_logged_in(),
        "isReady": session.client.is_session_ready(),
        "reachability": reachability_name(session.client.reachability()),
        "stats": build_stats(session),
        "resources": build_resource_report(resources),
    })
}

async fn memory_report(State(session): Shared) -> Answer {
    let report = session.client.memory_report().await;
    answer(build_memory_report(&report))
}

async fn resource_report(State(session): Shared) -> Answer {
    let report = session.client.resource_report().await;
    answer(build_resource_report(&report))
}

async fn health(State(session): Shared) -> Answer {
    let resources = session.client.resource_report().await;
    answer(build_health(&session, &resources))
}

async fn stats(State(session): Shared) -> Answer {
    answer(build_stats(&session))
}

async fn reachability(State(session): Shared) -> Answer {
    answer(json!({ "state": reachability_name(session.client.reachability()) }))
}

async fn pause(State(session): Shared) -> Answer {
    session.client.pause().await;
    done()
}

async fn resume(State(session): Shared) -> Answer {
    session.client.resume();
    done()
}

#[derive(Deserialize, Default)]
struct Reconnect {
    #[serde(default)]
    immediately: bool,
}

async fn reconnect(State(session): Shared, Json(asked): Json<Reconnect>) -> Answer {
    connected(&session)?;
    if asked.immediately {
        session.client.reconnect_immediately().await;
    } else {
        session.client.reconnect().await;
    }
    done()
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SessionOptions {
    force_active_delivery_receipts: Option<bool>,
    skip_history_sync: Option<bool>,
}

async fn set_options(State(session): Shared, Json(asked): Json<SessionOptions>) -> Answer {
    if let Some(active) = asked.force_active_delivery_receipts {
        session.client.set_force_active_delivery_receipts(active);
    }
    if let Some(skip) = asked.skip_history_sync {
        session.client.set_skip_history_sync(skip);
    }
    done()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn diagnostics_reports_expose_structured_memory_resources_and_health() {
        let dir = std::env::temp_dir().join(format!("whatsapp-bridge-messaging-test-{}", std::process::id()));
        let session = Session::open(&dir, "Tests").await.unwrap();

        let memory = build_memory_report(&session.client.memory_report().await);
        assert!(memory["totalEstimatedBytes"].is_u64());
        assert!(memory["unboundedCounts"].is_object());
        assert!(memory["collections"]["presence_subscriptions"]["bytes"].is_u64());
        assert!(memory["collections"]["signal_sessions"]["entries"].is_u64());
        assert!(memory["subsystems"].is_array());
        assert!(memory["byteCounters"]["inbound_chat_charged_bytes"].is_u64());
        assert!(memory["counts"]["session_locks"].is_u64());
        assert!(memory["summary"].as_str().is_some_and(|s| s.contains("=== Memory Report ===")));

        let resources = session.client.resource_report().await;
        let resource_json = build_resource_report(&resources);
        assert!(resource_json["totalEstimatedBytes"].is_u64());
        assert!(resource_json["storage"]["totalBytes"].is_u64());
        assert!(resource_json["client"]["collections"]["group_cache"]["bytes"].is_u64());
        assert!(resource_json["summary"].as_str().is_some_and(|s| s.contains("=== Resource Report ===")));

        let health_json = build_health(&session, &resources);
        assert_eq!(health_json["isPaired"].as_bool(), Some(false));
        assert_eq!(health_json["isConnected"].as_bool(), Some(false));
        assert_eq!(health_json["isLoggedIn"].as_bool(), Some(false));
        assert_eq!(health_json["isReady"].as_bool(), Some(false));
        assert!(health_json["reachability"].is_string());
        assert!(health_json["stats"]["bytesReceived"].is_u64());
        assert!(health_json["resources"]["totalEstimatedBytes"].is_u64());

        drop(session);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
