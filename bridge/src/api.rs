//! The loopback HTTP interface the app uses.

use std::error::Error;
use std::sync::Arc;
use std::time::Duration;

use axum::body::{Body, Bytes};
use axum::extract::ws::WebSocketUpgrade;
use axum::extract::{DefaultBodyLimit, Query, Request, State};
use axum::http::{StatusCode, header};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post, put};
use axum::{Json, Router, middleware};
use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Deserializer};
use serde_json::{Value, json};
use tokio::sync::{broadcast, mpsc};
use tokio_stream::wrappers::ReceiverStream;
use whatsapp_rust::download::{DownloadPreparationError, Downloadable, MediaType};
use whatsapp_rust::features::{AppStateResyncMode, GroupMetadata, MediaRetryResult, ParticipantType};
use whatsapp_rust::features::{MediaReuploadRequest, ProfilePictureLookup};
use whatsapp_rust::pair_code::PairCodeOptions;
use whatsapp_rust::prelude::MessageExt as _;
use whatsapp_rust::types::presence::{ChatActivity, PresenceStatus};
use whatsapp_rust::wacore::iq::devices::RemoveCompanionDeviceSpec;
use whatsapp_rust::wacore::iq::groups::{GroupParticipatingIq, ParticipantChangeResponse};
use whatsapp_rust::wacore::iq::privacy::{PrivacyCategory, PrivacyValue};
use whatsapp_rust::wacore::types::byte_roles::ProfilePictureBytes;
use whatsapp_rust::wacore_binary::JidExt as _;
use whatsapp_rust::waproto::protobuf::Message as _;
use whatsapp_rust::waproto::whatsapp as wa;
use whatsapp_rust::{
    ClientError, ErrorChainExt, GroupCreateOptions, GroupParticipantOptions, IqError, Jid, MemberAddMode, MessageId,
    MessageRef, MessageSecret, ProfilePictureRequest, ProfilePictureTarget, ProfilePictureType, ReceiptVisibility,
    SendError, SendOptions, SendRequest, SendResult, StanzaId, StatusPrivacySetting, StatusSendOptions, UploadOptions,
    WAPatchName, schemas,
};

use crate::calls::{self, Plan};
use crate::directory::Names;
use crate::events;
use crate::session::{Pairing, Session};
use crate::stories;

pub(crate) type Shared = State<Arc<Session>>;
pub(crate) type Answer = Result<Response, Refusal>;

/// How long WhatsApp has to take a message. The app waits a little longer.
const CONFIRMED_WITHIN: Duration = Duration::from_secs(30);

/// How long the code to link a phone number is valid.
const TYPED_WITHIN: Duration = Duration::from_secs(180);

pub struct Refusal(pub(crate) StatusCode, pub(crate) String);

impl IntoResponse for Refusal {
    fn into_response(self) -> Response {
        (self.0, self.1).into_response()
    }
}

pub(crate) fn invalid(reason: &str) -> Refusal {
    Refusal(StatusCode::BAD_REQUEST, reason.to_owned())
}

/// 409 while there is no connection, so the app asks again later; 502 when WhatsApp refused or did not answer.
pub(crate) fn failed(error: impl Error + 'static) -> Refusal {
    let error: &(dyn Error + 'static) = &error;
    let mut offline = false;
    let mut cause = Some(error);
    while let Some(found) = cause {
        offline |= matches!(found.downcast_ref::<IqError>(), Some(IqError::NotConnected | IqError::Disconnected(_)))
            || matches!(
                found.downcast_ref::<ClientError>(),
                Some(ClientError::NotConnected | ClientError::NotLoggedIn)
            );
        cause = found.source();
    }
    log::warn!("An operation failed: {error}");
    Refusal(if offline { StatusCode::CONFLICT } else { StatusCode::BAD_GATEWAY }, error.to_string())
}

pub(crate) fn connected(session: &Session) -> Result<(), Refusal> {
    if session.is_linked() && session.client.is_socket_connected() && session.client.is_logged_in() {
        Ok(())
    } else {
        Err(Refusal(StatusCode::CONFLICT, "The session is not connected.".into()))
    }
}

pub(crate) fn done() -> Answer {
    Ok(StatusCode::NO_CONTENT.into_response())
}

pub(crate) fn answer(value: impl serde::Serialize) -> Answer {
    Ok(Json(value).into_response())
}

pub(crate) fn jid(text: &str) -> Result<Jid, Refusal> {
    text.parse::<Jid>()
        .ok()
        .filter(|x| !x.user.is_empty())
        .ok_or_else(|| invalid("Provide a JID with a user and server."))
}

pub(crate) fn jids(list: &[String]) -> Result<Vec<Jid>, Refusal> {
    list.iter().map(|x| jid(x)).collect()
}

pub(crate) fn bytes<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Vec<u8>, D::Error> {
    STANDARD.decode(String::deserialize(deserializer)?).map_err(serde::de::Error::custom)
}

pub fn routes(session: Arc<Session>, token: String) -> Router {
    let token: Arc<str> = format!("Bearer {token}").into();
    Router::new()
        .route("/v1/status", get(status))
        .route("/v1/pair", post(pair))
        .route("/v1/connect", post(connect))
        .route("/v1/session/logout", post(logout))
        .route("/v1/events/handlers", get(watch))
        .route("/v1/events/handlers/result", post(result))
        .route("/v1/messages/generate-id", post(generate_id))
        .route("/v1/messages/raw", post(send))
        .route("/v1/messages/read", post(read))
        .route("/v1/status-updates/audience", get(status_audience))
        .route("/v1/history/request", post(older))
        .route("/v1/media/upload", post(upload))
        .route("/v1/media/download-to-file", post(download))
        .route("/v1/receipts/media-retry", post(ask_media))
        .route("/v1/app-state/fetch", post(fetch_settings))
        .route("/v1/app-state/recover", post(recover_settings))
        .route("/v1/app-state/send", post(send_settings))
        .route("/v1/contacts", get(contacts))
        .route("/v1/account", get(account))
        .route("/v1/users/info", post(people))
        .route("/v1/users/profile-picture", post(picture))
        .route("/v1/users/on-whatsapp", post(on_whatsapp))
        .route("/v1/users/presence/subscribe", post(follow))
        .route("/v1/profile/photo", put(own_photo))
        .route("/v1/privacy", get(privacy).put(set_privacy))
        .route("/v1/blocked", get(blocked).put(set_blocked))
        .route("/v1/polls/vote", post(vote))
        .route("/v1/groups", get(groups).post(create_group))
        .route("/v1/groups/leave", post(leave_group))
        .route("/v1/groups/info", get(group))
        .route("/v1/groups/participants", post(change_participants))
        .route("/v1/groups/photo", put(group_photo))
        .route("/v1/presence", post(presence))
        .route("/v1/chats/presence", post(typing))
        .route("/v1/calls/reject", post(reject))
        .route("/v1/calls/place", get(place))
        .route("/v1/calls/answer", get(pick_up))
        .merge(crate::groups::routes())
        .merge(crate::account::routes())
        .merge(crate::scheduled::routes())
        .merge(crate::newsletter::routes())
        .merge(crate::community::routes())
        .merge(crate::business::routes())
        .merge(crate::messaging::routes())
        .merge(crate::voip_api::routes())
        .layer(DefaultBodyLimit::disable())
        .layer(middleware::from_fn(move |request: Request, next: Next| {
            let token = token.clone();
            async move {
                let given = request.headers().get(header::AUTHORIZATION).map_or(&[][..], |x| x.as_bytes());
                if same(given, token.as_bytes()) {
                    next.run(request).await
                } else {
                    StatusCode::UNAUTHORIZED.into_response()
                }
            }
        }))
        .with_state(session)
}

/// Compares without telling by the time it takes how much of the token was right.
fn same(given: &[u8], expected: &[u8]) -> bool {
    given.len() == expected.len() && given.iter().zip(expected).fold(0, |all, (a, b)| all | (a ^ b)) == 0
}

async fn status(State(session): Shared) -> Answer {
    answer(json!({
        "isPaired": session.is_linked(),
        "isConnected": session.client.is_socket_connected(),
        "isLoggedIn": session.client.is_logged_in(),
    }))
}

async fn connect(State(session): Shared) -> Answer {
    if !session.is_linked() {
        return Err(Refusal(StatusCode::CONFLICT, "Pair the device before connecting.".into()));
    }
    session.start();
    status(State(session)).await
}

/// A response of JSON lines, each one sent as it happens.
fn lines(receiver: mpsc::Receiver<Result<Bytes, std::convert::Infallible>>) -> Response {
    ([(header::CONTENT_TYPE, "application/x-ndjson")], Body::from_stream(ReceiverStream::new(receiver))).into_response()
}

fn line(value: &Value) -> Result<Bytes, std::convert::Infallible> {
    Ok(Bytes::from(format!("{value}\n")))
}

#[derive(Deserialize)]
struct PairWith {
    /// Links with a code to type in this phone, instead of a QR code.
    phone: Option<String>,
}

async fn pair(State(session): Shared, Query(asked): Query<PairWith>) -> Answer {
    let mut phone = asked.phone.map(|x| x.chars().filter(char::is_ascii_digit).collect::<String>());
    if phone.as_ref().is_some_and(|x| x.len() < 7 || x.starts_with('0')) {
        return Err(invalid("Provide the phone number with its country code."));
    }
    let typed = phone.is_some();
    let mut updates = session.pairing();
    if session.is_linked() || !session.start() {
        return Err(Refusal(StatusCode::CONFLICT, "Pairing requires a new session.".into()));
    }
    let (sender, receiver) = mpsc::channel(4);
    tokio::spawn(async move {
        let mut ends = None;
        loop {
            let update = match ends {
                Some(end) => tokio::time::timeout_at(end, updates.recv()).await.unwrap_or(Ok(Pairing::Expired)),
                None => updates.recv().await,
            };
            let (event, code, seconds) = match update {
                // The first QR code tells that WhatsApp is ready to link.
                Ok(Pairing::Code { .. }) if typed => {
                    let Some(phone_number) = phone.take() else { continue };
                    let options = PairCodeOptions { phone_number, ..Default::default() };
                    match session.client.pair_with_code(options).await {
                        Ok(code) => {
                            ends = Some(tokio::time::Instant::now() + TYPED_WITHIN);
                            ("code", Some(code), Some(TYPED_WITHIN.as_secs()))
                        }
                        Err(error) => {
                            log::warn!("WhatsApp gave no code to type: {error}");
                            ("error", None, None)
                        }
                    }
                }
                Ok(Pairing::Code { code, valid_for }) => ("code", Some(code), Some(valid_for.as_secs().clamp(1, 180))),
                Ok(Pairing::Linked) => ("success", None, None),
                Ok(Pairing::Expired) => ("timeout", None, None),
                Ok(Pairing::Failed) => ("error", None, None),
                Err(broadcast::error::RecvError::Lagged(_)) => continue,
                Err(broadcast::error::RecvError::Closed) => return,
            };
            let last = event != "code";
            let frame = json!({ "event": event, "code": code, "expiresInSeconds": seconds, "isTerminal": last });
            if sender.send(line(&frame)).await.is_err() || last {
                return;
            }
        }
    });
    Ok(lines(receiver))
}

async fn logout(State(session): Shared) -> Answer {
    connected(&session)?;
    let device = session.client.persistence_manager().get_device_snapshot().pn.clone();
    let device = device.ok_or_else(|| Refusal(StatusCode::CONFLICT, "The session has no account.".into()))?;
    session.client.execute(RemoveCompanionDeviceSpec::new(&device)).await.map_err(failed)?;
    session.forget();
    let client = session.client.clone();
    tokio::spawn(async move { client.shutdown().await });
    done()
}

async fn watch(State(session): Shared) -> Answer {
    let (sender, receiver) = mpsc::channel(1);
    let feed = session.feed.clone();
    let id = feed.subscribe();
    tokio::spawn(async move {
        if sender.send(line(&json!({ "handlerId": id }))).await.is_ok() {
            loop {
                let next = tokio::select! {
                    next = feed.next(id) => next,
                    () = sender.closed() => None,
                };
                let Some(mut offer) = next else { break };
                let frame =
                    json!({ "sequence": offer.sequence(), "type": offer.signal().kind, "data": offer.signal().data });
                let mut attempt = 0;
                let delivered = loop {
                    if sender.send(line(&frame)).await.is_err() {
                        break false;
                    }
                    let pause = tokio::select! {
                        pause = feed.settle(&mut offer, attempt) => pause,
                        () = sender.closed() => break false,
                    };
                    let Some(pause) = pause else { break true };
                    tokio::time::sleep(pause).await;
                    attempt += 1;
                };
                if !delivered {
                    feed.restore(offer);
                    break;
                }
            }
        }
        feed.unsubscribe(id);
    });
    Ok(lines(receiver))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Stored {
    handler_id: u32,
    sequence: u64,
    success: bool,
}

async fn result(State(session): Shared, Json(request): Json<Stored>) -> Answer {
    if session.feed.answer(request.handler_id, request.sequence, request.success) {
        done()
    } else {
        Err(Refusal(StatusCode::NOT_FOUND, "The event is not waiting for a result.".into()))
    }
}

async fn generate_id(State(session): Shared) -> Answer {
    answer(session.client.generate_message_id().to_string())
}

#[derive(Deserialize, Default)]
struct RawOptions {
    id: Option<String>,
    #[serde(default)]
    forward: bool,
}

#[derive(Deserialize)]
struct Raw {
    recipient: String,
    #[serde(deserialize_with = "bytes")]
    message: Vec<u8>,
    #[serde(default)]
    options: RawOptions,
}

async fn send(State(session): Shared, Json(request): Json<Raw>) -> Answer {
    let to = jid(&request.recipient)?;
    let message =
        wa::Message::decode_from_slice(&request.message).map_err(|_| invalid("Provide an encoded message."))?;
    if request.message.is_empty() {
        return Err(invalid("Provide an encoded message."));
    }
    let message = if request.options.forward { message.get_base_message().prepare_for_forward() } else { message };
    connected(&session)?;
    let id = match request.options.id {
        Some(id) => MessageId::new(id).map_err(|_| invalid("Provide a message ID."))?,
        None => session.client.generate_message_id(),
    };
    let mut confirmation = session.confirmation(id.as_str());
    let sent = if to.is_status_broadcast() {
        post_status(&session, message, id.clone()).await?
    } else {
        let options = SendOptions::default().with_message_id(id.clone());
        session.client.send(SendRequest::new(&to, message).with_options(options)).await
    };
    sent.map_err(|error| {
        // These fail before anything is sent, so the message can be sent again; the others may have left.
        let unsent = matches!(
            error,
            SendError::MessageRef(_)
                | SendError::NotLoggedIn
                | SendError::InvalidRequest(_)
                | SendError::NoRecipientDevice(_)
                | SendError::PrimaryDeviceRejected(_)
                | SendError::AudienceCapacity(_)
                | SendError::RequiredSenderKeyDistribution(_)
                | SendError::RecipientNoLid(_)
        );
        let refusal = failed(error);
        if unsent { Refusal(StatusCode::SERVICE_UNAVAILABLE, refusal.1) } else { refusal }
    })?;
    match confirmation.wait(CONFIRMED_WITHIN).await {
        Some(ack) if ack.error.is_none() => answer(json!({
            "id": id.as_str(),
            "timestamp": ack.timestamp.map_or_else(|| Utc::now().to_rfc3339(), events::moment),
        })),
        Some(ack) => {
            log::warn!("WhatsApp refused a message ({}).", ack.error.unwrap_or_default());
            Err(Refusal(StatusCode::SERVICE_UNAVAILABLE, "WhatsApp refused the message.".into()))
        }
        None => Err(Refusal(StatusCode::GATEWAY_TIMEOUT, "WhatsApp did not confirm the message.".into())),
    }
}

/// Posts a status update, or deletes one, for the people the phone allows.
async fn post_status(
    session: &Session,
    message: wa::Message,
    id: MessageId,
) -> Result<Result<SendResult, SendError>, Refusal> {
    let audience = stories::audience(session).await;
    if audience.people.is_empty() {
        return Err(Refusal(StatusCode::SERVICE_UNAVAILABLE, "Nobody can see the status.".into()));
    }
    let options = StatusSendOptions::default().with_privacy(audience.privacy);
    let status = session.client.status();
    let revoked = message
        .protocol_message
        .as_option()
        .filter(|x| x.r#type == Some(wa::message::protocol_message::Type::REVOKE))
        .and_then(|x| x.key.as_option()?.id.clone());
    Ok(match revoked {
        Some(target) => {
            let target = MessageId::new(target).map_err(|_| invalid("Provide the status to delete."))?;
            let own = StanzaId::new(id.into_string()).map_err(|_| invalid("Provide a message ID."))?;
            status.revoke(target, &audience.people, options.with_stanza_id(own)).await
        }
        None => status.send_raw(message, &audience.people, options.with_message_id(id)).await,
    })
}

/// How many people a status update would go to now.
async fn status_audience(State(session): Shared) -> Answer {
    connected(&session)?;
    let audience = stories::audience(&session).await;
    let who = match audience.privacy {
        StatusPrivacySetting::DenyList => "except",
        StatusPrivacySetting::AllowList => "only",
        _ => "contacts",
    };
    answer(json!({ "who": who, "people": audience.people.len(), "known": audience.known }))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Read {
    chat_jid: String,
    #[serde(default)]
    sender_jid: String,
    pub(crate) ids: Vec<String>,
    pub(crate) visibility: Option<String>,
}

pub(crate) fn parse_visibility(value: Option<&str>) -> Result<ReceiptVisibility, Refusal> {
    match value {
        None | Some("") | Some("account") => Ok(ReceiptVisibility::AccountPrivacy),
        Some("visible") => Ok(ReceiptVisibility::Visible),
        Some("selfOnly") => Ok(ReceiptVisibility::SelfOnly),
        Some(_) => Err(invalid("Provide visibility: account, visible, or selfOnly.")),
    }
}

impl Read {
    /// The chat and, only where several people write, who wrote.
    pub(crate) fn checked(&self) -> Result<(Jid, Option<Jid>), Refusal> {
        let chat = jid(&self.chat_jid)?;
        if self.ids.is_empty() {
            return Err(invalid("Provide message IDs."));
        }
        let sender = if chat.is_pn() || chat.is_lid() { None } else { Some(jid(&self.sender_jid)?) };
        Ok((chat, sender))
    }
}

async fn read(State(session): Shared, Json(request): Json<Read>) -> Answer {
    let (chat, sender) = request.checked()?;
    let visibility = parse_visibility(request.visibility.as_deref())?;
    connected(&session)?;
    let ids: Vec<&str> = request.ids.iter().map(String::as_str).collect();
    session.client.mark_as_read_with_visibility(&chat, sender.as_ref(), &ids, visibility).await.map_err(failed)?;
    done()
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Older {
    chat_jid: String,
    id: String,
    is_from_me: bool,
    timestamp: Option<DateTime<Utc>>,
    count: i32,
    request_id: Option<String>,
}

/// Where the request starts. The protocol calls this field `oldestMsgTimestampMS`, but the phone reads it in seconds.
fn starting_at(oldest: Option<DateTime<Utc>>) -> i64 {
    oldest.map_or(0, |x| x.timestamp())
}

async fn older(State(session): Shared, Json(request): Json<Older>) -> Answer {
    let chat = jid(&request.chat_jid)?;
    if request.id.is_empty() || request.count < 1 {
        return Err(invalid("Provide the oldest message and how many to ask."));
    }
    let request_id =
        request.request_id.map(MessageId::new).transpose().map_err(|_| invalid("Provide a valid request ID."))?;
    connected(&session)?;
    let ts = starting_at(request.timestamp);
    match request_id {
        Some(id) => {
            session
                .client
                .fetch_message_history_with_id(&chat, &request.id, request.is_from_me, ts, request.count, &id)
                .await
                .map_err(failed)?;
        }
        None => {
            let _ = session
                .client
                .fetch_message_history(&chat, &request.id, request.is_from_me, ts, request.count)
                .await
                .map_err(failed)?;
        }
    }
    done()
}

#[derive(Deserialize)]
struct Kind {
    r#type: String,
}

async fn upload(State(session): Shared, Query(kind): Query<Kind>, body: Bytes) -> Answer {
    let media = match kind.r#type.as_str() {
        "WhatsApp Image Keys" => MediaType::Image,
        "WhatsApp Video Keys" => MediaType::Video,
        "WhatsApp Audio Keys" => MediaType::Audio,
        "WhatsApp Document Keys" => MediaType::Document,
        "WhatsApp Chat Wallpaper Keys" => MediaType::ChatWallpaperImage,
        _ => return Err(invalid("Provide a WhatsApp media type.")),
    };
    connected(&session)?;
    let sent = session.client.upload(body.to_vec(), media, UploadOptions::new()).await.map_err(failed)?;
    answer(json!({
        "url": sent.url,
        "directPath": sent.direct_path,
        "mediaKey": STANDARD.encode(sent.media_key.as_bytes()),
        "fileEncSha256": STANDARD.encode(sent.file_enc_sha256.as_bytes()),
        "fileSha256": STANDARD.encode(sent.file_sha256.as_bytes()),
        "fileLength": sent.file_length,
    }))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Media {
    protobuf_type: String,
    #[serde(deserialize_with = "bytes")]
    protobuf: Vec<u8>,
}

/// A media part of a message. Some come from the history without the hash of the encrypted copy; the key and the hash
/// of the file itself still protect them.
struct Part(Box<dyn Downloadable>);

impl Downloadable for Part {
    fn direct_path(&self) -> Option<&str> {
        self.0.direct_path()
    }
    fn media_key(&self) -> Option<&[u8]> {
        self.0.media_key()
    }
    fn file_enc_sha256(&self) -> Option<&[u8]> {
        self.0.file_enc_sha256()
    }
    fn file_sha256(&self) -> Option<&[u8]> {
        self.0.file_sha256()
    }
    fn file_length(&self) -> Option<u64> {
        self.0.file_length()
    }
    fn app_info(&self) -> MediaType {
        self.0.app_info()
    }
    fn static_url(&self) -> Option<&str> {
        self.0.static_url()
    }
    fn requires_encrypted_hash(&self) -> bool {
        self.0.file_enc_sha256().is_some()
    }
}

fn part(kind: &str, bytes: &[u8]) -> Option<Part> {
    use wa::message::{AudioMessage, DocumentMessage, ImageMessage, StickerMessage, VideoMessage};
    Some(Part(match kind.rsplit('.').next()? {
        "ImageMessage" => Box::new(ImageMessage::decode_from_slice(bytes).ok()?),
        "VideoMessage" => Box::new(VideoMessage::decode_from_slice(bytes).ok()?),
        "AudioMessage" => Box::new(AudioMessage::decode_from_slice(bytes).ok()?),
        "DocumentMessage" => Box::new(DocumentMessage::decode_from_slice(bytes).ok()?),
        "StickerMessage" => Box::new(StickerMessage::decode_from_slice(bytes).ok()?),
        _ => return None,
    }))
}

async fn download(State(session): Shared, Json(request): Json<Media>) -> Answer {
    let part = part(&request.protobuf_type, &request.protobuf).ok_or_else(|| invalid("Provide a media message."))?;
    connected(&session)?;
    match session.client.download(&part, Default::default()).await {
        Ok(file) => Ok(([(header::CONTENT_TYPE, "application/octet-stream")], file).into_response()),
        Err(error) => {
            // The app reads these as "WhatsApp no longer has the file", and only then asks the phone for it.
            let gone = error.http_status().filter(|x| matches!(x, 403 | 404 | 410));
            let broken = error.sources().any(|x| x.is::<DownloadPreparationError>());
            let refusal = failed(error);
            Err(match gone.and_then(|x| StatusCode::from_u16(x).ok()) {
                Some(status) => Refusal(status, refusal.1),
                None if broken => Refusal(StatusCode::UNPROCESSABLE_ENTITY, refusal.1),
                None => refusal,
            })
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct AskMedia {
    chat_jid: String,
    sender_jid: Option<String>,
    is_from_me: bool,
    id: String,
    #[serde(deserialize_with = "bytes")]
    media_key: Vec<u8>,
}

/// Asks the phone for a file; the answer comes later as an event. No answer means the phone is off.
async fn ask_media(State(session): Shared, Json(request): Json<AskMedia>) -> Answer {
    let chat = jid(&request.chat_jid)?;
    let sender = request.sender_jid.as_deref().map(jid).transpose()?;
    let id = MessageId::new(&request.id).map_err(|_| invalid("Provide a message ID."))?;
    let key = whatsapp_rust::MediaKey::try_from(request.media_key.as_slice())
        .map_err(|_| invalid("Provide the 32 bytes of the media key."))?;
    MessageRef::new(&chat, id.clone(), sender.as_ref(), request.is_from_me).map_err(|x| invalid(&x.to_string()))?;
    connected(&session)?;
    tokio::spawn(async move {
        let Ok(target) = MessageRef::new(&chat, id, sender.as_ref(), request.is_from_me) else { return };
        let path =
            match session.client.media_reupload().request(&MediaReuploadRequest { target, media_key: &key }).await {
                Ok(MediaRetryResult::Success { direct_path, .. }) => Some(direct_path),
                Ok(_) => None,
                Err(error) => {
                    log::warn!("The phone did not answer for a file: {error}");
                    return;
                }
            };
        session.feed.push(events::media_retry(&request.chat_jid, &request.id, request.is_from_me, path.as_deref()));
    });
    done()
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Collection {
    name: String,
    #[serde(default)]
    full_sync: bool,
}

fn collection(name: &str) -> Result<WAPatchName, Refusal> {
    match name.parse::<WAPatchName>() {
        Ok(name) if name != WAPatchName::Unknown => Ok(name),
        _ => Err(invalid("Provide a settings collection.")),
    }
}

async fn fetch_settings(State(session): Shared, Json(request): Json<Collection>) -> Answer {
    let name = collection(&request.name)?;
    connected(&session)?;
    let mode = if request.full_sync { AppStateResyncMode::Snapshot } else { AppStateResyncMode::Incremental };
    let report = session.client.resync_app_state([name], mode).await.map_err(failed)?;
    if report.all_synced() {
        done()
    } else {
        Err(Refusal(StatusCode::BAD_GATEWAY, "The settings did not sync.".into()))
    }
}

async fn recover_settings(State(session): Shared, Json(request): Json<Collection>) -> Answer {
    collection(&request.name)?;
    connected(&session)?;
    session.client.request_syncd_snapshot_recovery(&request.name).await.map_err(failed)?;
    done()
}

#[derive(Deserialize)]
pub(crate) struct Mutation {
    pub(crate) index: Vec<String>,
    pub(crate) version: u32,
    #[serde(deserialize_with = "bytes")]
    pub(crate) value: Vec<u8>,
}

#[derive(Deserialize)]
pub(crate) struct Settings {
    pub(crate) r#type: String,
    pub(crate) mutations: Vec<Mutation>,
}

/// The setting a change is about. One that does not match what WhatsApp expects is refused here: a wrong one would
/// break the settings of the account on every device.
pub(crate) fn change(kind: &str, mutation: &Mutation) -> Option<(&'static schemas::Schema, wa::SyncActionValue)> {
    let action = mutation.index.first()?;
    let schema = schemas::ALL.iter().find(|x| x.name == action)?;
    let value = wa::SyncActionValue::decode_from_slice(&mutation.value).ok()?;
    let fits = schema.collection.as_str() == kind
        && schema.version == mutation.version
        && schema.index_parts.len() == mutation.index.len();
    fits.then_some((schema, value))
}

async fn send_settings(State(session): Shared, Json(request): Json<Settings>) -> Answer {
    let changes: Option<Vec<_>> = request.mutations.iter().map(|x| change(&request.r#type, x)).collect();
    let changes = changes.filter(|x| !x.is_empty()).ok_or_else(|| invalid("Provide settings WhatsApp knows."))?;
    connected(&session)?;
    for (mutation, (schema, value)) in request.mutations.iter().zip(&changes) {
        let index: Vec<&str> = mutation.index[1..].iter().map(String::as_str).collect();
        session.client.send_app_state_action(schema, &index, value).await.map_err(failed)?;
    }
    done()
}

async fn contacts(State(session): Shared) -> Answer {
    answer(session.names())
}

/// Whether the linked number uses WhatsApp Business; null when WhatsApp says nothing about it.
async fn account(State(session): Shared) -> Answer {
    connected(&session)?;
    let device = session.client.persistence_manager().get_device_snapshot();
    let own = device
        .pn
        .as_ref()
        .map(Jid::to_non_ad)
        .ok_or_else(|| Refusal(StatusCode::CONFLICT, "The number is not known.".into()))?;
    let found = session.client.contacts().get_user_info(&[own]).await.map_err(failed)?;
    answer(json!({ "business": found.into_values().next().map(|x| x.is_business) }))
}

#[derive(Deserialize)]
struct People {
    jids: Vec<String>,
}

async fn people(State(session): Shared, Json(request): Json<People>) -> Answer {
    let asked = jids(&request.jids)?;
    connected(&session)?;
    let found = session.client.contacts().get_user_info(&asked).await.map_err(failed)?;
    let mut entries = serde_json::Map::new();
    for jid in &asked {
        let info = found.get(jid).or_else(|| {
            found.values().find(|x| x.jid == *jid || x.pn_jid.as_ref() == Some(jid) || x.lid.as_ref() == Some(jid))
        });
        let Some(info) = info else { continue };
        let business = info.verified_name.as_ref().and_then(|x| x.name.clone()).filter(|x| !x.is_empty());
        if let Some(name) = &business {
            session.save_names(vec![Names { business_name: Some(name.clone()), ..Names::of(jid.to_string()) }]);
        }
        entries.insert(jid.to_string(), json!({ "status": info.status, "businessName": business }));
    }
    answer(entries)
}

#[derive(Deserialize)]
struct Picture {
    jid: String,
    #[serde(default)]
    preview: bool,
}

async fn picture(State(session): Shared, Json(request): Json<Picture>) -> Answer {
    let jid = jid(&request.jid)?;
    connected(&session)?;
    let target = if jid.is_group() { ProfilePictureTarget::Group(&jid) } else { ProfilePictureTarget::Contact(&jid) };
    let size = if request.preview { ProfilePictureType::Preview } else { ProfilePictureType::Full };
    match session.client.pictures().lookup(ProfilePictureRequest::new(target, size)).await.map_err(failed)? {
        ProfilePictureLookup::Found(found) => answer(json!({ "url": found.url, "id": found.id })),
        // No picture, or hidden from this account.
        _ => Err(Refusal(StatusCode::NOT_FOUND, "There is no picture to show.".into())),
    }
}

#[derive(Deserialize)]
struct Phones {
    phones: Vec<String>,
}

async fn on_whatsapp(State(session): Shared, Json(request): Json<Phones>) -> Answer {
    let numbers: Vec<Jid> = request.phones.iter().map(|x| Jid::pn(x.trim_start_matches('+'))).collect();
    if numbers.is_empty() || numbers.iter().any(|x| x.user.is_empty() || !x.user.bytes().all(|c| c.is_ascii_digit())) {
        return Err(invalid("Provide phone numbers."));
    }
    connected(&session)?;
    let found = session.client.contacts().is_on_whatsapp(&numbers).await.map_err(failed)?;
    answer(
        found
            .iter()
            .map(|x| {
                let phone = if x.jid.is_pn() { Some(&x.jid) } else { x.pn_jid.as_ref() };
                json!({
                    "jid": x.jid.to_string(),
                    "isIn": x.is_registered,
                    "phoneNumber": phone.map(ToString::to_string),
                })
            })
            .collect::<Vec<_>>(),
    )
}

#[derive(Deserialize)]
pub(crate) struct One {
    pub(crate) jid: String,
}

async fn follow(State(session): Shared, Json(request): Json<One>) -> Answer {
    let jid = jid(&request.jid)?;
    connected(&session)?;
    session.client.presence().subscribe(jid).await.map_err(failed)?;
    done()
}

async fn own_photo(State(session): Shared, body: Bytes) -> Answer {
    connected(&session)?;
    let saved = session
        .client
        .profile()
        .set_profile_picture(ProfilePictureBytes::from_vec(body.to_vec()))
        .await
        .map_err(failed)?;
    answer(saved.id)
}

pub(crate) fn describe(group: &GroupMetadata) -> Value {
    let participants: Vec<Value> = group
        .participants
        .iter()
        .map(|x| {
            json!({
                "jid": x.jid.to_string(),
                "phoneNumber": x.phone_number.as_ref().map(ToString::to_string),
                "isAdmin": x.participant_type != ParticipantType::Member,
                "isSuperAdmin": x.participant_type == ParticipantType::SuperAdmin,
            })
        })
        .collect();
    json!({
        "jid": group.id.to_string(),
        "name": group.subject,
        "topic": group.description,
        "participants": participants,
        "onlyAdminsSend": group.is_announcement,
        "onlyAdminsEdit": group.is_locked,
        // Null when WhatsApp does not say who adds people.
        "onlyAdminsAdd": group.member_add_mode.as_ref().map(|x| matches!(x, MemberAddMode::AdminAdd)),
        "adminsApprove": group.membership_approval,
        "disappearingSeconds": group.ephemeral.as_ref().and_then(|x| x.expiration).unwrap_or(0),
    })
}

/// The privacy of the account by category, in the words of WhatsApp.
async fn privacy(State(session): Shared) -> Answer {
    connected(&session)?;
    let found = session.client.fetch_privacy_settings().await.map_err(failed)?;
    let settings = found.settings.iter().map(|x| (x.category.as_str().to_owned(), json!(x.value.as_str())));
    answer(settings.collect::<serde_json::Map<_, _>>())
}

#[derive(Deserialize)]
struct Privacy {
    category: String,
    value: String,
}

/// A category and a value WhatsApp has for it. A list of exceptions is made on the phone, so it is not one of them.
fn known_privacy(request: &Privacy) -> Option<(PrivacyCategory, PrivacyValue)> {
    let (category, value) =
        (PrivacyCategory::from(request.category.as_str()), PrivacyValue::from(request.value.as_str()));
    let known = !matches!(category, PrivacyCategory::Other(_))
        && value != PrivacyValue::ContactBlacklist
        && category.is_valid_value(&value);
    known.then_some((category, value))
}

async fn set_privacy(State(session): Shared, Json(request): Json<Privacy>) -> Answer {
    let (category, value) = known_privacy(&request).ok_or_else(|| invalid("Provide a privacy setting."))?;
    connected(&session)?;
    session.client.set_privacy_setting(category, value).await.map_err(failed)?;
    done()
}

/// The blocked people, with the number of each one WhatsApp names by a private id.
async fn blocked(State(session): Shared) -> Answer {
    connected(&session)?;
    let mut people = vec![];
    for entry in session.client.blocking().get_blocklist().await.map_err(failed)? {
        let jid = entry.jid.to_non_ad();
        let known = if jid.is_lid() { session.client.get_lid_pn_entry(&jid).await.ok().flatten() } else { None };
        let phone = known.map(|x| Jid::pn(&*x.phone_number).to_string());
        people.push(json!({
            "jid": jid.to_string(),
            "phoneNumber": phone,
            "username": entry.username.as_deref(),
            "blockedAt": entry.timestamp.and_then(|x| events::seconds(x.try_into().ok()?)),
        }));
    }
    answer(people)
}

#[derive(Deserialize)]
struct Block {
    jid: String,
    blocked: bool,
}

async fn set_blocked(State(session): Shared, Json(request): Json<Block>) -> Answer {
    let person = jid(&request.jid)?;
    if !person.is_pn() && !person.is_lid() {
        return Err(invalid("Only a person can be blocked."));
    }
    connected(&session)?;
    let blocking = session.client.blocking();
    if request.blocked { blocking.block(&person).await } else { blocking.unblock(&person).await }.map_err(failed)?;
    done()
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Vote {
    chat_jid: String,
    id: String,
    creator_jid: Option<String>,
    #[serde(deserialize_with = "bytes")]
    secret: Vec<u8>,
    options: Vec<String>,
}

/// A poll of the account comes from the history without saying which of its ids made it.
pub(crate) fn creator_or_self(session: &Session, creator: Option<Jid>) -> Result<Jid, Refusal> {
    creator
        .or_else(|| session.client.lid())
        .or_else(|| session.client.pn())
        .map(|x| x.to_non_ad())
        .ok_or_else(|| Refusal(StatusCode::CONFLICT, "The session has no account.".into()))
}

/// Votes in a poll with the whole choice of the account; without options the vote is taken back.
async fn vote(State(session): Shared, Json(request): Json<Vote>) -> Answer {
    let chat = jid(&request.chat_jid)?;
    let creator = request.creator_jid.as_deref().map(jid).transpose()?;
    let secret = if request.id.is_empty() {
        return Err(invalid("Provide the poll and its secret."));
    } else {
        MessageSecret::try_from(request.secret.as_slice()).map_err(|_| invalid("Provide the poll and its secret."))?
    };
    connected(&session)?;
    let creator = creator_or_self(&session, creator)?;
    session.client.polls().vote_raw(chat, &request.id, &creator, &secret, &request.options).await.map_err(failed)?;
    done()
}

#[derive(Deserialize)]
struct NewGroup {
    name: String,
    participants: Vec<String>,
}

async fn create_group(State(session): Shared, Json(request): Json<NewGroup>) -> Answer {
    let people = jids(&request.participants)?;
    let name = request.name.trim();
    if name.is_empty() || name.chars().count() > 100 || people.is_empty() {
        return Err(invalid("Provide a name and the people of the group."));
    }
    connected(&session)?;
    let options =
        GroupCreateOptions::new(name).with_participants(people.into_iter().map(GroupParticipantOptions::new).collect());
    let created = session.client.groups().create_group(options).await.map_err(failed)?;
    answer(describe(&created.metadata))
}

async fn leave_group(State(session): Shared, Json(request): Json<One>) -> Answer {
    let group = jid(&request.jid)?;
    if !group.is_group() {
        return Err(invalid("Provide a group."));
    }
    connected(&session)?;
    session.client.groups().leave(group).await.map_err(failed)?;
    done()
}

async fn groups(State(session): Shared) -> Answer {
    connected(&session)?;
    let found = session.client.execute(GroupParticipatingIq::new()).await.map_err(failed)?;
    answer(found.groups.into_iter().map(|x| describe(&GroupMetadata::from(x))).collect::<Vec<_>>())
}

async fn group(State(session): Shared, Query(request): Query<One>) -> Answer {
    let jid = jid(&request.jid)?;
    connected(&session)?;
    let groups = session.client.groups();
    let mut found = groups.fetch_metadata(&jid).await.map_err(failed)?;
    groups.resolve_participant_addresses(&mut found).await;
    answer(describe(&found))
}

#[derive(Deserialize)]
struct Participants {
    participants: Vec<String>,
    action: String,
}

async fn change_participants(
    State(session): Shared,
    Query(target): Query<One>,
    Json(request): Json<Participants>,
) -> Answer {
    let group = jid(&target.jid)?;
    let people = jids(&request.participants)?;
    if people.is_empty() || !matches!(request.action.as_str(), "add" | "remove" | "promote" | "demote") {
        return Err(invalid("Provide the people and what to do with them."));
    }
    connected(&session)?;
    let groups = session.client.groups();
    let answers: Vec<ParticipantChangeResponse> = match request.action.as_str() {
        "add" => groups.add_participants(group, &people).await,
        "remove" => groups.remove_participants(group, &people).await,
        "promote" => groups.promote_participants(group, &people).await,
        _ => groups.demote_participants(group, &people).await,
    }
    .map_err(failed)?;
    answer(changes(&answers))
}

/// How a change went for each person.
pub(crate) fn changes(answers: &[ParticipantChangeResponse]) -> Vec<Value> {
    answers
        .iter()
        .map(|x| {
            let code = x.error.as_deref().or(x.status.as_deref()).and_then(|x| x.parse::<u16>().ok());
            json!({
                "jid": x.jid.to_string(),
                "phoneNumber": x.phone_number.as_ref().map(ToString::to_string),
                "error": code.filter(|x| *x != 200).unwrap_or(0),
            })
        })
        .collect()
}

async fn group_photo(State(session): Shared, Query(target): Query<One>, body: Bytes) -> Answer {
    let group = jid(&target.jid)?;
    connected(&session)?;
    let saved = session
        .client
        .groups()
        .set_profile_picture(group, ProfilePictureBytes::from_vec(body.to_vec()))
        .await
        .map_err(failed)?;
    answer(saved.id)
}

#[derive(Deserialize)]
struct Online {
    state: String,
}

async fn presence(State(session): Shared, Json(request): Json<Online>) -> Answer {
    let state = match request.state.as_str() {
        "available" => PresenceStatus::Available,
        "unavailable" => PresenceStatus::Unavailable,
        _ => return Err(invalid("Provide a presence state.")),
    };
    connected(&session)?;
    session.client.presence().set(state).await.map_err(failed)?;
    done()
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Typing {
    chat_jid: String,
    state: String,
    #[serde(default)]
    media: String,
}

async fn typing(State(session): Shared, Json(request): Json<Typing>) -> Answer {
    let chat = jid(&request.chat_jid)?;
    let activity = match (request.state.as_str(), request.media.as_str()) {
        ("composing", "") => ChatActivity::Typing,
        ("composing", "audio") => ChatActivity::RecordingAudio,
        ("paused", _) => ChatActivity::Idle,
        _ => return Err(invalid("Provide a chat presence state.")),
    };
    connected(&session)?;
    session.client.chatstate().send(&chat, activity).await.map_err(failed)?;
    done()
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Reject {
    caller_jid: String,
    call_id: String,
}

async fn reject(State(session): Shared, Json(request): Json<Reject>) -> Answer {
    let caller = jid(&request.caller_jid)?;
    if request.call_id.is_empty() {
        return Err(invalid("Provide the call ID."));
    }
    connected(&session)?;
    session.client.voip().reject_call(&request.call_id, &caller, &caller).await.map_err(failed)?;
    session.take_offer(&request.call_id);
    done()
}

#[derive(Deserialize)]
struct Place {
    jid: String,
    video: bool,
}

async fn place(State(session): Shared, Query(asked): Query<Place>, socket: WebSocketUpgrade) -> Answer {
    let to = jid(&asked.jid)?;
    if !to.is_pn() && !to.is_lid() {
        return Err(invalid("Only a person can be called."));
    }
    carry(session, socket, |_| Ok(Plan::Call { to, video: asked.video }))
}

#[derive(Deserialize)]
struct PickUp {
    id: String,
    video: bool,
}

async fn pick_up(State(session): Shared, Query(asked): Query<PickUp>, socket: WebSocketUpgrade) -> Answer {
    carry(session, socket, |session| {
        let gone = || Refusal(StatusCode::NOT_FOUND, "The call no longer rings.".into());
        Ok(Plan::Answer { offer: session.take_offer(&asked.id).ok_or_else(gone)?, video: asked.video })
    })
}

pub(crate) fn carry(
    session: Arc<Session>,
    socket: WebSocketUpgrade,
    plan: impl FnOnce(&Session) -> Result<Plan, Refusal>,
) -> Answer {
    /// More than any picture of a call.
    const LARGEST: usize = 2 * 1024 * 1024;
    connected(&session)?;
    let busy = || Refusal(StatusCode::CONFLICT, "Another call is up.".into());
    let turn = session.call_turn().ok_or_else(busy)?;
    let plan = plan(&session)?;
    Ok(socket.max_message_size(LARGEST).on_upgrade(move |socket| async move {
        calls::carry(session, socket, plan).await;
        drop(turn);
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mutation(index: &[&str], version: u32, value: &wa::SyncActionValue) -> Mutation {
        Mutation { index: index.iter().map(ToString::to_string).collect(), version, value: value.encode_to_vec() }
    }

    #[test]
    fn older_messages_are_asked_from_a_moment_in_seconds() {
        assert_eq!(starting_at(DateTime::from_timestamp(1_700_000_000, 0)), 1_700_000_000);
        assert_eq!(starting_at(None), 0);
    }

    #[test]
    fn only_settings_whatsapp_knows_are_sent() {
        let chat = "444@g.us";
        let mut value = wa::SyncActionValue::default();
        value.timestamp = Some(1);
        // The names, versions and collections of the settings of a chat.
        for (kind, index, version) in [
            ("regular_low", &["pin_v1", chat][..], 5),
            ("regular_low", &["archive", chat], 3),
            ("regular_low", &["markChatAsRead", chat], 3),
            ("regular_high", &["mute", chat], 2),
            ("regular_high", &["star", chat, "M1", "0", "1@s.whatsapp.net"], 2),
            ("regular_high", &["deleteMessageForMe", chat, "M1", "1", "0"], 3),
        ] {
            assert!(change(kind, &mutation(index, version, &value)).is_some(), "{index:?}");
            assert!(change("critical_block", &mutation(index, version, &value)).is_none());
            assert!(change(kind, &mutation(index, version + 1, &value)).is_none());
            assert!(change(kind, &mutation(&index[..1], version, &value)).is_none());
        }
        assert!(change("regular_low", &mutation(&["unknown", chat], 1, &value)).is_none());
    }

    #[test]
    fn only_privacy_whatsapp_has_is_changed() {
        let known = |category: &str, value: &str| {
            known_privacy(&Privacy { category: category.into(), value: value.into() }).is_some()
        };
        // The names and values the settings screen of WhatsApp offers.
        for category in ["last", "profile", "status", "groupadd"] {
            assert!(known(category, "all") && known(category, "contacts") && known(category, "none"), "{category}");
        }
        assert!(known("online", "all") && known("online", "match_last_seen"));
        assert!(known("readreceipts", "all") && known("readreceipts", "none"));
        assert!(!known("readreceipts", "contacts"));
        assert!(!known("last", "contact_blacklist"));
        assert!(!known("other", "all"));
    }

    #[test]
    fn a_file_without_the_hash_of_the_encrypted_copy_still_downloads() {
        let mut image = wa::message::ImageMessage::default();
        image.direct_path = Some("/v/new".into());
        assert!(!part("WAWebProtobufsE2E.ImageMessage", &image.encode_to_vec()).unwrap().requires_encrypted_hash());
        image.file_enc_sha256 = Some(vec![1; 32]);
        assert!(part("WAWebProtobufsE2E.ImageMessage", &image.encode_to_vec()).unwrap().requires_encrypted_hash());
        assert!(part("WAWebProtobufsE2E.ContactMessage", &[]).is_none());
    }

    #[test]
    fn without_a_connection_the_app_is_told_to_ask_later() {
        assert_eq!(failed(IqError::NotConnected).0, StatusCode::CONFLICT);
        assert_eq!(failed(SendError::Client(ClientError::NotConnected)).0, StatusCode::CONFLICT);
        assert_eq!(failed(IqError::Timeout).0, StatusCode::BAD_GATEWAY);
    }
}
