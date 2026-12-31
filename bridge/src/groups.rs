//! What an admin does with a group: its settings, its invitation, batch queries, history sharing and reports.

use std::sync::Arc;

use axum::extract::{Query, State};
use axum::routing::{get, post, put};
use axum::{Json, Router};
use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use chrono::DateTime;
use serde::Deserialize;
use serde_json::{Value, json};
use whatsapp_rust::Jid;
use whatsapp_rust::features::{
    GroupDescription, GroupHistoryShareOutcome, GroupLookupResult, GroupOverview, GroupSubject, JoinGroupResult,
    MemberAddMode, MemberLinkMode, MemberShareHistoryMode, MembershipApprovalMode, PictureType, PreviousDescription,
};
use whatsapp_rust::wacore_binary::JidExt as _;
use whatsapp_rust::waproto::protobuf::Message as _;
use whatsapp_rust::waproto::whatsapp as wa;

use crate::api::{
    Answer, One, Refusal, Shared, answer, changes, connected, describe, done, failed, invalid, jid, jids,
};
use crate::session::Session;

pub fn routes() -> Router<Arc<Session>> {
    Router::new()
        .route("/v1/groups/settings", put(change))
        .route("/v1/groups/invite", get(invite).post(new_invite))
        .route("/v1/groups/invite/info", get(invited_to))
        .route("/v1/groups/join", post(join))
        .route("/v1/groups/join-v4", post(join_v4))
        .route("/v1/groups/requests", get(requests).post(answer_requests))
        .route("/v1/groups/requests/cancel", post(cancel_requests))
        .route("/v1/groups/requests/revoke", post(revoke_request_code))
        .route("/v1/groups/photo", axum::routing::delete(remove_photo))
        .route("/v1/groups/photos", post(profile_pictures))
        .route("/v1/groups/acknowledge", post(acknowledge))
        .route("/v1/groups/metadata/batch", post(metadata_batch))
        .route("/v1/groups/overviews", post(overviews))
        .route("/v1/groups/routing", get(routing_info))
        .route("/v1/groups/reports", get(reported_messages).post(report_messages))
        .route("/v1/groups/member-label", put(update_member_label))
        .route("/v1/groups/participants/with-history", post(add_participants_with_history))
        .route("/v1/groups/participants/remove-linked", post(remove_including_linked))
        .route("/v1/groups/history/share", post(share_history_with_members))
}

fn group(text: &str) -> Result<Jid, Refusal> {
    let group = jid(text)?;
    if group.is_group() { Ok(group) } else { Err(invalid("Provide a group.")) }
}

fn group_jids(list: &[String]) -> Result<Vec<Jid>, Refusal> {
    if list.is_empty() {
        return Err(invalid("Provide at least one group."));
    }
    list.iter().map(|x| group(x)).collect()
}

/// Only what is given changes.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Settings {
    name: Option<String>,
    /// Empty takes the description away.
    description: Option<String>,
    only_admins_send: Option<bool>,
    only_admins_edit: Option<bool>,
    only_admins_add: Option<bool>,
    admins_approve: Option<bool>,
    disappearing_seconds: Option<u32>,
    allow_admin_reports: Option<bool>,
    group_history: Option<bool>,
    limit_sharing: Option<bool>,
    member_link_mode: Option<String>,
    member_share_history_mode: Option<String>,
    no_frequently_forwarded: Option<bool>,
}

async fn change(State(session): Shared, Query(target): Query<One>, Json(asked): Json<Settings>) -> Answer {
    let jid = group(&target.jid)?;
    let name = asked
        .name
        .map(|x| Some(x.trim().to_owned()).filter(|x| !x.is_empty()).and_then(|x| GroupSubject::new(x).ok()))
        .map(|x| x.ok_or_else(|| invalid("Provide a name that fits.")))
        .transpose()?;
    let description = asked
        .description
        .map(|x| if x.is_empty() { Ok(None) } else { GroupDescription::new(x).map(Some) })
        .transpose()
        .map_err(|_| invalid("Provide a description that fits."))?;
    let link_mode = match asked.member_link_mode.as_deref() {
        None => None,
        Some("admin") => Some(MemberLinkMode::AdminLink),
        Some("all") => Some(MemberLinkMode::AllMemberLink),
        Some(_) => return Err(invalid("Provide memberLinkMode: admin or all.")),
    };
    let history_mode = match asked.member_share_history_mode.as_deref() {
        None => None,
        Some("admin") => Some(MemberShareHistoryMode::AdminShare),
        Some("all") => Some(MemberShareHistoryMode::AllMemberShare),
        Some(_) => return Err(invalid("Provide memberShareHistoryMode: admin or all.")),
    };
    connected(&session)?;
    let groups = session.client.groups();
    if let Some(name) = name {
        groups.set_subject(&jid, name).await.map_err(failed)?;
    }
    if let Some(description) = description {
        groups.set_description(&jid, description, PreviousDescription::Resolve).await.map_err(failed)?;
    }
    if let Some(on) = asked.only_admins_send {
        groups.set_announce(&jid, on).await.map_err(failed)?;
    }
    if let Some(on) = asked.only_admins_edit {
        groups.set_locked(&jid, on).await.map_err(failed)?;
    }
    if let Some(on) = asked.only_admins_add {
        let mode = if on { MemberAddMode::AdminAdd } else { MemberAddMode::AllMemberAdd };
        groups.set_member_add_mode(&jid, mode).await.map_err(failed)?;
    }
    if let Some(on) = asked.admins_approve {
        let mode = if on { MembershipApprovalMode::On } else { MembershipApprovalMode::Off };
        groups.set_membership_approval(&jid, mode).await.map_err(failed)?;
    }
    if let Some(seconds) = asked.disappearing_seconds {
        groups.set_ephemeral(&jid, seconds).await.map_err(failed)?;
    }
    if let Some(allow) = asked.allow_admin_reports {
        groups.set_allow_admin_reports(jid.clone(), allow).await.map_err(failed)?;
    }
    if let Some(enabled) = asked.group_history {
        groups.set_group_history(jid.clone(), enabled).await.map_err(failed)?;
    }
    if let Some(enabled) = asked.limit_sharing {
        groups.set_limit_sharing(&jid, enabled).await.map_err(failed)?;
    }
    if let Some(mode) = link_mode {
        groups.set_member_link_mode(&jid, mode).await.map_err(failed)?;
    }
    if let Some(mode) = history_mode {
        groups.set_member_share_history_mode(&jid, mode).await.map_err(failed)?;
    }
    if let Some(restrict) = asked.no_frequently_forwarded {
        groups.set_no_frequently_forwarded(jid, restrict).await.map_err(failed)?;
    }
    done()
}

async fn invite(State(session): Shared, Query(target): Query<One>) -> Answer {
    link(&session, &target, false).await
}

/// The link given before stops working.
async fn new_invite(State(session): Shared, Query(target): Query<One>) -> Answer {
    link(&session, &target, true).await
}

async fn link(session: &Session, target: &One, reset: bool) -> Answer {
    let jid = group(&target.jid)?;
    connected(session)?;
    answer(session.client.groups().get_invite_link(&jid, reset).await.map_err(failed)?)
}

#[derive(Deserialize)]
struct Invite {
    /// The link or only its code.
    code: String,
}

async fn invited_to(State(session): Shared, Query(asked): Query<Invite>) -> Answer {
    let code = code(&asked.code)?;
    connected(&session)?;
    answer(describe(&session.client.groups().get_invite_info(code).await.map_err(failed)?))
}

async fn join(State(session): Shared, Json(asked): Json<Invite>) -> Answer {
    let code = code(&asked.code)?;
    connected(&session)?;
    let joined = session.client.groups().join_with_invite_code(code).await.map_err(failed)?;
    let waits = matches!(joined, JoinGroupResult::PendingApproval(_));
    answer(json!({ "jid": joined.group_jid().to_string(), "waitsApproval": waits }))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct InviteV4 {
    group_jid: String,
    code: String,
    expiration: i64,
    admin_jid: String,
}

async fn join_v4(State(session): Shared, Json(asked): Json<InviteV4>) -> Answer {
    let target = group(&asked.group_jid)?;
    let admin = jid(&asked.admin_jid)?;
    let code = v4_code(&asked.code)?;
    connected(&session)?;
    let joined =
        session.client.groups().join_with_invite_v4(target, code, asked.expiration, admin).await.map_err(failed)?;
    let waits = matches!(joined, JoinGroupResult::PendingApproval(_));
    answer(json!({ "jid": joined.group_jid().to_string(), "waitsApproval": waits }))
}

fn code(text: &str) -> Result<&str, Refusal> {
    extract_invite_code(text).ok_or_else(|| invalid("Provide the link of the invitation."))
}

fn v4_code(text: &str) -> Result<&str, Refusal> {
    let code = text.trim();
    let known = !code.is_empty() && code.bytes().all(|x| x.is_ascii_alphanumeric() || x == b'_' || x == b'-');
    if known { Ok(code) } else { Err(invalid("Provide the code of the invitation.")) }
}

/// Extract a bare code or the code carried by a supported WhatsApp group invite URL.
fn extract_invite_code(input: &str) -> Option<&str> {
    let input = input.trim();
    let url = input.split_once('#').map_or(input, |(url, _)| url);
    let (target, query) = url.split_once('?').map_or((url, None), |(path, query)| (path, Some(query)));
    let (scheme, rest) = match target.split_once("://") {
        Some((scheme, rest)) => (Some(scheme), rest),
        None if query.is_none() => return bare_code(input.strip_suffix('/').unwrap_or(input)),
        None => (None, target),
    };

    let (host, path) = rest.split_once('/').unwrap_or((rest, ""));
    if let Some(scheme) = scheme {
        if scheme.eq_ignore_ascii_case("whatsapp") {
            if !host.eq_ignore_ascii_case("chat") || !path.is_empty() {
                return None;
            }
            return query_code(query?);
        }
        if !scheme.eq_ignore_ascii_case("https") && !scheme.eq_ignore_ascii_case("http") {
            return None;
        }
        if host.eq_ignore_ascii_case("chat.whatsapp.com") {
            let path = match path.split_once('/') {
                Some((prefix, tail)) if prefix.eq_ignore_ascii_case("invite") => tail,
                _ => path,
            };
            return bare_code(path.strip_suffix('/').unwrap_or(path));
        }
    }
    if !host.eq_ignore_ascii_case("web.whatsapp.com") {
        return None;
    }
    let mut segments = path.strip_suffix('/').unwrap_or(path).split('/');
    if !segments.next_back()?.eq_ignore_ascii_case("accept") || !segments.all(is_word) {
        return None;
    }
    query_code(query?)
}

fn is_word(value: &str) -> bool {
    !value.is_empty() && value.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
}

fn bare_code(value: &str) -> Option<&str> {
    is_word(value).then_some(value)
}

fn query_code(query: &str) -> Option<&str> {
    let value =
        query.split('&').filter_map(|pair| pair.split_once('=')).find(|(key, _)| key.eq_ignore_ascii_case("code"))?.1;
    bare_code(value.strip_suffix('/').unwrap_or(value))
}

async fn requests(State(session): Shared, Query(target): Query<One>) -> Answer {
    let jid = group(&target.jid)?;
    connected(&session)?;
    let found = session.client.groups().get_membership_requests(&jid).await.map_err(failed)?;
    let when = |at: Option<u64>| at.and_then(|x| DateTime::from_timestamp(x as i64, 0)).map(|x| x.to_rfc3339());
    answer(
        found
            .iter()
            .map(|x| json!({ "jid": x.jid.to_string(), "requestedAt": when(x.request_time) }))
            .collect::<Vec<_>>(),
    )
}

#[derive(Deserialize)]
struct Decision {
    participants: Vec<String>,
    approve: bool,
}

async fn answer_requests(State(session): Shared, Query(target): Query<One>, Json(asked): Json<Decision>) -> Answer {
    let jid = group(&target.jid)?;
    let people = jids(&asked.participants)?;
    if people.is_empty() {
        return Err(invalid("Provide the people."));
    }
    connected(&session)?;
    let groups = session.client.groups();
    let answers = if asked.approve {
        groups.approve_membership_requests(&jid, &people).await
    } else {
        groups.reject_membership_requests(&jid, &people).await
    };
    answer(changes(&answers.map_err(failed)?))
}

#[derive(Deserialize)]
struct PeopleList {
    participants: Vec<String>,
}

async fn cancel_requests(State(session): Shared, Query(target): Query<One>, Json(asked): Json<PeopleList>) -> Answer {
    let jid = group(&target.jid)?;
    let people = jids(&asked.participants)?;
    if people.is_empty() {
        return Err(invalid("Provide the people."));
    }
    connected(&session)?;
    let answers = session.client.groups().cancel_membership_requests(jid, &people).await.map_err(failed)?;
    answer(changes(&answers))
}

async fn revoke_request_code(
    State(session): Shared,
    Query(target): Query<One>,
    Json(asked): Json<PeopleList>,
) -> Answer {
    let jid = group(&target.jid)?;
    let people = jids(&asked.participants)?;
    if people.is_empty() {
        return Err(invalid("Provide the people."));
    }
    connected(&session)?;
    let answers = session.client.groups().revoke_request_code(jid, &people).await.map_err(failed)?;
    answer(changes(&answers))
}

async fn remove_photo(State(session): Shared, Query(target): Query<One>) -> Answer {
    let jid = group(&target.jid)?;
    connected(&session)?;
    session.client.groups().remove_profile_picture(&jid).await.map_err(failed)?;
    done()
}

#[derive(Deserialize)]
struct PhotosBatch {
    jids: Vec<String>,
    #[serde(default)]
    preview: bool,
}

async fn profile_pictures(State(session): Shared, Json(asked): Json<PhotosBatch>) -> Answer {
    let targets = group_jids(&asked.jids)?;
    let kind = if asked.preview { PictureType::Preview } else { PictureType::Image };
    connected(&session)?;
    let found = session.client.groups().get_profile_pictures(targets, kind).await.map_err(failed)?;
    answer(
        found
            .iter()
            .map(|p| {
                json!({
                    "jid": p.group_jid.to_string(),
                    "url": p.url,
                    "directPath": p.direct_path,
                    "photoId": p.photo_id,
                    "status": p.status,
                })
            })
            .collect::<Vec<_>>(),
    )
}

async fn acknowledge(State(session): Shared, Json(asked): Json<One>) -> Answer {
    let jid = group(&asked.jid)?;
    connected(&session)?;
    session.client.groups().acknowledge(jid).await.map_err(failed)?;
    done()
}

#[derive(Deserialize)]
struct JidsBatch {
    jids: Vec<String>,
}

async fn metadata_batch(State(session): Shared, Json(asked): Json<JidsBatch>) -> Answer {
    let targets = group_jids(&asked.jids)?;
    connected(&session)?;
    let found = session.client.groups().fetch_metadata_batch(&targets).await.map_err(failed)?;
    answer(
        found
            .iter()
            .map(|item| match item {
                GroupLookupResult::Found(meta) => {
                    json!({ "status": "found", "jid": meta.id.to_string(), "group": describe(meta) })
                }
                GroupLookupResult::Truncated { id, participant_count } => {
                    json!({ "status": "truncated", "jid": id.to_string(), "participantCount": participant_count })
                }
                GroupLookupResult::Forbidden(id) => json!({ "status": "forbidden", "jid": id.to_string() }),
                GroupLookupResult::NotFound(id) => json!({ "status": "notFound", "jid": id.to_string() }),
                _ => json!({ "status": "unknown" }),
            })
            .collect::<Vec<_>>(),
    )
}

fn overview_json(g: &GroupOverview) -> Value {
    json!({
        "jid": g.id.to_string(),
        "name": g.subject,
        "participantCount": g.participant_count,
        "isCommunity": g.is_parent_group(),
        "parentJid": g.parent_group_jid().map(ToString::to_string),
        "isAnnouncement": g.is_default_sub_group(),
        "isGeneral": g.is_general_chat(),
    })
}

async fn overviews(State(session): Shared, Json(asked): Json<JidsBatch>) -> Answer {
    let targets = group_jids(&asked.jids)?;
    connected(&session)?;
    let found = session.client.groups().fetch_overviews(&targets).await.map_err(failed)?;
    answer(
        found
            .iter()
            .map(|item| match item {
                GroupLookupResult::Found(over) => {
                    json!({ "status": "found", "jid": over.id.to_string(), "overview": overview_json(over) })
                }
                GroupLookupResult::Truncated { id, participant_count } => {
                    json!({ "status": "truncated", "jid": id.to_string(), "participantCount": participant_count })
                }
                GroupLookupResult::Forbidden(id) => json!({ "status": "forbidden", "jid": id.to_string() }),
                GroupLookupResult::NotFound(id) => json!({ "status": "notFound", "jid": id.to_string() }),
                _ => json!({ "status": "unknown" }),
            })
            .collect::<Vec<_>>(),
    )
}

async fn routing_info(State(session): Shared, Query(target): Query<One>) -> Answer {
    let jid = group(&target.jid)?;
    connected(&session)?;
    let info = session.client.groups().routing_info(&jid).await.map_err(failed)?;
    answer(json!({
        "participants": info.participants.iter().map(ToString::to_string).collect::<Vec<_>>(),
        "addressingMode": info.addressing_mode.as_str(),
        "isCommunityAnnounce": info.is_community_announce,
        "isLimitCompanionSharingEnabled": info.is_limit_companion_sharing_enabled,
    }))
}

async fn reported_messages(State(session): Shared, Query(target): Query<One>) -> Answer {
    let jid = group(&target.jid)?;
    connected(&session)?;
    let found = session.client.groups().get_reported_messages(jid).await.map_err(failed)?;
    answer(json!({
        "addressingMode": found.addressing_mode.map(|x| x.as_str()),
        "reports": found.reports.iter().map(|r| json!({
            "messageId": r.message_id,
            "reporters": r.reporters.iter().map(|u| json!({
                "jid": u.jid.to_string(),
                "timestamp": u.timestamp,
                "phoneNumber": u.phone_number.as_ref().map(ToString::to_string),
                "username": u.username,
            })).collect::<Vec<_>>(),
        })).collect::<Vec<_>>(),
    }))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ReportMessages {
    jid: String,
    message_ids: Vec<String>,
}

async fn report_messages(State(session): Shared, Json(asked): Json<ReportMessages>) -> Answer {
    let jid = group(&asked.jid)?;
    if asked.message_ids.is_empty() || asked.message_ids.iter().any(String::is_empty) {
        return Err(invalid("Provide message IDs to report."));
    }
    connected(&session)?;
    session.client.groups().report_messages_to_admins(jid, &asked.message_ids).await.map_err(failed)?;
    done()
}

#[derive(Deserialize)]
struct MemberLabel {
    jid: String,
    label: String,
}

async fn update_member_label(State(session): Shared, Json(asked): Json<MemberLabel>) -> Answer {
    let jid = group(&asked.jid)?;
    connected(&session)?;
    let id = session.client.groups().update_member_label_with_id(jid, asked.label).await.map_err(failed)?;
    answer(id)
}

async fn remove_including_linked(
    State(session): Shared,
    Query(target): Query<One>,
    Json(asked): Json<PeopleList>,
) -> Answer {
    let jid = group(&target.jid)?;
    let people = jids(&asked.participants)?;
    if people.is_empty() {
        return Err(invalid("Provide the people."));
    }
    connected(&session)?;
    let answers =
        session.client.groups().remove_participants_including_linked_groups(jid, &people).await.map_err(failed)?;
    answer(changes(&answers))
}

fn decode_history_messages(encoded: &[String]) -> Result<Vec<wa::WebMessageInfo>, Refusal> {
    encoded
        .iter()
        .map(|raw| {
            let bytes = STANDARD.decode(raw).map_err(|_| invalid("Provide base64-encoded WebMessageInfo items."))?;
            wa::WebMessageInfo::decode_from_slice(&bytes)
                .map_err(|_| invalid("Provide valid protobuf WebMessageInfo items."))
        })
        .collect()
}

fn history_outcome_json(outcome: &GroupHistoryShareOutcome) -> Value {
    match outcome {
        GroupHistoryShareOutcome::NotRequested => json!({ "status": "notRequested" }),
        GroupHistoryShareOutcome::Skipped(reason) => json!({ "status": "skipped", "reason": format!("{reason:?}") }),
        GroupHistoryShareOutcome::PreparationFailed { error } => {
            json!({ "status": "preparationFailed", "error": error })
        }
        GroupHistoryShareOutcome::UploadFailed { error, .. } => json!({ "status": "uploadFailed", "error": error }),
        GroupHistoryShareOutcome::BundleNotSent { bundle_message_id, error, .. } => {
            json!({ "status": "bundleNotSent", "bundleMessageId": bundle_message_id, "error": error })
        }
        GroupHistoryShareOutcome::BundleRejected { bundle_message_id, error, code } => json!({
            "status": "bundleRejected", "bundleMessageId": bundle_message_id, "error": error, "code": code
        }),
        GroupHistoryShareOutcome::BundleRetryableRejection { bundle_message_id, error, code, .. } => json!({
            "status": "bundleRetryableRejection", "bundleMessageId": bundle_message_id, "error": error, "code": code
        }),
        GroupHistoryShareOutcome::BundleIndeterminate { bundle_message_id, .. } => {
            json!({ "status": "bundleIndeterminate", "bundleMessageId": bundle_message_id })
        }
        GroupHistoryShareOutcome::BundlePartialFanout {
            bundle_message_id,
            encrypted_devices,
            addressed_devices,
            ..
        } => json!({
            "status": "bundlePartialFanout",
            "bundleMessageId": bundle_message_id,
            "encryptedDevices": encrypted_devices,
            "addressedDevices": addressed_devices,
        }),
        GroupHistoryShareOutcome::NoticeNotSent { bundle_message_id, notice_message_id, error, .. } => json!({
            "status": "noticeNotSent",
            "bundleMessageId": bundle_message_id,
            "noticeMessageId": notice_message_id,
            "error": error,
        }),
        GroupHistoryShareOutcome::NoticeRejected { bundle_message_id, notice_message_id, error, code } => json!({
            "status": "noticeRejected",
            "bundleMessageId": bundle_message_id,
            "noticeMessageId": notice_message_id,
            "error": error,
            "code": code,
        }),
        GroupHistoryShareOutcome::NoticeRetryableRejection {
            bundle_message_id,
            notice_message_id,
            error,
            code,
            ..
        } => json!({
            "status": "noticeRetryableRejection",
            "bundleMessageId": bundle_message_id,
            "noticeMessageId": notice_message_id,
            "error": error,
            "code": code,
        }),
        GroupHistoryShareOutcome::NoticeIndeterminate { bundle_message_id, notice_message_id, .. } => json!({
            "status": "noticeIndeterminate",
            "bundleMessageId": bundle_message_id,
            "noticeMessageId": notice_message_id,
        }),
        GroupHistoryShareOutcome::RetryRecordsNotStored { error, .. } => {
            json!({ "status": "retryRecordsNotStored", "error": error })
        }
        GroupHistoryShareOutcome::Shared { bundle_message_id, notice_message_id, message_count } => json!({
            "status": "shared",
            "bundleMessageId": bundle_message_id,
            "noticeMessageId": notice_message_id,
            "messageCount": message_count,
        }),
        _ => json!({ "status": "unknown" }),
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct AddWithHistory {
    participants: Vec<String>,
    #[serde(default)]
    opted_in_receivers: Vec<String>,
    #[serde(default)]
    history_messages: Vec<String>,
}

async fn add_participants_with_history(
    State(session): Shared,
    Query(target): Query<One>,
    Json(asked): Json<AddWithHistory>,
) -> Answer {
    let jid = group(&target.jid)?;
    let people = jids(&asked.participants)?;
    if people.is_empty() {
        return Err(invalid("Provide the people."));
    }
    let opted_in = jids(&asked.opted_in_receivers)?;
    let history = decode_history_messages(&asked.history_messages)?;
    connected(&session)?;
    let result = session
        .client
        .groups()
        .add_participants_with_history(jid, &people, &opted_in, &history)
        .await
        .map_err(failed)?;
    answer(json!({
        "participants": changes(&result.participants),
        "historyShare": history_outcome_json(&result.history_share),
    }))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ShareHistory {
    receivers: Vec<String>,
    history_messages: Vec<String>,
}

async fn share_history_with_members(
    State(session): Shared,
    Query(target): Query<One>,
    Json(asked): Json<ShareHistory>,
) -> Answer {
    let jid = group(&target.jid)?;
    let receivers = jids(&asked.receivers)?;
    if receivers.is_empty() {
        return Err(invalid("Provide the receivers."));
    }
    let history = decode_history_messages(&asked.history_messages)?;
    connected(&session)?;
    let outcome =
        session.client.groups().share_group_history_with_members(jid, &receivers, &history).await.map_err(failed)?;
    answer(history_outcome_json(&outcome))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_invitation_is_its_link_or_its_code() {
        for text in [
            "AbC123",
            "AbC123/",
            "  AbC123  ",
            "https://chat.whatsapp.com/AbC123",
            "http://chat.whatsapp.com/AbC123",
            "https://chat.whatsapp.com/AbC123/",
            " https://chat.whatsapp.com/AbC123?mode=ac ",
            "https://chat.whatsapp.com/AbC123#section",
            "https://chat.whatsapp.com/AbC123/?utm=test#section",
            "https://chat.whatsapp.com/AbC123?code=Other",
            "https://chat.whatsapp.com/invite/AbC123",
            "HTTPS://CHAT.WHATSAPP.COM/INVITE/AbC123/",
            "https://web.whatsapp.com/accept?code=AbC123",
            "HTTPS://WEB.WHATSAPP.COM/en_US/ACCEPT/?code=AbC123&other=1#section",
            "web.whatsapp.com/accept?code=AbC123",
            "whatsapp://chat/?code=AbC123",
            "WHATSAPP://CHAT?code=AbC123&extra=y",
        ] {
            assert_eq!(code(text).ok(), Some("AbC123"), "{text}");
        }
        for bad in [
            "",
            "   ",
            "a b",
            "https://chat.whatsapp.com/",
            "https://chat.whatsapp.com/invite/",
            "https://chat.whatsapp.com/?code=AbC123",
            "https://chat.whatsapp.com/invite/invalid/extra",
            "https://example.com/AbC123",
            "https://example.com/accept?code=AbC123",
            "ftp://chat.whatsapp.com/AbC123",
            "whatsapp://send/?code=AbC123",
            "whatsapp://chat/?code=",
            "https://web.whatsapp.com/settings?code=AbC123",
            "https://web.whatsapp.com/accept#?code=AbC123",
        ] {
            assert!(code(bad).is_err(), "{bad}");
        }
        assert_eq!(v4_code(" Ab_12-3 ").ok(), Some("Ab_12-3"));
        assert!(v4_code("").is_err() && v4_code("a b").is_err());
    }
}
