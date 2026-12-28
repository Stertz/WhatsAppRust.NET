//! Group calls, call links, waiting rooms, screen share and call signaling controls.

use std::sync::Arc;

use axum::extract::ws::WebSocketUpgrade;
use axum::extract::{Query, State};
use axum::http::StatusCode;
use axum::routing::{get, post, put};
use axum::{Json, Router};
use serde::Deserialize;
use serde_json::json;
use whatsapp_rust::voip::{CallLinkMedia, ScreenShareState};
use whatsapp_rust::wacore_binary::JidExt as _;

use crate::api::{Answer, Refusal, Shared, answer, carry, connected, done, failed, invalid, jid, jids};
use crate::calls::Plan;
use crate::session::Session;

pub fn routes() -> Router<Arc<Session>> {
    Router::new()
        .route("/v1/calls/group/accept-invite", post(accept_group_invite))
        .route("/v1/calls/group/preaccept-invite", post(preaccept_group_invite))
        .route("/v1/calls/waiting-room/admit", post(admit_waiting_user))
        .route("/v1/calls/waiting-room/deny", post(deny_waiting_user))
        .route("/v1/calls/waiting-room/heartbeat", post(waiting_room_heartbeat))
        .route("/v1/calls/approval-required", put(set_approval_required))
        .route("/v1/calls/muted", post(announce_muted))
        .route("/v1/calls/hand-raised", post(set_hand_raised))
        .route("/v1/calls/screen-share", post(set_screen_share))
        .route("/v1/calls/terminate", post(terminate))
        .route("/v1/calls/link/preview", get(preview_call_link))
        .route("/v1/calls/link/join", post(join_call_link))
        .route("/v1/calls/lobby", get(query_lobby))
        .route("/v1/calls/call-link", get(ws_call_link))
        .route("/v1/calls/group", get(ws_group_call))
        .route("/v1/calls/group-by-id", get(ws_group_bound_call))
        .route("/v1/calls/voice-chat", get(ws_voice_chat))
        .route("/v1/calls/voice-chat/join", get(ws_join_voice_chat))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct CallIdBody {
    call_id: String,
}

async fn accept_group_invite(State(session): Shared, Json(asked): Json<CallIdBody>) -> Answer {
    if asked.call_id.is_empty() {
        return Err(invalid("Provide the call ID."));
    }
    connected(&session)?;
    let offer = session
        .take_offer(&asked.call_id)
        .ok_or_else(|| Refusal(StatusCode::NOT_FOUND, "The call no longer rings.".into()))?;
    session.client.voip().accept_group_invite(&offer).await.map_err(failed)?;
    done()
}

async fn preaccept_group_invite(State(session): Shared, Json(asked): Json<CallIdBody>) -> Answer {
    if asked.call_id.is_empty() {
        return Err(invalid("Provide the call ID."));
    }
    connected(&session)?;
    let offer = session
        .peek_offer(&asked.call_id)
        .ok_or_else(|| Refusal(StatusCode::NOT_FOUND, "The call no longer rings.".into()))?;
    session.client.voip().preaccept_group_invite(&offer).await.map_err(failed)?;
    done()
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct WaitingUser {
    call_id: String,
    call_creator: String,
    user_jid: String,
}

async fn admit_waiting_user(State(session): Shared, Json(asked): Json<WaitingUser>) -> Answer {
    if asked.call_id.is_empty() {
        return Err(invalid("Provide the call ID."));
    }
    let creator = jid(&asked.call_creator)?;
    let user = jid(&asked.user_jid)?;
    connected(&session)?;
    session.client.voip().admit_waiting_user(&asked.call_id, &creator, &user).await.map_err(failed)?;
    done()
}

async fn deny_waiting_user(State(session): Shared, Json(asked): Json<WaitingUser>) -> Answer {
    if asked.call_id.is_empty() {
        return Err(invalid("Provide the call ID."));
    }
    let creator = jid(&asked.call_creator)?;
    let user = jid(&asked.user_jid)?;
    connected(&session)?;
    session.client.voip().deny_waiting_user(&asked.call_id, &creator, &user).await.map_err(failed)?;
    done()
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct CallRef {
    call_id: String,
    call_creator: String,
}

async fn waiting_room_heartbeat(State(session): Shared, Json(asked): Json<CallRef>) -> Answer {
    if asked.call_id.is_empty() {
        return Err(invalid("Provide the call ID."));
    }
    let creator = jid(&asked.call_creator)?;
    connected(&session)?;
    session.client.voip().waiting_room_heartbeat(&asked.call_id, &creator).await.map_err(failed)?;
    done()
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ApprovalRequired {
    call_id: String,
    call_creator: String,
    enabled: bool,
}

async fn set_approval_required(State(session): Shared, Json(asked): Json<ApprovalRequired>) -> Answer {
    if asked.call_id.is_empty() {
        return Err(invalid("Provide the call ID."));
    }
    let creator = jid(&asked.call_creator)?;
    connected(&session)?;
    session.client.voip().set_approval_required(&asked.call_id, &creator, asked.enabled).await.map_err(failed)?;
    done()
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct AnnounceMuted {
    call_id: String,
    peer: String,
    call_creator: String,
    muted: bool,
}

async fn announce_muted(State(session): Shared, Json(asked): Json<AnnounceMuted>) -> Answer {
    if asked.call_id.is_empty() {
        return Err(invalid("Provide the call ID."));
    }
    let peer = jid(&asked.peer)?;
    let creator = jid(&asked.call_creator)?;
    connected(&session)?;
    session.client.voip().announce_muted(&asked.call_id, &peer, &creator, asked.muted).await.map_err(failed)?;
    done()
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct HandRaised {
    call_id: String,
    call_creator: String,
    raised: bool,
}

async fn set_hand_raised(State(session): Shared, Json(asked): Json<HandRaised>) -> Answer {
    if asked.call_id.is_empty() {
        return Err(invalid("Provide the call ID."));
    }
    let creator = jid(&asked.call_creator)?;
    connected(&session)?;
    session.client.voip().set_hand_raised(&asked.call_id, &creator, asked.raised).await.map_err(failed)?;
    done()
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ScreenShare {
    call_id: String,
    call_creator: String,
    started: bool,
    screen_share_id: Option<u32>,
}

async fn set_screen_share(State(session): Shared, Json(asked): Json<ScreenShare>) -> Answer {
    if asked.call_id.is_empty() {
        return Err(invalid("Provide the call ID."));
    }
    let creator = jid(&asked.call_creator)?;
    let state = if asked.started { ScreenShareState::Started } else { ScreenShareState::Stopped };
    connected(&session)?;
    session
        .client
        .voip()
        .set_screen_share(&asked.call_id, &creator, state, asked.screen_share_id)
        .await
        .map_err(failed)?;
    done()
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct TerminateCall {
    call_id: String,
    peer: String,
    call_creator: String,
}

async fn terminate(State(session): Shared, Json(asked): Json<TerminateCall>) -> Answer {
    if asked.call_id.is_empty() {
        return Err(invalid("Provide the call ID."));
    }
    let peer = jid(&asked.peer)?;
    let creator = jid(&asked.call_creator)?;
    connected(&session)?;
    session.client.voip().terminate(&asked.call_id, &peer, &creator).await.map_err(failed)?;
    done()
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct CallLinkRequest {
    token_or_url: String,
    #[serde(default)]
    video: bool,
}

async fn preview_call_link(State(session): Shared, Query(asked): Query<CallLinkRequest>) -> Answer {
    if asked.token_or_url.trim().is_empty() {
        return Err(invalid("Provide a call link token or URL."));
    }
    let media = if asked.video { CallLinkMedia::Video } else { CallLinkMedia::Audio };
    connected(&session)?;
    let preview = session.client.voip().preview_call_link(&asked.token_or_url, media).await.map_err(failed)?;
    answer(json!({
        "token": preview.token,
        "video": preview.media == CallLinkMedia::Video,
        "creator": preview.creator.to_string(),
        "creatorPhoneNumber": preview.creator_pn.as_ref().map(ToString::to_string),
        "waitingRoomEnabled": preview.waiting_room_enabled,
        "isAdmin": preview.is_admin,
    }))
}

async fn join_call_link(State(session): Shared, Json(asked): Json<CallLinkRequest>) -> Answer {
    if asked.token_or_url.trim().is_empty() {
        return Err(invalid("Provide a call link token or URL."));
    }
    let media = if asked.video { CallLinkMedia::Video } else { CallLinkMedia::Audio };
    connected(&session)?;
    let joined = session.client.voip().join_call_link(&asked.token_or_url, media).await.map_err(failed)?;
    answer(json!({
        "token": joined.token,
        "video": joined.media == CallLinkMedia::Video,
        "callId": joined.call_id,
        "callCreator": joined.call_creator.to_string(),
        "waitingRoomEnabled": joined.waiting_room_enabled,
        "inWaitingRoom": joined.in_waiting_room,
        "isAdmin": joined.is_admin,
    }))
}

async fn ws_call_link(
    State(session): Shared,
    Query(asked): Query<CallLinkRequest>,
    socket: WebSocketUpgrade,
) -> Answer {
    if asked.token_or_url.trim().is_empty() {
        return Err(invalid("Provide a call link token or URL."));
    }
    let media = if asked.video { CallLinkMedia::Video } else { CallLinkMedia::Audio };
    carry(session, socket, |_| Ok(Plan::CallLink { token_or_url: asked.token_or_url, media, video: asked.video }))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct GroupCallQuery {
    targets: String,
    group_jid: Option<String>,
    #[serde(default)]
    video: bool,
}

async fn ws_group_call(
    State(session): Shared,
    Query(asked): Query<GroupCallQuery>,
    socket: WebSocketUpgrade,
) -> Answer {
    let raw: Vec<String> =
        asked.targets.split(',').map(str::trim).filter(|x| !x.is_empty()).map(ToOwned::to_owned).collect();
    let targets = jids(&raw)?;
    if targets.is_empty() {
        return Err(invalid("Provide target JIDs."));
    }
    let group_jid = asked.group_jid.as_deref().map(jid).transpose()?;
    if let Some(g) = &group_jid
        && !g.is_group()
    {
        return Err(invalid("Provide a group JID."));
    }
    carry(session, socket, |_| Ok(Plan::GroupCall { targets, group_jid, video: asked.video }))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct GroupBoundCallQuery {
    jid: String,
    #[serde(default)]
    video: bool,
}

async fn ws_group_bound_call(
    State(session): Shared,
    Query(asked): Query<GroupBoundCallQuery>,
    socket: WebSocketUpgrade,
) -> Answer {
    let group_jid = jid(&asked.jid)?;
    if !group_jid.is_group() {
        return Err(invalid("Provide a group JID."));
    }
    carry(session, socket, |_| Ok(Plan::GroupBoundCall { group_jid, video: asked.video }))
}

async fn query_lobby(State(session): Shared, Query(asked): Query<CallRef>) -> Answer {
    if asked.call_id.is_empty() {
        return Err(invalid("Provide the call ID."));
    }
    let creator = jid(&asked.call_creator)?;
    connected(&session)?;
    let lobby =
        whatsapp_rust::voip::direct::query_lobby(&*session.client, &asked.call_id, &creator).await.map_err(failed)?;
    answer(lobby.map(|update| {
        json!({
            "callId": update.call_id,
            "callCreator": update.call_creator.to_string(),
            "groupJid": update.group_jid.as_ref().map(ToString::to_string),
            "transactionId": update.transaction_id,
            "media": update.media,
            "connectedLimit": update.connected_limit,
            "joinable": update.joinable,
            "avUpgradable": update.av_upgradable,
            "rekeyRequested": update.rekey_requested,
            "participants": update.participants.iter().map(|p| json!({
                "jid": p.jid.to_string(),
                "state": p.state,
                "participantType": p.participant_type,
                "error": p.error,
                "devices": p.devices.iter().map(|d| json!({
                    "jid": d.jid.to_string(),
                    "platform": d.platform,
                    "pid": d.pid,
                    "capabilityVersion": d.capability_version,
                })).collect::<Vec<_>>(),
            })).collect::<Vec<_>>(),
        })
    }))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct VoiceChatQuery {
    jid: String,
    targets: Option<String>,
}

async fn ws_voice_chat(
    State(session): Shared,
    Query(asked): Query<VoiceChatQuery>,
    socket: WebSocketUpgrade,
) -> Answer {
    let group_jid = jid(&asked.jid)?;
    if !group_jid.is_group() {
        return Err(invalid("Provide a group JID."));
    }
    let targets = match asked.targets {
        Some(raw) => {
            let list: Vec<String> =
                raw.split(',').map(str::trim).filter(|x| !x.is_empty()).map(ToOwned::to_owned).collect();
            if list.is_empty() {
                return Err(invalid("Provide target JIDs."));
            }
            Some(jids(&list)?)
        }
        None => None,
    };
    carry(session, socket, |_| Ok(Plan::VoiceChat { group_jid, targets }))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct JoinVoiceChatQuery {
    call_id: String,
    call_creator: String,
    group_jid: Option<String>,
}

async fn ws_join_voice_chat(
    State(session): Shared,
    Query(asked): Query<JoinVoiceChatQuery>,
    socket: WebSocketUpgrade,
) -> Answer {
    if asked.call_id.is_empty() {
        return Err(invalid("Provide the call ID."));
    }
    let call_creator = jid(&asked.call_creator)?;
    let group_jid = asked.group_jid.as_deref().map(jid).transpose()?;
    if let Some(g) = &group_jid
        && !g.is_group()
    {
        return Err(invalid("Provide a group JID."));
    }
    carry(session, socket, |_| Ok(Plan::JoinVoiceChat { call_id: asked.call_id, call_creator, group_jid }))
}
